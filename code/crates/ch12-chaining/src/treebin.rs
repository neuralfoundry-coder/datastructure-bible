//! 긴 체인을 정렬 트리로 바꾸는 체이닝 맵(자바 8 HashMap 방식).
//! 최악의 해시에서도 연산이 O(log n)으로 묶인다.
use std::collections::hash_map::RandomState;
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hash};
use std::mem;

/// 리스트를 트리로 바꾸는 체인 길이.
pub const TREEIFY: usize = 8;
/// 트리를 리스트로 되돌리는 길이(진동 방지용 이력 현상).
pub const UNTREEIFY: usize = 6;
/// 트리화 전에 먼저 확장을 시도하는 최소 버킷 수.
pub const MIN_TREEIFY_CAP: usize = 64;

enum Bucket<K, V> {
    List(Vec<(u64, K, V)>),
    Tree(BTreeMap<K, (u64, V)>),
}

/// 버킷이 리스트 또는 트리인 해시 맵. 키는 `Hash + Ord`.
pub struct TreeBinMap<K, V, S = RandomState> {
    buckets: Vec<Bucket<K, V>>,
    len: usize,
    hasher: S,
}

impl<K: Hash + Ord, V> TreeBinMap<K, V, RandomState> {
    /// 빈 맵.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Hash + Ord, V> Default for TreeBinMap<K, V, RandomState> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Ord, V, S: BuildHasher> TreeBinMap<K, V, S> {
    /// 해시 함수를 지정해 만든다.
    pub fn with_hasher(hasher: S) -> Self {
        let mut buckets = Vec::new();
        buckets.resize_with(16, || Bucket::List(Vec::new()));
        TreeBinMap {
            buckets,
            len: 0,
            hasher,
        }
    }

    /// 원소 수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 트리가 된 버킷 수(진단용).
    pub fn tree_bins(&self) -> usize {
        self.buckets
            .iter()
            .filter(|b| matches!(b, Bucket::Tree(_)))
            .count()
    }

    fn index(&self, hash: u64) -> usize {
        ((hash ^ (hash >> 32)) as usize) & (self.buckets.len() - 1)
    }

    /// 조회. 리스트 버킷 O(체인), 트리 버킷 O(log 체인).
    pub fn get(&self, key: &K) -> Option<&V> {
        let h = self.hasher.hash_one(key);
        match &self.buckets[self.index(h)] {
            Bucket::List(v) => v
                .iter()
                .find(|(hh, k, _)| *hh == h && k == key)
                .map(|(_, _, v)| v),
            Bucket::Tree(t) => t.get(key).map(|(_, v)| v),
        }
    }

