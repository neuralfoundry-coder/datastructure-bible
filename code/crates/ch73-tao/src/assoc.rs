//! TAO식 연관 목록 캐시.
//!
//! TAO는 소셜 그래프를 객체(노드)와 연관(간선)으로 나눈다.
//! 간선은 (id1, atype, id2)로 식별되고 생성 시각을 가진다.
//! 가장 흔한 질의는 "id1의 atype 간선 중 최신 k개"이므로,
//! 목록을 (시각 내림차순, id2)로 정렬해 둔다.
use std::collections::{BTreeSet, HashMap};

/// 간선 목록의 키: (출발 객체, 연관 종류).
pub type ListKey = (u64, u32);

/// 한 (id1, atype) 목록. `order`는 (시각 역순, id2) 정렬,
/// `time`은 id2 → 시각 색인이다.
#[derive(Default, Debug, Clone)]
struct AssocList {
    order: BTreeSet<(std::cmp::Reverse<u64>, u64)>,
    time: HashMap<u64, u64>,
}

/// 연관 저장소. 모든 연산은 목록 크기 `n`에 대해 동작한다.
#[derive(Default, Debug)]
pub struct AssocStore {
    lists: HashMap<ListKey, AssocList>,
}

impl AssocStore {
    /// 빈 저장소.
    pub fn new() -> Self {
        Self::default()
    }

    /// `assoc_add`: 간선을 넣는다. 이미 있으면 시각을 갱신한다.
    /// 새 간선이면 `true`. 복잡도 O(log n).
    pub fn add(&mut self, id1: u64, at: u32, id2: u64, t: u64) -> bool {
        let l = self.lists.entry((id1, at)).or_default();
        let fresh = match l.time.insert(id2, t) {
            Some(old) => {
                l.order.remove(&(std::cmp::Reverse(old), id2));
                false
            }
            None => true,
        };
        l.order.insert((std::cmp::Reverse(t), id2));
        fresh
    }

    /// `assoc_delete`: 간선을 지운다. 있었으면 `true`. O(log n).
    pub fn delete(&mut self, id1: u64, at: u32, id2: u64) -> bool {
        let Some(l) = self.lists.get_mut(&(id1, at)) else {
            return false;
        };
        match l.time.remove(&id2) {
            Some(t) => {
                l.order.remove(&(std::cmp::Reverse(t), id2));
                true
            }
            None => false,
        }
    }

    /// `assoc_count`: 목록 길이. O(1).
    pub fn count(&self, id1: u64, at: u32) -> usize {
        self.lists.get(&(id1, at)).map_or(0, |l| l.time.len())
    }

    /// `assoc_get`: 특정 id2 간선의 시각. O(1) 기대.
    pub fn get(&self, id1: u64, at: u32, id2: u64) -> Option<u64> {
        self.lists.get(&(id1, at))?.time.get(&id2).copied()
    }

    /// `assoc_range`: 최신순으로 `pos`번째부터 `limit`개.
    /// 복잡도 O(pos + limit). 실제 TAO도 앞쪽만 캐시한다.
    pub fn range(
        &self,
        id1: u64,
        at: u32,
        pos: usize,
        limit: usize,
    ) -> Vec<(u64, u64)> {
        self.lists.get(&(id1, at)).map_or(Vec::new(), |l| {
            l.order
                .iter()
                .skip(pos)
                .take(limit)
                .map(|(t, id2)| (*id2, t.0))
                .collect()
        })
    }

    /// `assoc_time_range`: 시각이 [lo, hi]인 간선, 최신순.
    /// O(log n + 결과 수).
    pub fn time_range(
        &self,
        id1: u64,
        at: u32,
        lo: u64,
        hi: u64,
    ) -> Vec<(u64, u64)> {
        use std::cmp::Reverse;
        let Some(l) = self.lists.get(&(id1, at)) else {
            return Vec::new();
        };
        if lo > hi {
            return Vec::new();
        }
        l.order
            .range((Reverse(hi), 0)..=(Reverse(lo), u64::MAX))
            .map(|(t, id2)| (*id2, t.0))
            .collect()
    }
}

