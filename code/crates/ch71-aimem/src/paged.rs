//! 페이지드 KV 캐시. 토큰마다 `dim`개 실수(키·값을 합친 것)를
//! 고정 크기 블록에 담고, 시퀀스는 블록 번호 표(블록 테이블)로
//! 자기 토큰을 찾는다. 운영체제의 페이지 테이블과 같은 구조다.
//!
//! - append: $O(dim)$, 새 블록이 필요하면 빈 목록에서 $O(1)$.
//! - fork: 블록 테이블 복사 $O(blocks)$, KV 데이터 복사 없음.
//! - 공유된 마지막 블록에 쓰면 그 블록만 복사(기록 시 복사).

use std::collections::HashMap;

pub type SeqId = u32;

#[derive(Debug, PartialEq)]
pub enum KvError {
    OutOfBlocks,
    NoSuchSeq,
}

pub struct PagedKv {
    block_size: usize,
    dim: usize,
    pool: Vec<f32>,
    refcnt: Vec<u32>,
    free: Vec<usize>,
    tables: HashMap<SeqId, (Vec<usize>, usize)>,
    next_id: SeqId,
}

impl PagedKv {
    pub fn new(num_blocks: usize, block_size: usize, dim: usize) -> Self {
        PagedKv {
            block_size,
            dim,
            pool: vec![0.0; num_blocks * block_size * dim],
            refcnt: vec![0; num_blocks],
            free: (0..num_blocks).rev().collect(),
            tables: HashMap::new(),
            next_id: 0,
        }
    }

    pub fn free_blocks(&self) -> usize {
        self.free.len()
    }

    pub fn new_seq(&mut self) -> SeqId {
        let id = self.next_id;
        self.next_id += 1;
        self.tables.insert(id, (Vec::new(), 0));
        id
    }

    pub fn len(&self, s: SeqId) -> Option<usize> {
        self.tables.get(&s).map(|t| t.1)
    }

    fn alloc(&mut self) -> Result<usize, KvError> {
        let b = self.free.pop().ok_or(KvError::OutOfBlocks)?;
        self.refcnt[b] = 1;
        Ok(b)
    }

    fn release(&mut self, b: usize) {
        self.refcnt[b] -= 1;
        if self.refcnt[b] == 0 {
            self.free.push(b);
        }
    }

    fn slot(&self, b: usize, i: usize) -> std::ops::Range<usize> {
        let start = (b * self.block_size + i) * self.dim;
        start..start + self.dim
    }

    /// 토큰 하나의 KV를 덧붙인다. 실패하면 아무것도 바뀌지 않는다.
    pub fn append(&mut self, s: SeqId, kv: &[f32]) -> Result<(), KvError> {
        assert_eq!(kv.len(), self.dim);
        let (table, len) =
            self.tables.get(&s).cloned().ok_or(KvError::NoSuchSeq)?;
        let off = len % self.block_size;
        let mut table = table;
        if off == 0 {
            table.push(self.alloc()?);
        } else {
            let last = *table.last().unwrap();
            if self.refcnt[last] > 1 {
                // 기록 시 복사: 채워진 칸 off개만 새 블록에 옮긴다.
                let nb = self.alloc()?;
                for i in 0..off {
                    let (src, dst) = (self.slot(last, i), self.slot(nb, i));
                    self.pool.copy_within(src, dst.start);
                }
                self.release(last);
                *table.last_mut().unwrap() = nb;
            }
        }
        let b = *table.last().unwrap();
        let r = self.slot(b, off);
        self.pool[r].copy_from_slice(kv);
        self.tables.insert(s, (table, len + 1));
        Ok(())
    }