    /// 넣는다. 같은 키면 값을 바꾸고 옛 값을 돌려준다.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let h = self.hasher.hash_one(&key);
        let i = self.index(h);
        let grow = match &mut self.buckets[i] {
            Bucket::Tree(t) => {
                let old = t.insert(key, (h, value)).map(|(_, v)| v);
                if old.is_none() {
                    self.len += 1;
                }
                return old;
            }
            Bucket::List(v) => {
                if let Some(e) =
                    v.iter_mut().find(|(hh, k, _)| *hh == h && *k == key)
                {
                    return Some(mem::replace(&mut e.2, value));
                }
                v.push((h, key, value));
                self.len += 1;
                v.len() >= TREEIFY
            }
        };
        if self.len * 4 > self.buckets.len() * 3 {
            self.resize(self.buckets.len() * 2);
        } else if grow {
            if self.buckets.len() < MIN_TREEIFY_CAP {
                // 표가 작으면 체인이 긴 이유가 표 크기일 수 있다.
                self.resize(self.buckets.len() * 2);
            } else {
                self.treeify(i);
            }
        }
        None
    }

    fn treeify(&mut self, i: usize) {
        let b = mem::replace(&mut self.buckets[i], Bucket::List(vec![]));
        if let Bucket::List(v) = b {
            let t = v.into_iter().map(|(h, k, v)| (k, (h, v))).collect();
            self.buckets[i] = Bucket::Tree(t);
        }
    }

    /// 삭제. 트리가 작아지면 리스트로 되돌린다.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let h = self.hasher.hash_one(key);
        let i = self.index(h);
        let (out, shrink) = match &mut self.buckets[i] {
            Bucket::List(v) => {
                let p =
                    v.iter().position(|(hh, k, _)| *hh == h && k == key);
                (p.map(|p| v.swap_remove(p).2), false)
            }
            Bucket::Tree(t) => {
                let r = t.remove(key).map(|(_, v)| v);
                (r, t.len() <= UNTREEIFY)
            }
        };
        if out.is_some() {
            self.len -= 1;
        }
        if shrink {
            let b =
                mem::replace(&mut self.buckets[i], Bucket::List(vec![]));
            if let Bucket::Tree(t) = b {
                let v =
                    t.into_iter().map(|(k, (h, v))| (h, k, v)).collect();
                self.buckets[i] = Bucket::List(v);
            }
        }
        out
    }

    /// 버킷 수를 바꾸고 모든 원소를 다시 분배한다. O(n log n) 최악.
    fn resize(&mut self, new_cap: usize) {
        let mut fresh = Vec::new();
        fresh.resize_with(new_cap, || Bucket::List(Vec::new()));
        let old = mem::replace(&mut self.buckets, fresh);
        let mut all = Vec::with_capacity(self.len);
        for b in old {
            match b {
                Bucket::List(v) => all.extend(v),
                Bucket::Tree(t) => {
                    all.extend(t.into_iter().map(|(k, (h, v))| (h, k, v)))
                }
            }
        }
        let mut long = Vec::new();
        for (h, k, v) in all {
            let i = self.index(h);
            if let Bucket::List(l) = &mut self.buckets[i] {
                l.push((h, k, v));
                if l.len() == TREEIFY {
                    long.push(i);
                }
            } else if let Bucket::Tree(t) = &mut self.buckets[i] {
                t.insert(k, (h, v));
            }
            if long.last() == Some(&i) && new_cap >= MIN_TREEIFY_CAP {
                self.treeify(long.pop().unwrap());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ConstBuild, XorShift};
    use std::collections::HashMap;

    #[test]
    fn random_ops_match_std() {
        let mut r = XorShift(7);
        let mut a = TreeBinMap::new();
        let mut b = HashMap::new();
        for _ in 0..50_000 {
            let k = r.next_u64() % 3_000;
            let v = r.next_u64();
            match v % 4 {
                0 | 1 => assert_eq!(a.insert(k, v), b.insert(k, v)),
                2 => assert_eq!(a.remove(&k), b.remove(&k)),
                _ => assert_eq!(a.get(&k), b.get(&k)),
            }
            assert_eq!(a.len(), b.len());
        }
    }

    #[test]
    fn constant_hash_becomes_tree_and_matches_std() {
        let mut r = XorShift(1);
        let mut a = TreeBinMap::with_hasher(ConstBuild);
        let mut b = HashMap::new();
        for _ in 0..20_000 {
            let k = r.next_u64() % 5_000;
            let v = r.next_u64();
            match v % 3 {
                0 => assert_eq!(a.insert(k, v), b.insert(k, v)),
                1 => assert_eq!(a.remove(&k), b.remove(&k)),
                _ => assert_eq!(a.get(&k), b.get(&k)),
            }
        }
        assert_eq!(a.len(), b.len());
        assert_eq!(a.tree_bins(), 1); // 모든 키가 버킷 0의 트리에
    }

    #[test]
    fn tree_shrinks_back_to_list() {
        let mut a = TreeBinMap::with_hasher(ConstBuild);
        for i in 0..100u32 {
            a.insert(i, i);
        }
        assert_eq!(a.tree_bins(), 1);
        for i in 0..95u32 {
            assert_eq!(a.remove(&i), Some(i));
        }
        assert_eq!(a.tree_bins(), 0);
        assert_eq!(a.get(&97), Some(&97));
    }
}
