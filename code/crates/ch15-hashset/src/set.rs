//! 해시 집합과 집합 연산.

use crate::linear::LinearMap;
use std::hash::Hash;

/// 해시 집합. 원소 하나에 값 `()`를 붙인 맵이다.
/// `()`는 크기가 0이라 공간을 더 쓰지 않는다.
pub struct HashSet<T> {
    map: LinearMap<T, ()>,
}

impl<T: Hash + Eq> Default for HashSet<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Hash + Eq> FromIterator<T> for HashSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let mut s = HashSet::new();
        for x in it {
            s.insert(x);
        }
        s
    }
}

impl<T: Hash + Eq> HashSet<T> {
    /// 빈 집합.
    pub fn new() -> Self {
        HashSet {
            map: LinearMap::new(),
        }
    }

    /// 원소 수.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// 넣기. 새로 들어갔으면 true. 기대 O(1).
    pub fn insert(&mut self, x: T) -> bool {
        self.map.insert(x, ()).is_none()
    }

    /// 원소인가. 기대 O(1).
    pub fn contains(&self, x: &T) -> bool {
        self.map.get(x).is_some()
    }

    /// 빼기. 있었으면 true.
    pub fn remove(&mut self, x: &T) -> bool {
        self.map.remove(x).is_some()
    }

    /// 원소 반복자.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.map.iter().map(|(k, _)| k)
    }

    /// 작은 쪽을 돌며 큰 쪽에 묻는다: O(min(|A|, |B|)).
    pub fn intersection<'a>(
        &'a self,
        other: &'a Self,
    ) -> impl Iterator<Item = &'a T> {
        let (small, big) = if self.len() <= other.len() {
            (self, other)
        } else {
            (other, self)
        };
        small.iter().filter(move |x| big.contains(x))
    }

    /// A − B: O(|A|).
    pub fn difference<'a>(
        &'a self,
        other: &'a Self,
    ) -> impl Iterator<Item = &'a T> {
        self.iter().filter(move |x| !other.contains(x))
    }

    /// A ∪ B: O(|A| + |B|).
    pub fn union<'a>(
        &'a self,
        other: &'a Self,
    ) -> impl Iterator<Item = &'a T> {
        self.iter().chain(other.difference(self))
    }

    /// A △ B: O(|A| + |B|).
    pub fn symmetric_difference<'a>(
        &'a self,
        other: &'a Self,
    ) -> impl Iterator<Item = &'a T> {
        self.difference(other).chain(other.difference(self))
    }

    /// A ⊆ B. 크기부터 보고 빨리 끝낸다.
    pub fn is_subset(&self, other: &Self) -> bool {
        self.len() <= other.len() && self.iter().all(|x| other.contains(x))
    }

    /// 서로소인가.
    pub fn is_disjoint(&self, other: &Self) -> bool {
        self.intersection(other).next().is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashSet as Std;

    fn sorted<'a>(it: impl Iterator<Item = &'a u64>) -> Vec<u64> {
        let mut v: Vec<u64> = it.copied().collect();
        v.sort();
        v
    }

    #[test]
    fn set_ops_match_std() {
        let mut r = Rng(11);
        for _ in 0..50 {
            let na = r.below(200) as usize;
            let nb = r.below(200) as usize;
            let a: Vec<u64> = (0..na).map(|_| r.below(300)).collect();
            let b: Vec<u64> = (0..nb).map(|_| r.below(300)).collect();
            let (x, y): (HashSet<u64>, HashSet<u64>) =
                (a.iter().copied().collect(), b.iter().copied().collect());
            let (sx, sy): (Std<u64>, Std<u64>) =
                (a.iter().copied().collect(), b.iter().copied().collect());
            assert_eq!(x.len(), sx.len());
            assert_eq!(
                sorted(x.intersection(&y)),
                sorted(sx.intersection(&sy))
            );
            assert_eq!(sorted(x.union(&y)), sorted(sx.union(&sy)));
            assert_eq!(
                sorted(x.difference(&y)),
                sorted(sx.difference(&sy))
            );
            assert_eq!(
                sorted(x.symmetric_difference(&y)),
                sorted(sx.symmetric_difference(&sy))
            );
            assert_eq!(x.is_subset(&y), sx.is_subset(&sy));
            assert_eq!(x.is_disjoint(&y), sx.is_disjoint(&sy));
        }
    }

    #[test]
    fn empty_edges() {
        let e: HashSet<u64> = HashSet::new();
        let a: HashSet<u64> = [1, 2].into_iter().collect();
        assert!(e.is_subset(&a));
        assert!(e.is_disjoint(&a));
        assert!(!a.is_subset(&e));
        assert_eq!(a.union(&e).count(), 2);
    }
}
