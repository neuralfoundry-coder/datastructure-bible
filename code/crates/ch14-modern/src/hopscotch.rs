//! 홉스카치 해싱(Herlihy, Shavit, Tzafrir, 2008).

use std::borrow::Borrow;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

/// 이웃(neighborhood) 크기. 키는 집에서 H칸 안에만 산다.
pub const H: usize = 32;

/// 홉스카치 해시 맵. 탐색은 최악 H칸(= O(1)),
/// 삽입은 기대 O(1).
pub struct HopscotchMap<K, V, S = RandomState> {
    slots: Vec<Option<(K, V)>>,
    /// hop[b]의 비트 i = "b+i 칸에 집이 b인 키가 있다".
    hop: Vec<u32>,
    len: usize,
    hasher: S,
}

impl<K: Hash + Eq, V> HopscotchMap<K, V, RandomState> {
    /// 빈 맵.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Hash + Eq, V> Default for HopscotchMap<K, V, RandomState> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> HopscotchMap<K, V, S> {
    /// 해셔 지정.
    pub fn with_hasher(hasher: S) -> Self {
        HopscotchMap {
            slots: (0..64).map(|_| None).collect(),
            hop: vec![0; 64],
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
        let b = self.home(key);
        let mut bits = self.hop[b];
        while bits != 0 {
            let p = (b + bits.trailing_zeros() as usize) & self.mask();
            if let Some((k, _)) = &self.slots[p] {
                if k.borrow() == key {
                    return Some(p);
                }
            }
            bits &= bits - 1;
        }
        None
    }

    /// 값 찾기. 최악 H번 비교.
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let p = self.find(key)?;
        self.slots[p].as_ref().map(|(_, v)| v)
    }

    /// 지우기: 칸을 비우고 비트를 끈다. 묘비가 없다.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let p = self.find(key)?;
        let b = self.home(key);
        self.hop[b] &= !(1 << ((p.wrapping_sub(b)) & self.mask()));
        self.len -= 1;
        self.slots[p].take().map(|(_, v)| v)
    }

    /// 넣기.
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        if let Some(p) = self.find(&key) {
            let (_, v) = self.slots[p].as_mut().unwrap();
            return Some(std::mem::replace(v, val));
        }
        let mut item = (key, val);
        loop {
            if (self.len + 1) * 10 <= self.slots.len() * 9 {
                match self.try_insert(item) {
                    Ok(()) => {
                        self.len += 1;
                        return None;
                    }
                    Err(back) => item = back,
                }
            }
            self.grow();
        }
    }

    fn try_insert(&mut self, item: (K, V)) -> Result<(), (K, V)> {
        let m = self.mask();
        let b = self.home(&item.0);
        // 1. 집에서부터 선형으로 빈 칸을 찾는다.
        let mut d = 0;
        while self.slots[(b + d) & m].is_some() {
            d += 1;
            if d > m {
                return Err(item);
            }
        }
        // 2. 빈 칸이 이웃 밖이면 앞쪽 키를 밀어 빈 칸을 당긴다.
        while d >= H {
            let free = (b + d) & m;
            match self.hop_closer(free) {
                Some(newfree) => d = newfree.wrapping_sub(b) & m,
                None => return Err(item),
            }
        }
        let p = (b + d) & m;
        self.slots[p] = Some(item);
        self.hop[b] |= 1 << d;
        Ok(())
    }

    /// free 칸 앞 H-1개 집 가운데, free로 옮겨도 이웃 안에
    /// 머무는 키를 찾아 옮기고 새 빈 칸을 돌려준다.
    fn hop_closer(&mut self, free: usize) -> Option<usize> {
        let m = self.mask();
        for back in (1..H).rev() {
            let b = free.wrapping_sub(back) & m;
            let bits = self.hop[b];
            // 집 b의 키 중 free보다 앞(오프셋 < back)에 있는 것.
            let cand = bits & ((1u32 << back) - 1);
            if cand != 0 {
                let off = cand.trailing_zeros() as usize;
                let from = (b + off) & m;
                self.slots[free] = self.slots[from].take();
                self.hop[b] = (bits & !(1 << off)) | (1 << back);
                return Some(from);
            }
        }
        None
    }

    fn grow(&mut self) {
        let n = self.slots.len() * 2;
        let old = std::mem::replace(
            &mut self.slots,
            (0..n).map(|_| None).collect(),
        );
        self.hop = vec![0; n];
        self.len = 0;
        for it in old.into_iter().flatten() {
            // 두 배가 된 표에서는 거의 항상 성공한다.
            match self.try_insert(it) {
                Ok(()) => self.len += 1,
                Err(it) => {
                    let mut rest: Vec<_> = std::mem::take(&mut self.slots)
                        .into_iter()
                        .flatten()
                        .collect();
                    rest.push(it);
                    self.slots = (0..n).map(|_| None).collect();
                    self.hop = vec![0; n];
                    self.len = 0;
                    for it in rest {
                        self.insert(it.0, it.1);
                    }
                    return;
                }
            }
        }
    }

    /// 모든 키가 이웃 안에 있고 비트맵과 일치하는지 검사.
    pub fn check(&self) -> bool {
        let m = self.mask();
        let mut count = 0;
        for (b, &bits) in self.hop.iter().enumerate() {
            for off in 0..H {
                if bits >> off & 1 == 1 {
                    let p = (b + off) & m;
                    match &self.slots[p] {
                        Some((k, _)) if self.home(k) == b => count += 1,
                        _ => return false,
                    }
                }
            }
        }
        count == self.len
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashMap;

    #[test]
    fn matches_std_random() {
        let mut r = Rng(99);
        let mut t = HopscotchMap::new();
        let mut m = HashMap::new();
        for step in 0..40_000u64 {
            let k = r.below(1500);
            match r.below(3) {
                0 => assert_eq!(t.insert(k, step), m.insert(k, step)),
                1 => assert_eq!(t.remove(&k), m.remove(&k)),
                _ => assert_eq!(t.get(&k), m.get(&k)),
            }
            if step % 2000 == 0 {
                assert!(t.check());
            }
        }
        assert_eq!(t.len(), m.len());
    }

    #[test]
    fn dense_fill() {
        let mut t = HopscotchMap::new();
        for k in 0..30_000u32 {
            t.insert(k, ());
        }
        assert!(t.check());
        assert!(t.get(&29_999).is_some());
    }
}
