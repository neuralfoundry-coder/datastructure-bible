//! 일의 양을 세는 체이닝 해시 표.
//!
//! 방어 1: 해시 함수 S 를 바꿔 낄 수 있다(비밀 키 SipHash).
//! 방어 2: 체인이 `treeify_at` 보다 길어지면 그 버킷을 BTreeMap 으로
//!         바꾼다(자바 8 HashMap 과 같은 생각). 그러면 해시가 모두
//!         충돌해도 버킷 연산이 O(log n)으로 묶인다.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hash};

enum Bucket<K, V> {
    List(Vec<(K, V)>),
    Tree(BTreeMap<K, V>),
}

pub struct ChainMap<K, V, S> {
    buckets: Vec<Bucket<K, V>>,
    len: usize,
    build: S,
    treeify_at: Option<usize>,
    work: Cell<u64>,
}

fn log2_ceil(n: usize) -> u64 {
    (usize::BITS - n.leading_zeros()) as u64
}

impl<K: Hash + Eq + Ord, V, S: BuildHasher> ChainMap<K, V, S> {
    /// `treeify_at = None` 이면 체인을 끝까지 리스트로 둔다.
    pub fn new(build: S, treeify_at: Option<usize>) -> Self {
        ChainMap {
            buckets: (0..8).map(|_| Bucket::List(Vec::new())).collect(),
            len: 0,
            build,
            treeify_at,
            work: Cell::new(0),
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// 지금까지 한 키 비교(트리는 높이 추정) 횟수.
    pub fn work(&self) -> u64 {
        self.work.get()
    }
    /// 가장 긴 체인(트리 버킷은 원소 수). 공격 탐지 지표.
    pub fn max_chain(&self) -> usize {
        self.buckets
            .iter()
            .map(|b| match b {
                Bucket::List(v) => v.len(),
                Bucket::Tree(t) => t.len(),
            })
            .max()
            .unwrap_or(0)
    }
    fn idx(&self, k: &K) -> usize {
        (self.build.hash_one(k) as usize) & (self.buckets.len() - 1)
    }
    fn add_work(&self, w: u64) {
        self.work.set(self.work.get() + w);
    }

    /// 기대 O(1). 최악: 리스트 O(n), 트리 버킷 O(log n).
    pub fn get(&self, k: &K) -> Option<&V> {
        match &self.buckets[self.idx(k)] {
            Bucket::List(v) => {
                for (i, (kk, vv)) in v.iter().enumerate() {
                    if kk == k {
                        self.add_work(i as u64 + 1);
                        return Some(vv);
                    }
                }
                self.add_work(v.len() as u64);
                None
            }
            Bucket::Tree(t) => {
                self.add_work(log2_ceil(t.len()));
                t.get(k)
            }
        }
    }

    pub fn insert(&mut self, k: K, v: V) -> Option<V> {
        if self.len >= self.buckets.len() {
            self.grow();
        }
        let i = self.idx(&k);
        let limit = self.treeify_at;
        let w;
        let out = match &mut self.buckets[i] {
            Bucket::Tree(t) => {
                w = log2_ceil(t.len());
                t.insert(k, v)
            }
            Bucket::List(list) => {
                let pos = list.iter().position(|(kk, _)| *kk == k);
                w = pos.map_or(list.len(), |p| p + 1) as u64;
                if let Some(p) = pos {
                    Some(std::mem::replace(&mut list[p].1, v))
                } else {
                    list.push((k, v));
                    if limit.is_some_and(|l| list.len() > l) {
                        let t = std::mem::take(list).into_iter().collect();
                        self.buckets[i] = Bucket::Tree(t);
                    }
                    None
                }
            }
        };
        self.add_work(w);
        if out.is_none() {
            self.len += 1;
        }
        out
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        let i = self.idx(k);
        let out = match &mut self.buckets[i] {
            Bucket::Tree(t) => t.remove(k),
            Bucket::List(list) => {
                let p = list.iter().position(|(kk, _)| kk == k);
                p.map(|p| list.swap_remove(p).1)
            }
        };
        if out.is_some() {
            self.len -= 1;
        }
        out
    }

    fn grow(&mut self) {
        let n = self.buckets.len() * 2;
        let old = std::mem::replace(
            &mut self.buckets,
            (0..n).map(|_| Bucket::List(Vec::new())).collect(),
        );
        self.len = 0;
        let saved = self.work.get(); // 재해시는 따로 세지 않는다
        for b in old {
            match b {
                Bucket::List(v) => v.into_iter().for_each(|(k, v)| {
                    self.insert(k, v);
                }),
                Bucket::Tree(t) => t.into_iter().for_each(|(k, v)| {
                    self.insert(k, v);
                }),
            }
        }
        self.work.set(saved);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collide::{colliding_keys, Poly31Build};
    use crate::siphash::SipBuild;
    use std::collections::HashMap;

    fn against_std<S: BuildHasher>(mut m: ChainMap<String, u32, S>) {
        let mut model = HashMap::new();
        let keys = colliding_keys(7); // 128개, 약한 해시면 전부 충돌
        let mut x = 99u64;
        for step in 0..20_000u32 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let k = keys[(x % 128) as usize].clone();
            match x % 3 {
                0 => assert_eq!(
                    m.insert(k.clone(), step),
                    model.insert(k, step)
                ),
                1 => assert_eq!(m.remove(&k), model.remove(&k)),
                _ => assert_eq!(m.get(&k), model.get(&k)),
            }
            assert_eq!(m.len(), model.len());
        }
    }

    #[test]
    fn all_variants_match_hashmap() {
        against_std(ChainMap::new(Poly31Build, None));
        against_std(ChainMap::new(Poly31Build, Some(8)));
        against_std(ChainMap::new(SipBuild::new(1, 2), None));
        against_std(ChainMap::new(SipBuild::random(), Some(8)));
    }

    #[test]
    fn weak_hash_makes_one_long_chain() {
        let mut m = ChainMap::new(Poly31Build, None);
        for k in colliding_keys(8) {
            m.insert(k, ());
        }
        assert_eq!(m.max_chain(), 256);
        let mut s = ChainMap::new(SipBuild::new(3, 4), None);
        for k in colliding_keys(8) {
            s.insert(k, ());
        }
        assert!(s.max_chain() < 16, "{}", s.max_chain());
        assert!(ChainMap::<u8, u8, _>::new(Poly31Build, None).is_empty());
    }
}
