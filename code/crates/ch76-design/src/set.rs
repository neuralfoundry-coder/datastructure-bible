//! 같은 인터페이스를 가진 후보 구조들. 설계 과정에서는 "무엇이 더
//! 빠른가"보다 "어떤 접근 패턴에서 무엇이 얼마나 일하는가"를 먼저 잰다.
//! 그래서 각 구조는 키 비교·탐사 횟수(probes)를 센다. 이 수는 기계와
//! 무관하게 재현되므로 벽시계 시간보다 먼저 볼 지표가 된다.

use std::cell::Cell;

/// u64 키 집합의 공통 인터페이스.
pub trait KeySet {
    fn name(&self) -> &'static str;
    /// 새로 넣었으면 true.
    fn insert(&mut self, k: u64) -> bool;
    fn contains(&self, k: u64) -> bool;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// 지금까지의 누적 비교·탐사 횟수.
    fn probes(&self) -> u64;
    /// 대략적인 바이트 사용량.
    fn bytes(&self) -> usize;
}

/// 정렬 배열 + 이진 탐색. 조회 O(log n), 삽입 O(n).
/// 메모리가 가장 작고 캐시 친화적이다. 거의 읽기만 하는 집합에 맞다.
#[derive(Default)]
pub struct SortedVecSet {
    keys: Vec<u64>,
    probes: Cell<u64>,
}

impl SortedVecSet {
    pub fn new() -> Self {
        Self::default()
    }
    /// 한꺼번에 만든다: O(n log n). 정렬 후 중복 제거.
    pub fn from_keys(mut keys: Vec<u64>) -> Self {
        keys.sort_unstable();
        keys.dedup();
        SortedVecSet {
            keys,
            probes: Cell::new(0),
        }
    }
    fn search(&self, k: u64) -> Result<usize, usize> {
        let (mut lo, mut hi) = (0, self.keys.len());
        let mut p = 0;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            p += 1;
            match self.keys[mid].cmp(&k) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    self.probes.set(self.probes.get() + p);
                    return Ok(mid);
                }
            }
        }
        self.probes.set(self.probes.get() + p);
        Err(lo)
    }
}

impl KeySet for SortedVecSet {
    fn name(&self) -> &'static str {
        "sorted-vec"
    }
    fn insert(&mut self, k: u64) -> bool {
        match self.search(k) {
            Ok(_) => false,
            Err(i) => {
                self.keys.insert(i, k);
                true
            }
        }
    }
    fn contains(&self, k: u64) -> bool {
        self.search(k).is_ok()
    }
    fn len(&self) -> usize {
        self.keys.len()
    }
    fn probes(&self) -> u64 {
        self.probes.get()
    }
    fn bytes(&self) -> usize {
        self.keys.capacity() * 8
    }
}

const EMPTY: u64 = u64::MAX; // 예약 값: 이 키는 넣을 수 없다

/// 선형 탐사 개방 주소 해시 집합. 조회·삽입 기대 O(1).
/// 적재율 상한 `max_load`를 넘으면 두 배로 늘린다.
pub struct LinearSet {
    slots: Vec<u64>,
    len: usize,
    seed: u64,
    max_load: f64,
    probes: Cell<u64>,
}

impl LinearSet {
    /// seed는 해시를 뒤섞는 비밀값이다(78장의 해시 플러딩 방어).
    pub fn new(seed: u64, max_load: f64) -> Self {
        assert!(max_load > 0.0 && max_load < 1.0);
        LinearSet {
            slots: vec![EMPTY; 8],
            len: 0,
            seed: seed | 1,
            max_load,
            probes: Cell::new(0),
        }
    }
    fn slot_of(&self, k: u64) -> usize {
        // 곱셈 섞기 + 상위 비트 사용(피보나치 해싱 변형)
        let h = (k ^ self.seed).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let bits = self.slots.len().trailing_zeros();
        (h >> (64 - bits)) as usize
    }
    fn find(&self, k: u64) -> (bool, usize) {
        let mask = self.slots.len() - 1;
        let mut i = self.slot_of(k);
        let mut p = 0;
        loop {
            p += 1;
            let s = self.slots[i];
            if s == k || s == EMPTY {
                self.probes.set(self.probes.get() + p);
                return (s == k, i);
            }
            i = (i + 1) & mask;
        }
    }
    fn grow(&mut self) {
        let n = self.slots.len() * 2;
        let old = std::mem::replace(&mut self.slots, vec![EMPTY; n]);
        self.len = 0;
        for k in old.into_iter().filter(|&k| k != EMPTY) {
            let (_, i) = self.find(k);
            self.slots[i] = k;
            self.len += 1;
        }
    }
}

