//! 묘비 없는 선형 탐사 맵. 집합·다중 집합의 바탕.

use std::borrow::Borrow;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

/// 선형 탐사 해시 맵. 적재율 ≤ 3/4. 기대 O(1).
pub struct LinearMap<K, V, S = RandomState> {
    slots: Vec<Option<(K, V)>>,
    len: usize,
    hasher: S,
}

impl<K: Hash + Eq, V> LinearMap<K, V, RandomState> {
    /// 빈 맵.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Hash + Eq, V> Default for LinearMap<K, V, RandomState> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> LinearMap<K, V, S> {
    /// 해셔 지정.
    pub fn with_hasher(hasher: S) -> Self {
        LinearMap {
            slots: (0..8).map(|_| None).collect(),
            len: 0,
            hasher,
        }
    }

    /// 키 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn mask(&self) -> usize {
        self.slots.len() - 1
    }

    fn home<Q: Hash + ?Sized>(&self, k: &Q) -> usize {
        self.hasher.hash_one(k) as usize & self.mask()
    }

    /// Ok(찾은 칸) 또는 Err(첫 빈 칸).
    fn find<Q>(&self, key: &Q) -> Result<usize, usize>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let mut p = self.home(key);
        loop {
            match &self.slots[p] {
                None => return Err(p),
                Some((k, _)) if k.borrow() == key => return Ok(p),
                Some(_) => p = (p + 1) & self.mask(),
            }
        }
    }

    /// 값 찾기.
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let p = self.find(key).ok()?;
        self.slots[p].as_ref().map(|(_, v)| v)
    }

    /// 값의 가변 참조.
    pub fn get_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let p = self.find(key).ok()?;
        self.slots[p].as_mut().map(|(_, v)| v)
    }

    /// 넣기.
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        match self.find(&key) {
            Ok(p) => {
                let (_, v) = self.slots[p].as_mut().unwrap();
                Some(std::mem::replace(v, val))
            }
            Err(_) => {
                if (self.len + 1) * 4 > self.slots.len() * 3 {
                    self.grow();
                }
                let p = self.find(&key).unwrap_err();
                self.slots[p] = Some((key, val));
                self.len += 1;
                None
            }
        }
    }

    /// 지우기: 크누스 알고리즘 R. 빈 칸을 만든 뒤, 뒤따르는
    /// 키 가운데 그 빈 칸을 건너뛰어야 집에 닿는 키를 당긴다.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let mut hole = self.find(key).ok()?;
        let out = self.slots[hole].take();
        self.len -= 1;
        let m = self.mask();
        let mut j = hole;
        loop {
            j = (j + 1) & m;
            let h = match &self.slots[j] {
                None => break,
                Some((k, _)) => self.home(k),
            };
            // h가 순환 구간 (hole, j] 밖이면 hole로 옮겨야 한다.
            let dist_j = j.wrapping_sub(h) & m;
            let dist_hole = j.wrapping_sub(hole) & m;
            if dist_j >= dist_hole {
                self.slots[hole] = self.slots[j].take();
                hole = j;
            }
        }
        out.map(|(_, v)| v)
    }

    fn grow(&mut self) {
        let n = self.slots.len() * 2;
        let old = std::mem::replace(
            &mut self.slots,
            (0..n).map(|_| None).collect(),
        );
        for (k, v) in old.into_iter().flatten() {
            let p = self.find(&k).unwrap_err();
            self.slots[p] = Some((k, v));
        }
    }

    /// (키, 값) 반복자. 순서는 정해져 있지 않다.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().flatten().map(|(k, v)| (k, v))
    }

    /// 조건을 만족하지 않는 항목을 지운다. O(용량).
    pub fn retain(&mut self, mut f: impl FnMut(&K, &mut V) -> bool) {
        let n = self.slots.len();
        let old = std::mem::replace(
            &mut self.slots,
            (0..n).map(|_| None).collect(),
        );
        self.len = 0;
        for (k, mut v) in old.into_iter().flatten() {
            if f(&k, &mut v) {
                let p = self.find(&k).unwrap_err();
                self.slots[p] = Some((k, v));
                self.len += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashMap;

    #[test]
    fn matches_std_random() {
        let mut r = Rng(3);
        let mut t = LinearMap::new();
        let mut m = HashMap::new();
        for step in 0..40_000u64 {
            let k = r.below(600);
            match r.below(3) {
                0 => assert_eq!(t.insert(k, step), m.insert(k, step)),
                1 => assert_eq!(t.remove(&k), m.remove(&k)),
                _ => assert_eq!(t.get(&k), m.get(&k)),
            }
        }
        assert_eq!(t.len(), m.len());
        t.retain(|k, _| k % 2 == 0);
        m.retain(|k, _| k % 2 == 0);
        assert_eq!(t.len(), m.len());
        for (k, v) in &m {
            assert_eq!(t.get(k), Some(v));
        }
    }
}
