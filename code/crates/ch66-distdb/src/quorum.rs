//! 다이나모식 정족수 복제 모형: 선호 목록, 엉성한 정족수(sloppy
//! quorum), 힌트 전달(hinted handoff), 읽기 복구(read repair).

use crate::cell::Cell;
use std::collections::BTreeMap;

/// 저장 노드 하나.
#[derive(Clone, Debug, Default)]
pub struct StoreNode {
    pub up: bool,
    pub data: BTreeMap<String, Cell>,
    /// (원래 주인 노드 번호, 키, 셀): 주인이 살아나면 넘겨 준다.
    pub hints: Vec<(usize, String, Cell)>,
}

/// 정족수 실패.
#[derive(Debug, PartialEq, Eq)]
pub struct Unavailable {
    pub acks: usize,
}

/// 노드 `count` 개가 원형으로 늘어선 클러스터.
#[derive(Clone, Debug)]
pub struct Cluster {
    pub nodes: Vec<StoreNode>,
    pub n: usize,
    pub r: usize,
    pub w: usize,
}

fn key_home(key: &str, count: usize) -> usize {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3);
    }
    (h % count as u64) as usize
}

impl Cluster {
    /// 복제 계수 n, 읽기 정족수 r, 쓰기 정족수 w.
    pub fn new(count: usize, n: usize, r: usize, w: usize) -> Self {
        assert!(n <= count && r <= n && w <= n && r > 0 && w > 0);
        let node = StoreNode {
            up: true,
            ..Default::default()
        };
        Cluster {
            nodes: vec![node; count],
            n,
            r,
            w,
        }
    }

    /// 키의 원래 선호 목록(장애와 무관한 상위 n 개).
    pub fn preference(&self, key: &str) -> Vec<usize> {
        let c = self.nodes.len();
        let h = key_home(key, c);
        (0..self.n).map(|i| (h + i) % c).collect()
    }

    /// 쓰기. 선호 목록에서 죽은 노드 대신 목록 밖의 다음 살아 있는
    /// 노드가 힌트와 함께 받는다. 응답 w 개면 성공. O(노드 수).
    pub fn write(
        &mut self,
        key: &str,
        cell: Cell,
    ) -> Result<(), Unavailable> {
        let c = self.nodes.len();
        let pref = self.preference(key);
        let mut next_spare = (pref[0] + self.n) % c;
        let mut acks = 0;
        for &p in &pref {
            if self.nodes[p].up {
                merge_into(&mut self.nodes[p].data, key, &cell);
                acks += 1;
                continue;
            }
            // 대리 노드 찾기(선호 목록 밖, 살아 있는 노드)
            for _ in 0..c - self.n {
                let s = next_spare;
                next_spare = (next_spare + 1) % c;
                if self.nodes[s].up {
                    let hint = (p, key.to_string(), cell.clone());
                    self.nodes[s].hints.push(hint);
                    acks += 1;
                    break;
                }
            }
        }
        if acks >= self.w {
            Ok(())
        } else {
            Err(Unavailable { acks })
        }
    }

    /// 읽기. 살아 있는 선호 노드 r 개의 셀을 합치고, 뒤처진 응답자를
    /// 고친다(읽기 복구). O(n).
    pub fn read(&mut self, key: &str) -> Result<Option<Cell>, Unavailable> {
        let alive: Vec<usize> = self
            .preference(key)
            .into_iter()
            .filter(|&p| self.nodes[p].up)
            .take(self.r)
            .collect();
        if alive.len() < self.r {
            return Err(Unavailable { acks: alive.len() });
        }
        let mut best: Option<Cell> = None;
        for &p in &alive {
            if let Some(c) = self.nodes[p].data.get(key) {
                best = Some(match best {
                    None => c.clone(),
                    Some(b) => b.reconcile(c),
                });
            }
        }
        if let Some(b) = &best {
            for &p in &alive {
                merge_into(&mut self.nodes[p].data, key, b);
            }
        }
        Ok(best)
    }

