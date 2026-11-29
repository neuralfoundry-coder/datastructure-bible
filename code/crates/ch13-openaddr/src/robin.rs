//! 로빈후드 해싱: 선형 탐사 + "가난한 키 우선".

use std::borrow::Borrow;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

struct Entry<K, V> {
    key: K,
    val: V,
    /// 집(home)에서 떨어진 거리(probe sequence length).
    dist: usize,
}

/// 로빈후드 해시 맵. 삭제는 묘비 대신 뒤로 당기기.
///
/// 불변식: 어떤 칸의 dist가 d이면, 그 앞 d개의 칸은 모두
/// 차 있다. 기대 탐사 길이는 O(1), 최대 거리는
/// 높은 확률로 O(log n).
pub struct RobinHoodMap<K, V, S = RandomState> {
    slots: Vec<Option<Entry<K, V>>>,
    len: usize,
    hasher: S,
}

impl<K: Hash + Eq, V> RobinHoodMap<K, V, RandomState> {
    /// 빈 맵.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Hash + Eq, V> Default for RobinHoodMap<K, V, RandomState> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> RobinHoodMap<K, V, S> {
    /// 해셔 지정.
    pub fn with_hasher(hasher: S) -> Self {
        RobinHoodMap {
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

    fn find<Q>(&self, key: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let mut p = self.home(key);
        let mut d = 0;
        loop {
            match &self.slots[p] {
                None => return None,
                // 나보다 부자인 키를 만나면 더 볼 필요가 없다.
                Some(e) if e.dist < d => return None,
                Some(e) if e.key.borrow() == key => return Some(p),
                Some(_) => {}
            }
            p = (p + 1) & self.mask();
            d += 1;
        }
    }

    /// 값 찾기. 기대 O(1).
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let p = self.find(key)?;
        self.slots[p].as_ref().map(|e| &e.val)
    }

    /// 넣기. 기대 O(1), 분할상환.
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        if let Some(p) = self.find(&key) {
            let e = self.slots[p].as_mut().unwrap();
            return Some(std::mem::replace(&mut e.val, val));
        }
        if (self.len + 1) * 8 > self.slots.len() * 7 {
            self.grow();
        }
        let p = self.home(&key);
        self.place(Entry { key, val, dist: 0 }, p);
        self.len += 1;
        None
    }

    /// 키가 없음이 확인된 뒤에만 부른다.
    fn place(&mut self, mut e: Entry<K, V>, mut p: usize) {
        loop {
            match &mut self.slots[p] {
                slot @ None => {
                    *slot = Some(e);
                    return;
                }
                Some(cur) => {
                    if cur.dist < e.dist {
                        // 부자(cur)의 자리를 빼앗고 cur를 떠민다.
                        std::mem::swap(cur, &mut e);
                    }
                }
            }
            p = (p + 1) & self.mask();
            e.dist += 1;
        }
    }

    /// 지우기: 뒤따르는 키들을 한 칸씩 당긴다. 기대 O(1).
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let mut p = self.find(key)?;
        let out = self.slots[p].take().unwrap();
        self.len -= 1;
        loop {
            let q = (p + 1) & self.mask();
            match self.slots[q].take() {
                Some(mut e) if e.dist > 0 => {
                    e.dist -= 1;
                    self.slots[p] = Some(e);
                    p = q;
                }
                other => {
                    self.slots[q] = other;
                    break;
                }
            }
        }
        Some(out.val)
    }

    fn grow(&mut self) {
        let n = self.slots.len() * 2;
        let old = std::mem::replace(
            &mut self.slots,
            (0..n).map(|_| None).collect(),
        );
        for e in old.into_iter().flatten() {
            let p = self.home(&e.key);
            self.place(Entry { dist: 0, ..e }, p);
        }
    }

    /// 가장 긴 탐사 거리.
    pub fn max_dist(&self) -> usize {
        self.slots
            .iter()
            .flatten()
            .map(|e| e.dist)
            .max()
            .unwrap_or(0)
    }

    /// 탐사 거리의 평균.
    pub fn mean_dist(&self) -> f64 {
        let s: usize = self.slots.iter().flatten().map(|e| e.dist).sum();
        s as f64 / self.len.max(1) as f64
    }

    /// 불변식 검사(테스트용).
    pub fn check(&self) -> bool {
        let m = self.mask();
        self.slots.iter().enumerate().all(|(i, s)| match s {
            None => true,
            Some(e) => {
                let h = self.home(&e.key);
                (i.wrapping_sub(h) & m) == e.dist
                    && (1..=e.dist).all(|j| {
                        self.slots[i.wrapping_sub(j) & m].is_some()
                    })
            }
        })
    }

    /// (키, 값) 반복자.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().flatten().map(|e| (&e.key, &e.val))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashMap;

    #[test]
    fn matches_std_random() {
        let mut r = Rng(0xDEAD_BEEF);
        let mut t = RobinHoodMap::new();
        let mut m = HashMap::new();
        for step in 0..30_000 {
            let k = r.below(700);
            match r.below(3) {
                0 => assert_eq!(t.insert(k, step), m.insert(k, step)),
                1 => assert_eq!(t.remove(&k), m.remove(&k)),
                _ => assert_eq!(t.get(&k), m.get(&k)),
            }
            if step % 1000 == 0 {
                assert!(t.check());
            }
        }
        assert_eq!(t.len(), m.len());
        assert_eq!(t.iter().count(), m.len());
    }

    #[test]
    fn small_variance() {
        let mut t = RobinHoodMap::new();
        for k in 0..50_000u64 {
            t.insert(k, ());
        }
        assert!(t.check());
        assert!(t.mean_dist() < 4.0);
        assert!(t.max_dist() < 64);
    }

    #[test]
    fn remove_all_leaves_empty() {
        let mut t = RobinHoodMap::new();
        for k in 0..100 {
            t.insert(k, k);
        }
        for k in 0..100 {
            assert_eq!(t.remove(&k), Some(k));
            assert!(t.check());
        }
        assert!(t.is_empty());
        assert_eq!(t.get(&1), None);
    }
}
