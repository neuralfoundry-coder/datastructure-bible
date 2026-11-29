//! 쓰기 앞 로그(WAL)와 재실행 복구. 정책은 no-steal / no-force:
//! 커밋 안 된 변경은 디스크 페이지에 쓰지 않고(no-steal),
//! 커밋 때 페이지 대신 로그만 강제로 내린다(no-force).
use std::collections::{HashMap, HashSet};

pub type Lsn = u64;
pub type Txn = u32;

/// 로그 레코드. 페이지의 바이트 구간을 바꾸는 물리 재실행 정보.
#[derive(Clone, Debug, PartialEq)]
pub enum Rec {
    Write {
        lsn: Lsn,
        txn: Txn,
        pid: u32,
        off: usize,
        bytes: Vec<u8>,
    },
    Commit {
        lsn: Lsn,
        txn: Txn,
    },
}

/// 디스크 위 페이지: 내용과 마지막으로 반영된 로그 번호(page LSN).
#[derive(Clone, Default, Debug, PartialEq)]
pub struct DiskPage {
    pub bytes: Vec<u8>,
    pub lsn: Lsn,
}

/// 내구성 있는 상태: 크래시에서 살아남는 것.
#[derive(Clone, Default)]
pub struct Stable {
    pub log: Vec<Rec>,
    pub pages: HashMap<u32, DiskPage>,
}

/// 휘발성 상태까지 포함한 작은 저장 엔진.
pub struct Engine {
    pub stable: Stable,
    tail: Vec<Rec>, // 아직 안 내린 로그 버퍼
    cache: HashMap<u32, DiskPage>,
    dirty_by: HashMap<u32, HashSet<Txn>>, // 페이지를 더럽힌 미커밋 txn
    next_lsn: Lsn,
}

const PSZ: usize = 64;

impl Engine {
    pub fn open(stable: Stable) -> Self {
        let next = stable
            .log
            .iter()
            .map(|r| match r {
                Rec::Write { lsn, .. } | Rec::Commit { lsn, .. } => *lsn,
            })
            .max()
            .unwrap_or(0)
            + 1;
        Engine {
            stable,
            tail: vec![],
            cache: HashMap::new(),
            dirty_by: HashMap::new(),
            next_lsn: next,
        }
    }

    fn load(&mut self, pid: u32) -> &mut DiskPage {
        let st = &self.stable;
        self.cache.entry(pid).or_insert_with(|| {
            st.pages.get(&pid).cloned().unwrap_or(DiskPage {
                bytes: vec![0; PSZ],
                lsn: 0,
            })
        })
    }

    pub fn read(&mut self, pid: u32) -> Vec<u8> {
        self.load(pid).bytes.clone()
    }

    /// 로그를 먼저 남기고 캐시 페이지를 바꾼다.
    pub fn write(&mut self, txn: Txn, pid: u32, off: usize, b: &[u8]) {
        let lsn = self.next_lsn;
        self.next_lsn += 1;
        self.tail.push(Rec::Write {
            lsn,
            txn,
            pid,
            off,
            bytes: b.to_vec(),
        });
        let p = self.load(pid);
        p.bytes[off..off + b.len()].copy_from_slice(b);
        p.lsn = lsn;
        self.dirty_by.entry(pid).or_default().insert(txn);
    }

    /// 커밋 레코드를 붙이고 로그를 강제로 내린다(fsync에 해당).
    pub fn commit(&mut self, txn: Txn) {
        let lsn = self.next_lsn;
        self.next_lsn += 1;
        self.tail.push(Rec::Commit { lsn, txn });
        self.flush_log();
        for s in self.dirty_by.values_mut() {
            s.remove(&txn);
        }
    }

    fn flush_log(&mut self) {
        self.stable.log.append(&mut self.tail);
    }

