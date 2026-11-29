//! GPU 해시 테이블 스타일의 락프리 선형 탐사 표(u64 -> u64).
//! 수천 개 스레드가 동시에 삽입하는 GPU에서는 락 대신 "빈 키 칸을
//! CAS로 차지"하는 방식을 쓴다. 크기는 고정이고 삭제는 없다.
use crate::mix64;
use std::sync::atomic::{AtomicU64, Ordering::*};

/// 빈 칸 표시. 사용자는 이 키를 넣을 수 없다.
pub const EMPTY_KEY: u64 = u64::MAX;

#[derive(Debug, PartialEq, Eq)]
pub enum InsertError {
    Full,
    ReservedKey,
}

pub struct GpuHash {
    keys: Box<[AtomicU64]>,
    vals: Box<[AtomicU64]>,
    mask: usize,
}

impl GpuHash {
    /// 칸 수는 `cap` 이상의 2의 거듭제곱.
    pub fn new(cap: usize) -> Self {
        let n = cap.next_power_of_two().max(2);
        let mk = |v| (0..n).map(|_| AtomicU64::new(v)).collect();
        GpuHash {
            keys: mk(EMPTY_KEY),
            vals: mk(0),
            mask: n - 1,
        }
    }

    /// 삽입 또는 값 덮어쓰기. 기대 O(1/(1-α)) 탐사(α: 적재율).
    /// 동시 호출 안전. 같은 키에 대한 동시 쓰기는 어느 하나가 남는다.
    pub fn insert(&self, k: u64, v: u64) -> Result<(), InsertError> {
        if k == EMPTY_KEY {
            return Err(InsertError::ReservedKey);
        }
        let mut i = mix64(k) as usize & self.mask;
        for _ in 0..=self.mask {
            let cur = self.keys[i].load(Acquire);
            let owned = cur == k
                || (cur == EMPTY_KEY
                    && match self.keys[i]
                        .compare_exchange(EMPTY_KEY, k, AcqRel, Acquire)
                    {
                        Ok(_) => true,
                        Err(actual) => actual == k,
                    });
            if owned {
                // 키를 먼저 공개하고 값을 나중에 쓴다. 그 사이 읽는
                // 쪽은 0(기본값)을 볼 수 있다: GPU 표의 흔한 약속.
                self.vals[i].store(v, Release);
                return Ok(());
            }
            i = (i + 1) & self.mask;
        }
        Err(InsertError::Full)
    }

    /// 조회. 빈 칸을 만나면 없는 것이다.
    pub fn get(&self, k: u64) -> Option<u64> {
        if k == EMPTY_KEY {
            return None;
        }
        let mut i = mix64(k) as usize & self.mask;
        for _ in 0..=self.mask {
            match self.keys[i].load(Acquire) {
                x if x == k => return Some(self.vals[i].load(Acquire)),
                EMPTY_KEY => return None,
                _ => i = (i + 1) & self.mask,
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashMap;

    #[test]
    fn reserved_and_full() {
        let t = GpuHash::new(2);
        assert_eq!(t.insert(EMPTY_KEY, 1), Err(InsertError::ReservedKey));
        assert!(t.insert(1, 1).is_ok() && t.insert(2, 2).is_ok());
        assert_eq!(t.insert(3, 3), Err(InsertError::Full));
        assert_eq!(t.insert(2, 7), Ok(()));
        assert_eq!(t.get(2), Some(7));
        assert_eq!(t.get(3), None);
    }

    #[test]
    fn single_thread_against_hashmap() {
        let mut r = Rng::new(31);
        let t = GpuHash::new(8192);
        let mut m = HashMap::new();
        for _ in 0..6000 {
            let (k, v) = (r.below(4000), r.next_u64());
            t.insert(k, v).unwrap();
            m.insert(k, v);
        }
        for k in 0..4100 {
            assert_eq!(t.get(k), m.get(&k).copied());
        }
    }

    #[test]
    fn concurrent_disjoint_inserts() {
        let t = GpuHash::new(1 << 16);
        let threads = 8u64;
        let per = 5000u64;
        std::thread::scope(|s| {
            for id in 0..threads {
                let t = &t;
                s.spawn(move || {
                    for j in 0..per {
                        let k = id * per + j;
                        t.insert(k, k * 2).unwrap();
                    }
                });
            }
        });
        for k in 0..threads * per {
            assert_eq!(t.get(k), Some(k * 2));
        }
    }

    #[test]
    fn concurrent_same_keys_one_slot_each() {
        let t = GpuHash::new(1024);
        std::thread::scope(|s| {
            for id in 0..8u64 {
                let t = &t;
                s.spawn(move || {
                    for k in 0..500 {
                        t.insert(k, id).unwrap();
                    }
                });
            }
        });
        // 키마다 칸이 정확히 하나여야 한다(중복 칸 없음).
        let used = t.keys.iter().filter(|k| k.load(Relaxed) != EMPTY_KEY);
        assert_eq!(used.count(), 500);
        for k in 0..500 {
            assert!(t.get(k).unwrap() < 8);
        }
    }
}
