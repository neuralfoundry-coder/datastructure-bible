//! 정적 완전 해싱: 해시 후 변위(hash and displace, CHD 계열).
//!
//! 키 집합이 고정되어 있을 때, 충돌이 전혀 없는 표를 만든다.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

/// 완전 해시 맵. 탐색 최악 O(1): 해시 두 번 + 비교 한 번.
/// 구축은 기대 O(n). 표 크기 m = n(적재율 100%).
pub struct PerfectMap<K, V, S = RandomState> {
    /// 버킷별 변위 값 d.
    disp: Vec<u32>,
    slots: Vec<Option<(K, V)>>,
    hasher: S,
}

/// 버킷 하나에 평균 몇 개의 키를 넣을지(λ).
const LAMBDA: usize = 4;

impl<K: Hash + Eq, V> PerfectMap<K, V, RandomState> {
    /// 중복 키가 있으면 None.
    pub fn build(entries: Vec<(K, V)>) -> Option<Self> {
        Self::build_with(entries, RandomState::new())
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> PerfectMap<K, V, S> {
    fn bucket(&self, k: &K) -> usize {
        self.hasher.hash_one((u32::MAX, k)) as usize % self.disp.len()
    }

    fn slot(hasher: &S, d: u32, k: &K, m: usize) -> usize {
        hasher.hash_one((d, k)) as usize % m
    }

    /// 해셔를 지정해 구축한다.
    pub fn build_with(entries: Vec<(K, V)>, hasher: S) -> Option<Self> {
        let n = entries.len().max(1);
        let r = n.div_ceil(LAMBDA);
        let mut me = PerfectMap {
            disp: vec![0; r],
            slots: (0..n).map(|_| None).collect(),
            hasher,
        };
        // 1. 키를 r개의 버킷으로 나눈다.
        let mut buckets: Vec<Vec<(K, V)>> =
            (0..r).map(|_| Vec::new()).collect();
        for (k, v) in entries {
            let b = me.bucket(&k);
            buckets[b].push((k, v));
        }
        // 2. 큰 버킷부터 처리한다(자유 칸이 많을 때 어려운 것부터).
        let mut order: Vec<usize> = (0..r).collect();
        order.sort_by_key(|&b| std::cmp::Reverse(buckets[b].len()));
        let mut taken = vec![false; n];
        for b in order {
            let items = std::mem::take(&mut buckets[b]);
            if items.is_empty() {
                continue;
            }
            // 3. 버킷 전체가 빈 칸에 겹치지 않고 들어가는 d를 찾는다.
            let mut d = 0u32;
            let pos = loop {
                let pos: Vec<usize> = items
                    .iter()
                    .map(|(k, _)| Self::slot(&me.hasher, d, k, n))
                    .collect();
                let mut ok = pos.iter().all(|&p| !taken[p]);
                let mut sorted = pos.clone();
                sorted.sort_unstable();
                sorted.dedup();
                ok &= sorted.len() == pos.len();
                if ok {
                    break pos;
                }
                if items.len() > 1 && d > 1 << 16 {
                    // 같은 키가 둘 이상이면 영원히 실패한다.
                    return None;
                }
                d += 1;
            };
            me.disp[b] = d;
            for ((k, v), p) in items.into_iter().zip(pos) {
                taken[p] = true;
                me.slots[p] = Some((k, v));
            }
        }
        Some(me)
    }

    /// 값 찾기. 최악 O(1).
    pub fn get(&self, key: &K) -> Option<&V> {
        let d = self.disp[self.bucket(key)];
        let p = Self::slot(&self.hasher, d, key, self.slots.len());
        match &self.slots[p] {
            Some((k, v)) if k == key => Some(v),
            _ => None,
        }
    }

    /// 키 개수.
    pub fn len(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 변위 표가 차지하는 비트 수(키당 약 32/λ 비트).
    pub fn disp_bits(&self) -> usize {
        self.disp.len() * 32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashSet;

    #[test]
    fn all_keys_found() {
        let mut r = Rng(2024);
        let mut keys = HashSet::new();
        while keys.len() < 5000 {
            keys.insert(r.next());
        }
        let v: Vec<_> = keys.iter().map(|&k| (k, k ^ 1)).collect();
        let pm = PerfectMap::build(v).unwrap();
        assert_eq!(pm.len(), 5000);
        for &k in &keys {
            assert_eq!(pm.get(&k), Some(&(k ^ 1)));
        }
        for _ in 0..5000 {
            let k = r.next();
            if !keys.contains(&k) {
                assert_eq!(pm.get(&k), None);
            }
        }
    }

    #[test]
    fn duplicates_rejected() {
        let v = vec![(1, 'a'), (2, 'b'), (1, 'c')];
        assert!(PerfectMap::build(v).is_none());
    }

    #[test]
    fn tiny_and_empty() {
        let pm = PerfectMap::build(Vec::<(u8, u8)>::new()).unwrap();
        assert!(pm.is_empty());
        assert_eq!(pm.get(&0), None);
        let pm = PerfectMap::build(vec![("키", 1)]).unwrap();
        assert_eq!(pm.get(&"키"), Some(&1));
    }
}
