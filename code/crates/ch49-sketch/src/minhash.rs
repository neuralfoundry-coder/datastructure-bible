//! 민해시(MinHash)와 LSH 밴딩.

use crate::{hash_with_seed, mix64};
use std::collections::HashMap;
use std::hash::Hash;

/// k개 해시 함수의 최솟값으로 만든 집합 서명.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinHash {
    sig: Vec<u64>,
}

impl MinHash {
    /// 빈 집합의 서명(모든 칸이 u64::MAX).
    pub fn new(k: usize) -> Self {
        MinHash {
            sig: vec![u64::MAX; k],
        }
    }

    /// 원소를 넣는다. O(k). 기본 해시 하나를 k번 다시 섞는다.
    pub fn add<T: Hash + ?Sized>(&mut self, x: &T) {
        let base = hash_with_seed(x, 0x5eed);
        for (i, s) in self.sig.iter_mut().enumerate() {
            let h = mix64(base ^ mix64(i as u64 + 1));
            if h < *s {
                *s = h;
            }
        }
    }

    /// 집합 전체로 서명을 만든다. O(k·|set|).
    pub fn from_iter<T, I>(k: usize, it: I) -> Self
    where
        T: Hash,
        I: IntoIterator<Item = T>,
    {
        let mut m = MinHash::new(k);
        for x in it {
            m.add(&x);
        }
        m
    }

    /// 자카드 유사도 추정: 같은 칸의 비율. O(k).
    pub fn jaccard(&self, other: &Self) -> f64 {
        assert_eq!(self.sig.len(), other.sig.len());
        let eq = self
            .sig
            .iter()
            .zip(&other.sig)
            .filter(|(a, b)| a == b)
            .count();
        eq as f64 / self.sig.len() as f64
    }

    /// 서명 슬라이스.
    pub fn signature(&self) -> &[u64] {
        &self.sig
    }
}

/// b개 밴드 × r행 LSH. 한 밴드라도 같으면 후보 쌍이다.
/// 후보 확률은 1 - (1 - s^r)^b.
pub fn lsh_candidates(
    sigs: &[MinHash],
    b: usize,
    r: usize,
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for band in 0..b {
        let mut buckets: HashMap<&[u64], Vec<usize>> = HashMap::new();
        for (id, m) in sigs.iter().enumerate() {
            let key = &m.sig[band * r..(band + 1) * r];
            buckets.entry(key).or_default().push(id);
        }
        for ids in buckets.values() {
            for i in 0..ids.len() {
                for j in i + 1..ids.len() {
                    out.push((ids[i], ids[j]));
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn exact(a: &HashSet<u32>, b: &HashSet<u32>) -> f64 {
        let i = a.intersection(b).count() as f64;
        let u = a.union(b).count() as f64;
        i / u
    }

    #[test]
    fn identical_and_disjoint() {
        let a = MinHash::from_iter(64, 0..100u32);
        let b = MinHash::from_iter(64, 0..100u32);
        let c = MinHash::from_iter(64, 1000..1100u32);
        assert_eq!(a.jaccard(&b), 1.0);
        assert!(a.jaccard(&c) < 0.05);
    }

    #[test]
    fn estimate_close_to_exact() {
        for &(lo, hi) in &[(0u32, 1000u32), (300, 1300), (700, 1700)] {
            let a: HashSet<u32> = (0..1000).collect();
            let b: HashSet<u32> = (lo..hi).collect();
            let ma = MinHash::from_iter(512, a.iter());
            let mb = MinHash::from_iter(512, b.iter());
            let err = (ma.jaccard(&mb) - exact(&a, &b)).abs();
            assert!(err < 0.07, "err={err}");
        }
    }

    #[test]
    fn lsh_finds_near_duplicates() {
        let base: Vec<u32> = (0..500).collect();
        let near: Vec<u32> = (10..510).collect(); // s ≈ 0.96
        let far: Vec<u32> = (5000..5500).collect();
        let sigs = vec![
            MinHash::from_iter(100, base),
            MinHash::from_iter(100, near),
            MinHash::from_iter(100, far),
        ];
        let c = lsh_candidates(&sigs, 20, 5);
        assert!(c.contains(&(0, 1)));
        assert!(!c.contains(&(0, 2)));
    }
}
