//! 다중 집합(bag): 원소마다 개수를 센다.

use crate::linear::LinearMap;
use std::hash::Hash;

/// 해시 다중 집합. 개수가 0이 되면 원소를 지운다(불변식:
/// 저장된 개수는 항상 1 이상).
pub struct Multiset<T> {
    counts: LinearMap<T, usize>,
    total: usize,
}

impl<T: Hash + Eq + Clone> Default for Multiset<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Hash + Eq + Clone> Multiset<T> {
    /// 빈 다중 집합.
    pub fn new() -> Self {
        Multiset {
            counts: LinearMap::new(),
            total: 0,
        }
    }

    /// n개 더한다. 기대 O(1).
    pub fn insert_n(&mut self, x: T, n: usize) {
        if n == 0 {
            return;
        }
        self.total += n;
        match self.counts.get_mut(&x) {
            Some(c) => *c += n,
            None => {
                self.counts.insert(x, n);
            }
        }
    }

    /// 하나 더한다.
    pub fn insert(&mut self, x: T) {
        self.insert_n(x, 1);
    }

    /// 최대 n개 뺀다. 실제로 뺀 개수를 돌려준다.
    pub fn remove_n(&mut self, x: &T, n: usize) -> usize {
        let c = match self.counts.get_mut(x) {
            Some(c) => c,
            None => return 0,
        };
        let k = n.min(*c);
        *c -= k;
        if *c == 0 {
            self.counts.remove(x);
        }
        self.total -= k;
        k
    }

    /// 개수. 없으면 0.
    pub fn count(&self, x: &T) -> usize {
        self.counts.get(x).copied().unwrap_or(0)
    }

    /// 전체 원소 수(중복 포함).
    pub fn total(&self) -> usize {
        self.total
    }

    /// 서로 다른 원소 수.
    pub fn distinct(&self) -> usize {
        self.counts.len()
    }

    /// (원소, 개수) 반복자.
    pub fn iter(&self) -> impl Iterator<Item = (&T, usize)> {
        self.counts.iter().map(|(k, &c)| (k, c))
    }

    /// 다중 집합 합: 개수를 더한다.
    pub fn sum(&self, other: &Self) -> Self {
        let mut out = Multiset::new();
        for (x, c) in self.iter().chain(other.iter()) {
            out.insert_n(x.clone(), c);
        }
        out
    }

    /// 다중 집합 교집합: 개수의 최솟값.
    pub fn intersection(&self, other: &Self) -> Self {
        let mut out = Multiset::new();
        for (x, c) in self.iter() {
            out.insert_n(x.clone(), c.min(other.count(x)));
        }
        out
    }

    /// 다중 집합 합집합: 개수의 최댓값.
    pub fn union(&self, other: &Self) -> Self {
        let mut out = Multiset::new();
        for (x, c) in self.iter() {
            out.insert_n(x.clone(), c.max(other.count(x)));
        }
        for (x, c) in other.iter() {
            if self.count(x) == 0 {
                out.insert_n(x.clone(), c);
            }
        }
        out
    }

    /// 가장 많은 k개(개수 내림차순). O(d log d).
    pub fn most_common(&self, k: usize) -> Vec<(T, usize)> {
        let mut v: Vec<(T, usize)> =
            self.iter().map(|(x, c)| (x.clone(), c)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.truncate(k);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashMap;

    #[test]
    fn matches_counting_hashmap() {
        let mut r = Rng(5);
        let mut ms = Multiset::new();
        let mut m: HashMap<u64, usize> = HashMap::new();
        for _ in 0..20_000 {
            let x = r.below(100);
            let n = r.below(4) as usize;
            if r.below(2) == 0 {
                ms.insert_n(x, n);
                if n > 0 {
                    *m.entry(x).or_default() += n;
                }
            } else {
                let c = m.get(&x).copied().unwrap_or(0);
                let k = n.min(c);
                assert_eq!(ms.remove_n(&x, n), k);
                if c == k && c > 0 {
                    m.remove(&x);
                } else if k > 0 {
                    *m.get_mut(&x).unwrap() -= k;
                }
            }
            assert_eq!(ms.count(&x), m.get(&x).copied().unwrap_or(0));
        }
        assert_eq!(ms.distinct(), m.len());
        assert_eq!(ms.total(), m.values().sum::<usize>());
    }

    #[test]
    fn bag_algebra() {
        let a: Multiset<char> = {
            let mut a = Multiset::new();
            "banana".chars().for_each(|c| a.insert(c));
            a
        };
        let mut b = Multiset::new();
        "bandana".chars().for_each(|c| b.insert(c));
        assert_eq!(a.count(&'a'), 3);
        let i = a.intersection(&b);
        assert_eq!(
            (i.count(&'a'), i.count(&'n'), i.count(&'d')),
            (3, 2, 0)
        );
        let u = a.union(&b);
        assert_eq!((u.count(&'d'), u.total()), (1, 7));
        assert_eq!(a.sum(&b).total(), 13);
        assert_eq!(a.most_common(1), vec![('a', 3)]);
    }
}
