//! SwissTable 축소판: 제어 바이트 + 8칸 그룹 SWAR 비교.
//!
//! 실제 hashbrown은 SSE2로 16칸을 한 번에 보고 unsafe로
//! 초기화되지 않은 메모리를 다룬다. 여기서는 안전한 Rust로
//! u64 하나에 8칸을 담아 같은 아이디어를 보인다.

use std::borrow::Borrow;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

/// 빈 칸: 1111_1111.
pub const EMPTY: u8 = 0xFF;
/// 지운 칸(묘비): 1000_0000.
pub const DELETED: u8 = 0x80;
/// 그룹 폭.
pub const GROUP: usize = 8;

const LSB: u64 = 0x0101_0101_0101_0101;
const MSB: u64 = 0x8080_8080_8080_8080;

/// 해시의 위 7비트(h2). 찬 칸의 제어 바이트가 된다.
fn h2(h: u64) -> u8 {
    (h >> 57) as u8
}

/// 그룹에서 바이트가 b인 칸들의 비트마스크(각 바이트 최상위
/// 비트). 드물게 거짓 양성이 있어 키 비교로 확인한다.
pub fn match_byte(group: u64, b: u8) -> u64 {
    let x = group ^ (LSB * b as u64);
    x.wrapping_sub(LSB) & !x & MSB
}

/// EMPTY 칸들의 마스크: 비트 7과 6이 모두 1인 바이트.
pub fn match_empty(group: u64) -> u64 {
    group & (group << 1) & MSB
}

/// EMPTY 또는 DELETED 칸: 비트 7이 1인 바이트.
pub fn match_free(group: u64) -> u64 {
    group & MSB
}

/// SwissTable 방식 해시 맵. 기대 O(1).
pub struct SwissMap<K, V, S = RandomState> {
    ctrl: Vec<u8>,
    slots: Vec<Option<(K, V)>>,
    len: usize,
    /// EMPTY 칸을 더 채울 수 있는 여유.
    growth_left: usize,
    hasher: S,
}

impl<K: Hash + Eq, V> SwissMap<K, V, RandomState> {
    /// 빈 맵.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Hash + Eq, V> Default for SwissMap<K, V, RandomState> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> SwissMap<K, V, S> {
    /// 해셔 지정.
    pub fn with_hasher(hasher: S) -> Self {
        let mut m = SwissMap {
            ctrl: Vec::new(),
            slots: Vec::new(),
            len: 0,
            growth_left: 0,
            hasher,
        };
        m.alloc(16);
        m
    }

    fn alloc(&mut self, cap: usize) {
        self.ctrl = vec![EMPTY; cap];
        self.slots = (0..cap).map(|_| None).collect();
        self.growth_left = cap * 7 / 8;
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
        self.ctrl.len() - 1
    }

    /// pos부터 8칸의 제어 바이트를 u64 하나로 읽는다.
    fn group(&self, pos: usize) -> u64 {
        let mut g = [0u8; GROUP];
        for (i, b) in g.iter_mut().enumerate() {
            *b = self.ctrl[(pos + i) & self.mask()];
        }
        u64::from_le_bytes(g)
    }