impl KeySet for LinearSet {
    fn name(&self) -> &'static str {
        "linear-probe"
    }
    fn insert(&mut self, k: u64) -> bool {
        assert_ne!(k, EMPTY, "예약 키");
        if (self.len + 1) as f64 > self.max_load * self.slots.len() as f64 {
            self.grow();
        }
        let (found, i) = self.find(k);
        if found {
            return false;
        }
        self.slots[i] = k;
        self.len += 1;
        true
    }
    fn contains(&self, k: u64) -> bool {
        k != EMPTY && self.find(k).0
    }
    fn len(&self) -> usize {
        self.len
    }
    fn probes(&self) -> u64 {
        self.probes.get()
    }
    fn bytes(&self) -> usize {
        self.slots.len() * 8
    }
}

/// 접근 패턴을 이용하는 구조: 작은 직접 사상 캐시를 앞에 두고,
/// 놓치면 뒤의 집합에 묻는다. 지프 분포처럼 소수 키에 몰리는 부하에서
/// 평균 비용이 크게 준다. 균등 부하에서는 오히려 손해다.
pub struct FrontCache<S: KeySet> {
    cache: Vec<Cell<u64>>,
    back: S,
    hits: Cell<u64>,
    probes: Cell<u64>,
}

impl<S: KeySet> FrontCache<S> {
    /// `slots`는 2의 거듭제곱.
    pub fn new(back: S, slots: usize) -> Self {
        assert!(slots.is_power_of_two());
        FrontCache {
            cache: (0..slots).map(|_| Cell::new(EMPTY)).collect(),
            back,
            hits: Cell::new(0),
            probes: Cell::new(0),
        }
    }
    pub fn hits(&self) -> u64 {
        self.hits.get()
    }
    fn slot(&self, k: u64) -> usize {
        let h = k.wrapping_mul(0xD6E8_FEB8_6659_FD93);
        (h >> 40) as usize & (self.cache.len() - 1)
    }
}

impl<S: KeySet> KeySet for FrontCache<S> {
    fn name(&self) -> &'static str {
        "front-cache"
    }
    fn insert(&mut self, k: u64) -> bool {
        self.back.insert(k)
    }
    fn contains(&self, k: u64) -> bool {
        self.probes.set(self.probes.get() + 1);
        let c = &self.cache[self.slot(k)];
        if c.get() == k {
            self.hits.set(self.hits.get() + 1);
            return true;
        }
        let found = self.back.contains(k);
        if found {
            c.set(k); // 음성 결과는 캐시하지 않는다(삭제 없음 가정)
        }
        found
    }
    fn len(&self) -> usize {
        self.back.len()
    }
    fn probes(&self) -> u64 {
        self.probes.get() + self.back.probes()
    }
    fn bytes(&self) -> usize {
        self.cache.len() * 8 + self.back.bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zipf::Rng;
    use std::collections::HashSet;

    fn against_std<S: KeySet>(mut s: S, seed: u64) {
        let mut rng = Rng::new(seed);
        let mut model = HashSet::new();
        for _ in 0..20_000 {
            let k = rng.below(3000);
            if rng.below(2) == 0 {
                assert_eq!(s.insert(k), model.insert(k));
            } else {
                assert_eq!(s.contains(k), model.contains(&k));
            }
            assert_eq!(s.len(), model.len());
        }
        assert!(!s.contains(5000));
    }

    #[test]
    fn sorted_vec_vs_std() {
        against_std(SortedVecSet::new(), 1);
    }

    #[test]
    fn linear_vs_std() {
        against_std(LinearSet::new(77, 0.7), 2);
        against_std(LinearSet::new(0, 0.9), 3);
    }

    #[test]
    fn front_cache_vs_std() {
        against_std(FrontCache::new(LinearSet::new(5, 0.5), 64), 4);
        against_std(FrontCache::new(SortedVecSet::new(), 1), 5);
    }

    #[test]
    fn edges() {
        let s = SortedVecSet::from_keys(vec![3, 1, 3, 2]);
        assert_eq!(s.len(), 3);
        assert!(s.contains(2) && !s.contains(0));
        let e = SortedVecSet::new();
        assert!(e.is_empty() && !e.contains(1));
        let mut l = LinearSet::new(1, 0.5);
        assert!(!l.contains(u64::MAX));
        assert!(l.insert(0) && !l.insert(0));
    }
}
