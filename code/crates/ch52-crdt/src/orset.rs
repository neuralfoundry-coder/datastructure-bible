//! 관찰-삭제 집합(Observed-Remove Set), 추가 우선.
use crate::{CvRdt, ReplicaId};
use std::collections::{BTreeMap, BTreeSet};

/// 원소를 추가할 때마다 붙는 유일한 꼬리표(복제본, 일련번호).
pub type Tag = (ReplicaId, u64);

/// 상태 기반 OR-Set. 삭제는 *관찰한* 꼬리표만 지우므로,
/// 동시에 일어난 추가는 살아남는다(추가 우선).
/// 묘비(tombstone)를 영구 보관하는 단순한 판이다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrSet<T: Ord + Clone> {
    me: ReplicaId,
    seq: u64,
    adds: BTreeMap<T, BTreeSet<Tag>>,
    tombs: BTreeSet<Tag>,
}

impl<T: Ord + Clone> OrSet<T> {
    /// 복제본 `me`의 빈 집합.
    pub fn new(me: ReplicaId) -> Self {
        Self {
            me,
            seq: 0,
            adds: BTreeMap::new(),
            tombs: BTreeSet::new(),
        }
    }
    /// 새 꼬리표로 추가한다. O(log n).
    pub fn insert(&mut self, x: T) {
        self.seq += 1;
        let tag = (self.me, self.seq);
        self.adds.entry(x).or_default().insert(tag);
    }
    /// 지금 보이는 `x`의 꼬리표를 모두 묘비로 옮긴다.
    pub fn remove(&mut self, x: &T) {
        if let Some(tags) = self.adds.remove(x) {
            self.tombs.extend(tags);
        }
    }
    /// 살아 있는 꼬리표가 하나라도 있으면 원소다.
    pub fn contains(&self, x: &T) -> bool {
        self.adds.get(x).is_some_and(|t| !t.is_empty())
    }
    /// 원소들을 정렬 순서로 돌려준다.
    pub fn elements(&self) -> Vec<T> {
        self.adds.keys().cloned().collect()
    }
    /// 묘비 수(메타데이터 비용 관찰용).
    pub fn tombstones(&self) -> usize {
        self.tombs.len()
    }
}

impl<T: Ord + Clone> CvRdt for OrSet<T> {
    /// (추가 ∪ 추가′) − (묘비 ∪ 묘비′).
    fn merge(&mut self, other: &Self) {
        self.tombs.extend(other.tombs.iter().copied());
        for (x, tags) in &other.adds {
            self.adds.entry(x.clone()).or_default().extend(tags);
        }
        let tombs = &self.tombs;
        self.adds.retain(|_, tags| {
            tags.retain(|t| !tombs.contains(t));
            !tags.is_empty()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::BTreeSet as Naive;

    #[test]
    fn add_wins_over_concurrent_remove() {
        let mut a = OrSet::new(1);
        a.insert("우유");
        let mut b = a.clone();
        b.me = 2;
        a.remove(&"우유"); // A는 지운다
        b.insert("우유"); // B는 동시에 다시 넣는다
        a.merge(&b);
        b.merge(&a);
        assert!(a.contains(&"우유") && b.contains(&"우유"));
        assert_eq!(a.elements(), b.elements());
    }

    #[test]
    fn single_replica_matches_btreeset() {
        let mut rng = XorShift(99);
        let mut s = OrSet::new(0);
        let mut n = Naive::new();
        for _ in 0..3000 {
            let x = rng.below(50);
            if rng.below(2) == 0 {
                s.insert(x);
                n.insert(x);
            } else {
                s.remove(&x);
                n.remove(&x);
            }
            assert_eq!(s.contains(&x), n.contains(&x));
        }
        assert_eq!(s.elements(), n.into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn random_gossip_converges() {
        let mut rng = XorShift(2024);
        for _ in 0..50 {
            let mut reps: Vec<OrSet<u64>> =
                (0..3).map(OrSet::new).collect();
            for _ in 0..300 {
                let i = rng.below(3) as usize;
                match rng.below(4) {
                    0 | 1 => reps[i].insert(rng.below(10)),
                    2 => {
                        let x = rng.below(10);
                        reps[i].remove(&x);
                    }
                    _ => {
                        let j = rng.below(3) as usize;
                        let o = reps[j].clone();
                        reps[i].merge(&o);
                    }
                }
            }
            for _ in 0..2 {
                for i in 0..3 {
                    for j in 0..3 {
                        let o = reps[j].clone();
                        reps[i].merge(&o);
                    }
                }
            }
            assert_eq!(reps[0].elements(), reps[1].elements());
            assert_eq!(reps[1].elements(), reps[2].elements());
        }
    }
}