    /// 그룹 단위 삼각수 탐사: pos, +8, +16, +24, ...
    fn probe(&self, h: u64) -> impl Iterator<Item = usize> + '_ {
        let mask = self.mask();
        let groups = self.ctrl.len() / GROUP;
        (0..groups).scan((h as usize & mask, 0), move |st, _| {
            let cur = st.0;
            st.1 += GROUP;
            st.0 = (st.0 + st.1) & mask;
            Some(cur)
        })
    }

    fn find<Q>(&self, key: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let h = self.hasher.hash_one(key);
        let tag = h2(h);
        for pos in self.probe(h) {
            let g = self.group(pos);
            let mut m = match_byte(g, tag);
            while m != 0 {
                let i = (m.trailing_zeros() / 8) as usize;
                let p = (pos + i) & self.mask();
                if let Some((k, _)) = &self.slots[p] {
                    if k.borrow() == key {
                        return Some(p);
                    }
                }
                m &= m - 1;
            }
            // EMPTY가 하나라도 있으면 탐사 사슬은 여기서 끝난다.
            if match_empty(g) != 0 {
                return None;
            }
        }
        None
    }

    fn find_free(&self, h: u64) -> usize {
        for pos in self.probe(h) {
            let m = match_free(self.group(pos));
            if m != 0 {
                let i = (m.trailing_zeros() / 8) as usize;
                return (pos + i) & self.mask();
            }
        }
        unreachable!("적재 상한 때문에 빈 칸이 있다")
    }

    /// 값 찾기.
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let p = self.find(key)?;
        self.slots[p].as_ref().map(|(_, v)| v)
    }

    /// 넣기. 분할상환 기대 O(1).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        if let Some(p) = self.find(&key) {
            let (_, v) = self.slots[p].as_mut().unwrap();
            return Some(std::mem::replace(v, val));
        }
        let h = self.hasher.hash_one(&key);
        let mut p = self.find_free(h);
        if self.ctrl[p] == EMPTY && self.growth_left == 0 {
            self.rehash();
            p = self.find_free(h);
        }
        if self.ctrl[p] == EMPTY {
            self.growth_left -= 1;
        }
        self.ctrl[p] = h2(h);
        self.slots[p] = Some((key, val));
        self.len += 1;
        None
    }

    /// 지우기: 제어 바이트를 DELETED로 바꾼다.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let p = self.find(key)?;
        self.ctrl[p] = DELETED;
        self.len -= 1;
        self.slots[p].take().map(|(_, v)| v)
    }

    /// 살아 있는 키가 절반을 넘으면 두 배, 아니면 같은
    /// 크기로 다시 넣어 DELETED를 없앤다.
    fn rehash(&mut self) {
        let cap = self.ctrl.len();
        let new_cap = if self.len * 2 >= cap * 7 / 8 {
            cap * 2
        } else {
            cap
        };
        let old = std::mem::take(&mut self.slots);
        self.alloc(new_cap);
        for (k, v) in old.into_iter().flatten() {
            let h = self.hasher.hash_one(&k);
            let p = self.find_free(h);
            self.ctrl[p] = h2(h);
            self.slots[p] = Some((k, v));
            self.growth_left -= 1;
        }
    }

    /// 용량.
    pub fn capacity(&self) -> usize {
        self.ctrl.len()
    }

    /// (키, 값) 반복자.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().flatten().map(|(k, v)| (k, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashMap;

    #[test]
    fn swar_masks() {
        let g = u64::from_le_bytes([3, EMPTY, 5, DELETED, 3, 0, 7, EMPTY]);
        assert_eq!(match_empty(g), 0x8000_0000_0000_8000);
        assert_eq!(match_free(g), 0x8000_0000_8000_8000);
        let m = match_byte(g, 3);
        assert!(m & 0x80 != 0 && m & 0x80_0000_0000 != 0);
    }

    #[test]
    fn matches_std_random() {
        let mut r = Rng(42);
        let mut t = SwissMap::new();
        let mut m = HashMap::new();
        for step in 0..40_000u64 {
            let k = r.below(900);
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
    fn churn_does_not_grow() {
        let mut t = SwissMap::new();
        for k in 0..100_000u32 {
            t.insert(k, ());
            t.remove(&k);
        }
        assert!(t.is_empty());
        assert_eq!(t.capacity(), 16);
    }

    #[test]
    fn string_keys() {
        let mut t = SwissMap::new();
        t.insert(String::from("서울"), 1);
        t.insert(String::from("부산"), 2);
        assert_eq!(t.get("부산"), Some(&2));
        assert_eq!(t.get("대구"), None);
    }
}
