//! 이상적 캐시 모형: 크기 `m` 바이트, 블록 `b` 바이트, LRU 교체.
use std::collections::HashMap;

/// 블록 단위 LRU 캐시 시뮬레이터.
///
/// `access`는 해시 표 조회와 LRU 갱신으로 평균 O(1)이다
/// (축출 시에는 O(m/b) 선형 탐색).
#[derive(Debug)]
pub struct CacheSim {
    block: usize,
    lines: usize,
    clock: u64,
    /// 블록 번호 -> 마지막 사용 시각
    resident: HashMap<usize, u64>,
    pub hits: u64,
    pub misses: u64,
}

impl CacheSim {
    /// `cache_bytes / block_bytes`개의 줄을 가진 캐시를 만든다.
    pub fn new(cache_bytes: usize, block_bytes: usize) -> Self {
        assert!(block_bytes > 0 && cache_bytes >= block_bytes);
        CacheSim {
            block: block_bytes,
            lines: cache_bytes / block_bytes,
            clock: 0,
            resident: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    /// 바이트 주소 `addr`를 읽는다. 미스면 `true`.
    pub fn access(&mut self, addr: usize) -> bool {
        self.clock += 1;
        let blk = addr / self.block;
        if let Some(t) = self.resident.get_mut(&blk) {
            *t = self.clock;
            self.hits += 1;
            return false;
        }
        self.misses += 1;
        if self.resident.len() == self.lines {
            let (&old, _) = self
                .resident
                .iter()
                .min_by_key(|(_, &t)| t)
                .expect("캐시가 비어 있지 않다");
            self.resident.remove(&old);
        }
        self.resident.insert(blk, self.clock);
        true
    }

    /// `[addr, addr+len)` 범위를 읽는다(여러 블록에 걸칠 수 있다).
    pub fn access_range(&mut self, addr: usize, len: usize) {
        if len == 0 {
            return;
        }
        let first = addr / self.block;
        let last = (addr + len - 1) / self.block;
        for blk in first..=last {
            self.access(blk * self.block);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    /// 나이브 LRU: 최근 사용 순서 리스트.
    fn naive(block: usize, lines: usize, addrs: &[usize]) -> u64 {
        let mut order: Vec<usize> = Vec::new();
        let mut miss = 0;
        for &a in addrs {
            let b = a / block;
            if let Some(p) = order.iter().position(|&x| x == b) {
                order.remove(p);
            } else {
                miss += 1;
                if order.len() == lines {
                    order.remove(0);
                }
            }
            order.push(b);
        }
        miss
    }

    #[test]
    fn matches_naive_lru() {
        let mut r = Rng::new(7);
        for _ in 0..50 {
            let addrs: Vec<usize> =
                (0..500).map(|_| r.below(2048) as usize).collect();
            let mut c = CacheSim::new(256, 32);
            for &a in &addrs {
                c.access(a);
            }
            assert_eq!(c.misses, naive(32, 8, &addrs));
            assert_eq!(c.hits + c.misses, 500);
        }
    }

    #[test]
    fn sequential_scan_misses_once_per_block() {
        let mut c = CacheSim::new(1024, 64);
        for a in 0..64 * 100 {
            c.access(a);
        }
        assert_eq!(c.misses, 100);
    }

    #[test]
    fn range_spanning_two_blocks() {
        let mut c = CacheSim::new(1024, 64);
        c.access_range(60, 8);
        assert_eq!(c.misses, 2);
        c.access_range(0, 0);
        assert_eq!(c.misses, 2);
    }
}
