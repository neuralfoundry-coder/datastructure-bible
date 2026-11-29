//! 두 표 쿠쿠 해싱(Pagh & Rodler, 2001).

use std::borrow::Borrow;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

/// 쿠쿠 해시 맵. 탐색·삭제는 최악 O(1)(두 칸만 본다),
/// 삽입은 기대 분할상환 O(1). 적재율은 50% 미만으로 둔다.
pub struct CuckooMap<K, V, S = RandomState> {
    tables: [Vec<Option<(K, V)>>; 2],
    len: usize,
    seed: u64,
    hasher: S,
    /// 재해싱 횟수(실험용).
    pub rehashes: usize,
}

impl<K: Hash + Eq, V> CuckooMap<K, V, RandomState> {
    /// 빈 맵.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Hash + Eq, V> Default for CuckooMap<K, V, RandomState> {
    fn default() -> Self {
        Self::new()
    }
}

fn empty<T>(n: usize) -> Vec<Option<T>> {
    (0..n).map(|_| None).collect()
}

impl<K: Hash + Eq, V, S: BuildHasher> CuckooMap<K, V, S> {
    /// 해셔 지정. 두 해시 함수는 (seed, 표 번호)를 섞어 만든다.
    pub fn with_hasher(hasher: S) -> Self {
        CuckooMap {
            tables: [empty(8), empty(8)],
            len: 0,
            seed: 0,
            hasher,
            rehashes: 0,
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

    fn idx<Q: Hash + ?Sized>(&self, t: usize, k: &Q) -> usize {
        let h = self.hasher.hash_one((self.seed, t as u8, k));
        h as usize & (self.tables[t].len() - 1)
    }

    fn locate<Q>(&self, key: &Q) -> Option<(usize, usize)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        for t in 0..2 {
            let i = self.idx(t, key);
            if let Some((k, _)) = &self.tables[t][i] {
                if k.borrow() == key {
                    return Some((t, i));
                }
            }
        }
        None
    }

    /// 값 찾기. 최악 O(1): 두 칸만 본다.
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let (t, i) = self.locate(key)?;
        self.tables[t][i].as_ref().map(|(_, v)| v)
    }

    /// 지우기. 최악 O(1).
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let (t, i) = self.locate(key)?;
        self.len -= 1;
        self.tables[t][i].take().map(|(_, v)| v)
    }

    /// 넣기. 자리가 차 있으면 원래 주인을 다른 표로 걷어찬다.
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        if let Some((t, i)) = self.locate(&key) {
            let (_, v) = self.tables[t][i].as_mut().unwrap();
            return Some(std::mem::replace(v, val));
        }
        if (self.len + 1) * 2 > self.tables[0].len() {
            self.rebuild(self.tables[0].len() * 2);
        }
        let mut item = (key, val);
        loop {
            match self.try_place(item) {
                None => break,
                Some(back) => {
                    // 사이클: 새 해시 함수로 다시 짓는다.
                    item = back;
                    self.rebuild(self.tables[0].len());
                }
            }
        }
        self.len += 1;
        None
    }

    /// 최대 걷어차기 횟수 안에 자리를 찾으면 None, 실패하면
    /// 마지막에 손에 남은 항목을 돌려준다.
    fn try_place(&mut self, mut item: (K, V)) -> Option<(K, V)> {
        let n = self.tables[0].len();
        let max_kicks = 8 + 4 * (usize::BITS - n.leading_zeros());
        let mut t = 0;
        for _ in 0..max_kicks {
            let i = self.idx(t, &item.0);
            match self.tables[t][i].replace(item) {
                None => return None,
                Some(evicted) => item = evicted,
            }
            t ^= 1;
        }
        Some(item)
    }

    fn drain_all(&mut self) -> Vec<(K, V)> {
        let old = std::mem::replace(&mut self.tables, [empty(0), empty(0)]);
        old.into_iter().flatten().flatten().collect()
    }

    /// 새 시드(새 해시 함수 쌍)로 크기 n의 표를 다시 짓는다.
    /// 실패하면 시드를 바꿔 다시 시도한다. 기대 O(n).
    fn rebuild(&mut self, n: usize) {
        self.rehashes += 1;
        let mut items = self.drain_all();
        loop {
            self.seed = self.seed.wrapping_add(1);
            self.tables = [empty(n), empty(n)];
            let mut stuck = None;
            while let Some(it) = items.pop() {
                if let Some(back) = self.try_place(it) {
                    stuck = Some(back);
                    break;
                }
            }
            match stuck {
                None => return,
                Some(back) => {
                    items.push(back);
                    items.extend(self.drain_all());
                }
            }
        }
    }

    /// (키, 값) 반복자.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.tables
            .iter()
            .flat_map(|t| t.iter().flatten())
            .map(|(k, v)| (k, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashMap;

    #[test]
    fn matches_std_random() {
        let mut r = Rng(7);
        let mut t = CuckooMap::new();
        let mut m = HashMap::new();
        for step in 0..40_000u64 {
            let k = r.below(1200);
            match r.below(3) {
                0 => assert_eq!(t.insert(k, step), m.insert(k, step)),
                1 => assert_eq!(t.remove(&k), m.remove(&k)),
                _ => assert_eq!(t.get(&k), m.get(&k)),
            }
        }
        assert_eq!(t.len(), m.len());
        assert_eq!(t.iter().count(), m.len());
    }

    #[test]
    fn many_inserts() {
        let mut t = CuckooMap::new();
        for k in 0..20_000u32 {
            t.insert(k, k);
        }
        for k in 0..20_000u32 {
            assert_eq!(t.get(&k), Some(&k));
        }
        assert_eq!(t.get(&20_000), None);
    }
}