    /// 페이지를 디스크에 쓴다. 미커밋 변경이 있으면 거부한다
    /// (no-steal). WAL 규칙: 쓰기 전에 page LSN까지의 로그가 내려가
    /// 있어야 한다. 여기서는 커밋이 로그를 이미 내렸다.
    pub fn flush_page(&mut self, pid: u32) -> bool {
        if self.dirty_by.get(&pid).is_some_and(|s| !s.is_empty()) {
            return false;
        }
        if let Some(p) = self.cache.get(&pid) {
            let durable = self.stable.log.iter().any(|r| match r {
                Rec::Write { lsn, .. } => *lsn == p.lsn,
                _ => false,
            });
            assert!(p.lsn == 0 || durable, "WAL 규칙 위반");
            self.stable.pages.insert(pid, p.clone());
        }
        true
    }

    /// 크래시: 휘발성 상태를 모두 잃는다.
    pub fn crash(self) -> Stable {
        self.stable
    }

    /// 재실행 복구: 커밋된 txn의 쓰기 중 page LSN보다 새 것만
    /// 다시 적용한다. 같은 로그를 두 번 재실행해도 결과가 같다(멱등).
    pub fn recover(mut st: Stable) -> Stable {
        let committed: HashSet<Txn> = st
            .log
            .iter()
            .filter_map(|r| match r {
                Rec::Commit { txn, .. } => Some(*txn),
                _ => None,
            })
            .collect();
        for r in &st.log {
            if let Rec::Write {
                lsn,
                txn,
                pid,
                off,
                bytes,
            } = r
            {
                if !committed.contains(txn) {
                    continue;
                }
                let p = st.pages.entry(*pid).or_insert(DiskPage {
                    bytes: vec![0; PSZ],
                    lsn: 0,
                });
                if p.lsn < *lsn {
                    p.bytes[*off..*off + bytes.len()]
                        .copy_from_slice(bytes);
                    p.lsn = *lsn;
                }
            }
        }
        st
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn committed_survives_uncommitted_vanishes() {
        let mut e = Engine::open(Stable::default());
        e.write(1, 0, 0, b"AAAA");
        e.commit(1);
        e.write(2, 0, 4, b"BBBB");
        assert!(!e.flush_page(0), "no-steal");
        let st = Engine::recover(e.crash());
        assert_eq!(&st.pages[&0].bytes[..8], b"AAAA\0\0\0\0");
    }

    #[test]
    fn random_crash_recovery() {
        let mut rng = Rng::new(2026);
        for round in 0..200 {
            let mut model: HashMap<u32, Vec<u8>> = HashMap::new();
            let mut st = Stable::default();
            for epoch in 0..3 {
                let mut e = Engine::open(st);
                let base = (round * 10 + epoch) as Txn * 100;
                let mut pend: HashMap<u32, Vec<u8>> = HashMap::new();
                for t in 0..rng.below(8) as Txn {
                    let txn = base + t;
                    // 한 txn은 독점 페이지 하나를 바꾼다(직렬 실행).
                    let pid = rng.below(4) as u32;
                    for _ in 0..1 + rng.below(3) {
                        let off = rng.below(60) as usize;
                        let b = [rng.next() as u8; 4];
                        e.write(txn, pid, off, &b);
                        let m = pend.entry(pid).or_insert_with(|| {
                            model.get(&pid).cloned().unwrap_or(vec![0; PSZ])
                        });
                        m[off..off + 4].copy_from_slice(&b);
                    }
                    if rng.below(4) > 0 {
                        e.commit(txn);
                        model.insert(pid, pend.remove(&pid).unwrap());
                    } else {
                        // 미커밋으로 남긴 채 크래시하므로 더 진행 안 함.
                        break;
                    }
                    if rng.below(2) == 0 {
                        e.flush_page(rng.below(4) as u32);
                    }
                }
                st = Engine::recover(e.crash());
                st = Engine::recover(st); // 멱등성
                for pid in 0..4 {
                    let want =
                        model.get(&pid).cloned().unwrap_or(vec![0; PSZ]);
                    let got = st
                        .pages
                        .get(&pid)
                        .map(|p| p.bytes.clone())
                        .unwrap_or(vec![0; PSZ]);
                    assert_eq!(got, want, "round {round} epoch {epoch}");
                }
            }
        }
    }
}