/// 역방향 간선을 함께 유지하는 그래프. TAO는 "좋아요"와
/// "좋아요 받음"처럼 짝을 이룬 연관(inverse)을 둔다.
#[derive(Default, Debug)]
pub struct Graph {
    /// 내부 저장소.
    pub store: AssocStore,
}

impl Graph {
    /// 정방향 `at`과 역방향 `inv`를 같은 시각으로 함께 넣는다.
    pub fn add_pair(&mut self, a: u64, at: u32, inv: u32, b: u64, t: u64) {
        self.store.add(a, at, b, t);
        self.store.add(b, inv, a, t);
    }

    /// 짝을 함께 지운다.
    pub fn delete_pair(&mut self, a: u64, at: u32, inv: u32, b: u64) {
        self.store.delete(a, at, b);
        self.store.delete(b, inv, a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_and_basic() {
        let mut s = AssocStore::new();
        assert_eq!(s.count(1, 0), 0);
        assert!(s.range(1, 0, 0, 10).is_empty());
        assert!(s.add(1, 0, 7, 100));
        assert!(!s.add(1, 0, 7, 300));
        assert!(s.add(1, 0, 8, 200));
        assert_eq!(s.range(1, 0, 0, 10), vec![(7, 300), (8, 200)]);
        assert_eq!(s.time_range(1, 0, 150, 250), vec![(8, 200)]);
        assert!(s.time_range(1, 0, 9, 1).is_empty());
        assert!(s.delete(1, 0, 7));
        assert!(!s.delete(1, 0, 7));
        assert_eq!(s.count(1, 0), 1);
    }

    #[test]
    fn inverse_pairs() {
        let mut g = Graph::default();
        g.add_pair(1, 10, 11, 2, 5);
        assert_eq!(g.store.get(2, 11, 1), Some(5));
        g.delete_pair(1, 10, 11, 2);
        assert_eq!(g.store.count(2, 11), 0);
    }

    /// 나이브 구현(Vec을 매번 정렬)과 무작위 비교.
    #[test]
    fn random_vs_naive() {
        let mut r = Rng::new(73);
        let mut s = AssocStore::new();
        let mut naive: HashMap<ListKey, Vec<(u64, u64)>> = HashMap::new();
        for _ in 0..20_000 {
            let k = (r.below(5), r.below(2) as u32);
            let id2 = r.below(50);
            let v = naive.entry(k).or_default();
            match r.below(4) {
                0 | 1 => {
                    let t = r.below(1000);
                    let had = v.iter().any(|e| e.0 == id2);
                    v.retain(|e| e.0 != id2);
                    v.push((id2, t));
                    assert_eq!(s.add(k.0, k.1, id2, t), !had);
                }
                2 => {
                    let had = v.iter().any(|e| e.0 == id2);
                    v.retain(|e| e.0 != id2);
                    assert_eq!(s.delete(k.0, k.1, id2), had);
                }
                _ => {
                    let mut w = v.clone();
                    w.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                    let pos = r.below(10) as usize;
                    let lim = r.below(10) as usize;
                    let want: Vec<_> =
                        w.iter().skip(pos).take(lim).copied().collect();
                    assert_eq!(s.range(k.0, k.1, pos, lim), want);
                    let lo = r.below(1000);
                    let hi = lo + r.below(300);
                    let want: Vec<_> = w
                        .iter()
                        .filter(|e| lo <= e.1 && e.1 <= hi)
                        .copied()
                        .collect();
                    assert_eq!(s.time_range(k.0, k.1, lo, hi), want);
                }
            }
            assert_eq!(s.count(k.0, k.1), v.len());
        }
    }
}
