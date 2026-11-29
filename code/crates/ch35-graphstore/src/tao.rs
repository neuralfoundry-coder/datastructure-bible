//! 페이스북 TAO의 데이터 모델을 흉내 낸 객체·연관 저장소.
//! 연관 목록은 (id1, atype)마다 시간 내림차순으로 유지되고,
//! 읽기 캐시는 쓰기 때 해당 키만 무효화한다.

use std::collections::{BTreeSet, HashMap};

pub type Id = u64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assoc {
    pub id1: Id,
    pub atype: &'static str,
    pub id2: Id,
    pub time: u64,
}

#[derive(Default)]
pub struct AssocStore {
    /// (id1, atype) → {(역순 시간, id2)}. 앞쪽이 최신이다.
    lists:
        HashMap<(Id, &'static str), BTreeSet<(std::cmp::Reverse<u64>, Id)>>,
    /// (id1, atype, id2) → time. 중복 방지와 삭제용.
    edge: HashMap<(Id, &'static str, Id), u64>,
    /// 역방향 연관 타입(예: "likes" ↔ "liked_by").
    inverse: HashMap<&'static str, &'static str>,
}

impl AssocStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_inverse(&mut self, a: &'static str, b: &'static str) {
        self.inverse.insert(a, b);
        self.inverse.insert(b, a);
    }

    fn add_one(&mut self, id1: Id, t: &'static str, id2: Id, time: u64) {
        if let Some(old) = self.edge.insert((id1, t, id2), time) {
            let l = self.lists.get_mut(&(id1, t)).unwrap();
            l.remove(&(std::cmp::Reverse(old), id2));
        }
        self.lists
            .entry((id1, t))
            .or_default()
            .insert((std::cmp::Reverse(time), id2));
    }

    fn del_one(&mut self, id1: Id, t: &'static str, id2: Id) -> bool {
        match self.edge.remove(&(id1, t, id2)) {
            Some(old) => {
                let l = self.lists.get_mut(&(id1, t)).unwrap();
                l.remove(&(std::cmp::Reverse(old), id2));
                true
            }
            None => false,
        }
    }

    /// assoc_add. 역방향 타입이 있으면 반대 간선도 쓴다. O(log k).
    pub fn assoc_add(
        &mut self,
        id1: Id,
        t: &'static str,
        id2: Id,
        time: u64,
    ) {
        self.add_one(id1, t, id2, time);
        if let Some(&inv) = self.inverse.get(t) {
            self.add_one(id2, inv, id1, time);
        }
    }

    pub fn assoc_del(&mut self, id1: Id, t: &'static str, id2: Id) -> bool {
        let r = self.del_one(id1, t, id2);
        if let Some(&inv) = self.inverse.get(t) {
            self.del_one(id2, inv, id1);
        }
        r
    }

    /// assoc_count: 목록 길이. O(1).
    pub fn assoc_count(&self, id1: Id, t: &'static str) -> usize {
        self.lists.get(&(id1, t)).map_or(0, |l| l.len())
    }

    /// assoc_range: 최신순 `pos`번째부터 `limit`개. O(log k + pos + limit).
    pub fn assoc_range(
        &self,
        id1: Id,
        t: &'static str,
        pos: usize,
        limit: usize,
    ) -> Vec<Assoc> {
        let Some(l) = self.lists.get(&(id1, t)) else {
            return Vec::new();
        };
        l.iter()
            .skip(pos)
            .take(limit)
            .map(|&(std::cmp::Reverse(time), id2)| Assoc {
                id1,
                atype: t,
                id2,
                time,
            })
            .collect()
    }

    /// assoc_time_range: 시각이 [lo, hi]인 연관, 최신순 최대 `limit`개.
    pub fn assoc_time_range(
        &self,
        id1: Id,
        t: &'static str,
        lo: u64,
        hi: u64,
        limit: usize,
    ) -> Vec<Assoc> {
        let Some(l) = self.lists.get(&(id1, t)) else {
            return Vec::new();
        };
        let from = (std::cmp::Reverse(hi), 0);
        let to = (std::cmp::Reverse(lo), Id::MAX);
        l.range(from..=to)
            .take(limit)
            .map(|&(std::cmp::Reverse(time), id2)| Assoc {
                id1,
                atype: t,
                id2,
                time,
            })
            .collect()
    }
}

/// 읽기 통과(read-through) 캐시. 쓰기는 저장소에 먼저 반영한 뒤
/// 해당 키의 캐시 항목을 지운다(무효화). 쓰기 직후 같은 캐시에서
/// 읽으면 자기 쓰기를 본다(read-your-writes).
pub struct CachedTao {
    pub store: AssocStore,
    count_cache: HashMap<(Id, &'static str), usize>,
    pub hits: u64,
    pub misses: u64,
}

impl CachedTao {
    pub fn new(store: AssocStore) -> Self {
        CachedTao {
            store,
            count_cache: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    pub fn count(&mut self, id1: Id, t: &'static str) -> usize {
        if let Some(&c) = self.count_cache.get(&(id1, t)) {
            self.hits += 1;
            return c;
        }
        self.misses += 1;
        let c = self.store.assoc_count(id1, t);
        self.count_cache.insert((id1, t), c);
        c
    }

    fn invalidate(&mut self, id1: Id, t: &'static str, id2: Id) {
        self.count_cache.remove(&(id1, t));
        if let Some(&inv) = self.store.inverse.get(t) {
            self.count_cache.remove(&(id2, inv));
        }
    }

    pub fn add(&mut self, id1: Id, t: &'static str, id2: Id, time: u64) {
        self.store.assoc_add(id1, t, id2, time);
        self.invalidate(id1, t, id2);
    }

    pub fn del(&mut self, id1: Id, t: &'static str, id2: Id) -> bool {
        let r = self.store.assoc_del(id1, t, id2);
        self.invalidate(id1, t, id2);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn likes_and_inverse() {
        let mut s = AssocStore::new();
        s.set_inverse("likes", "liked_by");
        s.assoc_add(1, "likes", 100, 10);
        s.assoc_add(2, "likes", 100, 20);
        s.assoc_add(3, "likes", 100, 15);
        let r = s.assoc_range(100, "liked_by", 0, 2);
        let ids: Vec<Id> = r.iter().map(|a| a.id2).collect();
        assert_eq!(ids, [2, 3]); // 최신순
        assert_eq!(s.assoc_count(100, "liked_by"), 3);
        let r = s.assoc_time_range(100, "liked_by", 10, 15, 10);
        assert_eq!(r.len(), 2);
        assert!(s.assoc_del(2, "likes", 100));
        assert_eq!(s.assoc_count(100, "liked_by"), 2);
        s.assoc_add(1, "likes", 100, 30); // 시간 갱신
        assert_eq!(s.assoc_range(100, "liked_by", 0, 1)[0].id2, 1);
        assert_eq!(s.assoc_count(100, "liked_by"), 2);
    }

    #[test]
    fn cache_matches_store_randomly() {
        let mut r = Rng(5);
        let mut st = AssocStore::new();
        st.set_inverse("f", "f_by");
        let mut c = CachedTao::new(st);
        // 나이브 모델: (id1, id2) → time
        let mut naive: HashMap<(Id, Id), u64> = HashMap::new();
        for step in 0..5000u64 {
            let (a, b) = (r.below(10) as Id, r.below(10) as Id);
            match r.below(3) {
                0 => {
                    c.add(a, "f", b, step);
                    naive.insert((a, b), step);
                }
                1 => {
                    let had = naive.remove(&(a, b)).is_some();
                    assert_eq!(c.del(a, "f", b), had);
                }
                _ => {
                    let want = naive.keys().filter(|k| k.0 == a).count();
                    assert_eq!(c.count(a, "f"), want);
                    let want = naive.keys().filter(|k| k.1 == a).count();
                    assert_eq!(c.count(a, "f_by"), want);
                    let mut w: Vec<(u64, Id)> = naive
                        .iter()
                        .filter(|(k, _)| k.0 == a)
                        .map(|(k, &t)| (t, k.1))
                        .collect();
                    w.sort_unstable_by(|x, y| y.cmp(x));
                    let got: Vec<(u64, Id)> = c
                        .store
                        .assoc_range(a, "f", 0, 3)
                        .iter()
                        .map(|x| (x.time, x.id2))
                        .collect();
                    w.truncate(3);
                    assert_eq!(got, w);
                }
            }
        }
        assert!(c.hits > 0 && c.misses > 0);
    }
}