    /// 살아 있는 노드가 가진 힌트 중 주인이 살아난 것을 넘긴다.
    pub fn handoff(&mut self) {
        for s in 0..self.nodes.len() {
            if !self.nodes[s].up {
                continue;
            }
            let hints = std::mem::take(&mut self.nodes[s].hints);
            for (owner, k, cell) in hints {
                if self.nodes[owner].up {
                    merge_into(&mut self.nodes[owner].data, &k, &cell);
                } else {
                    self.nodes[s].hints.push((owner, k, cell));
                }
            }
        }
    }
}

impl Cluster {
    /// 안티 엔트로피: 키마다 선호 목록 복제본을 서로 합친다.
    /// (실제 시스템은 65장의 머클 트리로 다른 범위만 찾는다.)
    pub fn anti_entropy(&mut self) {
        let mut keys: Vec<String> = Vec::new();
        for nd in &self.nodes {
            keys.extend(nd.data.keys().cloned());
        }
        keys.sort();
        keys.dedup();
        for k in keys {
            let pref = self.preference(&k);
            let best = pref
                .iter()
                .filter_map(|&p| self.nodes[p].data.get(&k))
                .fold(None::<Cell>, |acc, c| match acc {
                    None => Some(c.clone()),
                    Some(b) => Some(b.reconcile(c)),
                });
            if let Some(b) = best {
                for p in pref {
                    merge_into(&mut self.nodes[p].data, &k, &b);
                }
            }
        }
    }
}

fn merge_into(m: &mut BTreeMap<String, Cell>, k: &str, c: &Cell) {
    let merged = match m.get(k) {
        Some(old) => old.reconcile(c),
        None => c.clone(),
    };
    m.insert(k.to_string(), merged);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_quorum_reads_latest() {
        let mut cl = Cluster::new(5, 3, 2, 2);
        cl.write("k", Cell::live(1, "a")).unwrap();
        let p = cl.preference("k");
        cl.nodes[p[0]].up = false;
        cl.write("k", Cell::live(2, "b")).unwrap();
        cl.nodes[p[0]].up = true;
        cl.nodes[p[1]].up = false;
        // 살아 있는 p0(낡음)과 p2(새것) 에서 읽는다.
        let got = cl.read("k").unwrap().unwrap();
        assert_eq!(got.value.as_deref(), Some("b"));
        // 읽기 복구로 p0 도 고쳐졌다.
        assert_eq!(cl.nodes[p[0]].data["k"].ts, 2);
    }

    #[test]
    fn unavailable_when_too_few() {
        let mut cl = Cluster::new(3, 3, 2, 3);
        for nd in cl.nodes.iter_mut().take(2) {
            nd.up = false;
        }
        assert_eq!(
            cl.write("k", Cell::live(1, "x")),
            Err(Unavailable { acks: 1 })
        );
        assert!(cl.read("k").is_err());
    }

    /// 무작위 장애·쓰기 뒤 모두 살리고 힌트를 넘기면, 모든 키의 n 개
    /// 복제본이 모델(BTreeMap 의 LWW)과 같아진다.
    #[test]
    fn converges_after_handoff() {
        let mut cl = Cluster::new(7, 3, 2, 2);
        let mut model: BTreeMap<String, Cell> = BTreeMap::new();
        let mut s = 77u64;
        for ts in 1..2_000u64 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(3);
            let i = (s >> 33) as usize % 7;
            if (s >> 50) % 5 == 0 {
                cl.nodes[i].up = !cl.nodes[i].up;
                cl.handoff();
                continue;
            }
            let k = format!("k{}", (s >> 20) % 40);
            let cell = if (s >> 44) % 6 == 0 {
                Cell::tombstone(ts)
            } else {
                Cell::live(ts, &format!("v{ts}"))
            };
            // 정족수에 실패한 쓰기도 일부 복제본에는 남는다(롤백 없음).
            let acks = match cl.write(&k, cell.clone()) {
                Ok(()) => 1,
                Err(Unavailable { acks }) => acks,
            };
            if acks > 0 {
                merge_into(&mut model, &k, &cell);
            }
        }
        cl.nodes.iter_mut().for_each(|n| n.up = true);
        cl.handoff();
        cl.anti_entropy();
        for (k, want) in &model {
            for p in cl.preference(k) {
                assert_eq!(cl.nodes[p].data.get(k), Some(want));
            }
        }
    }
}