    /// 빔 탐색·병렬 샘플링용 분기: 블록을 공유하는 새 시퀀스.
    pub fn fork(&mut self, s: SeqId) -> Result<SeqId, KvError> {
        let t = self.tables.get(&s).cloned().ok_or(KvError::NoSuchSeq)?;
        for &b in &t.0 {
            self.refcnt[b] += 1;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tables.insert(id, t);
        Ok(id)
    }

    pub fn free_seq(&mut self, s: SeqId) -> Result<(), KvError> {
        let (t, _) = self.tables.remove(&s).ok_or(KvError::NoSuchSeq)?;
        for b in t {
            self.release(b);
        }
        Ok(())
    }

    /// 위치 `pos` 토큰의 KV. 블록 테이블로 한 번 간접 참조한다.
    pub fn read(&self, s: SeqId, pos: usize) -> Option<&[f32]> {
        let (t, len) = self.tables.get(&s)?;
        if pos >= *len {
            return None;
        }
        let b = t[pos / self.block_size];
        Some(&self.pool[self.slot(b, pos % self.block_size)])
    }

    /// 불변식: 참조 계수 합 = 블록 테이블 길이 합,
    /// 빈 블록 수 + 쓰는 블록 수 = 전체.
    pub fn check(&self) {
        let used: usize = self.tables.values().map(|t| t.0.len()).sum();
        let rc: u32 = self.refcnt.iter().sum();
        assert_eq!(rc as usize, used);
        let live = self.refcnt.iter().filter(|&&c| c > 0).count();
        assert_eq!(live + self.free.len(), self.refcnt.len());
        for (t, len) in self.tables.values() {
            assert_eq!(t.len(), len.div_ceil(self.block_size));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 =
                self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            self.0 >> 33
        }
    }

    #[test]
    fn random_ops_match_naive() {
        let dim = 3;
        let mut kv = PagedKv::new(40, 4, dim);
        let mut naive: HashMap<SeqId, Vec<Vec<f32>>> = HashMap::new();
        let mut rng = Lcg(42);
        for step in 0..20_000 {
            let ids: Vec<SeqId> = naive.keys().copied().collect();
            let op = rng.next() % 10;
            if ids.is_empty() || op == 0 {
                naive.insert(kv.new_seq(), Vec::new());
            } else {
                let s = ids[rng.next() as usize % ids.len()];
                match op {
                    1 => {
                        let c = kv.fork(s).unwrap();
                        naive.insert(c, naive[&s].clone());
                    }
                    2 => {
                        kv.free_seq(s).unwrap();
                        naive.remove(&s);
                    }
                    _ => {
                        let v: Vec<f32> = (0..dim)
                            .map(|d| (step * 3 + d) as f32)
                            .collect();
                        match kv.append(s, &v) {
                            Ok(()) => naive.get_mut(&s).unwrap().push(v),
                            Err(KvError::OutOfBlocks) => {
                                kv.free_seq(s).unwrap();
                                naive.remove(&s);
                            }
                            Err(e) => panic!("{e:?}"),
                        }
                    }
                }
            }
            kv.check();
            if step % 97 == 0 {
                for (s, toks) in &naive {
                    assert_eq!(kv.len(*s), Some(toks.len()));
                    for (p, t) in toks.iter().enumerate() {
                        assert_eq!(kv.read(*s, p), Some(&t[..]));
                    }
                }
            }
        }
    }

    #[test]
    fn fork_shares_until_write() {
        let mut kv = PagedKv::new(8, 4, 1);
        let a = kv.new_seq();
        for i in 0..6 {
            kv.append(a, &[i as f32]).unwrap();
        }
        assert_eq!(kv.free_blocks(), 6);
        let b = kv.fork(a).unwrap();
        assert_eq!(kv.free_blocks(), 6);
        kv.append(b, &[100.0]).unwrap(); // 마지막 블록만 복사
        assert_eq!(kv.free_blocks(), 5);
        assert_eq!(kv.read(a, 6), None);
        assert_eq!(kv.read(b, 6), Some(&[100.0][..]));
        assert_eq!(kv.read(b, 5), Some(&[5.0][..]));
        kv.free_seq(a).unwrap();
        kv.free_seq(b).unwrap();
        assert_eq!(kv.free_blocks(), 8);
    }

    #[test]
    fn out_of_blocks_leaves_state_unchanged() {
        let mut kv = PagedKv::new(1, 2, 1);
        let a = kv.new_seq();
        kv.append(a, &[1.0]).unwrap();
        kv.append(a, &[2.0]).unwrap();
        assert_eq!(kv.append(a, &[3.0]), Err(KvError::OutOfBlocks));
        assert_eq!(kv.len(a), Some(2));
        kv.check();
    }
}
