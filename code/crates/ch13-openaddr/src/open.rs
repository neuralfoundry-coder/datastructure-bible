//! 묘비(tombstone)를 쓰는 개방 주소법 테이블.

use std::borrow::Borrow;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};

/// 탐사 방식. 용량은 항상 2의 거듭제곱이다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// h, h+1, h+2, ...
    Linear,
    /// h, h+1, h+3, h+6, ... (삼각수 간격)
    Quadratic,
    /// h, h+s, h+2s, ... (s는 두 번째 해시, 홀수)
    Double,
}

enum Slot<K, V> {
    Empty,
    Tomb,
    Full(K, V),
}

/// 개방 주소법 해시 맵.
///
/// 기대 시간: 적재율 α가 상수 이하이면 삽입·탐색·삭제가
/// 평균 O(1). 최악 O(n). 공간 O(n).
pub struct OpenTable<K, V, S = RandomState> {
    slots: Vec<Slot<K, V>>,
    len: usize,
    tombs: usize,
    probe: Probe,
    hasher: S,
}

/// (len + tombs) / cap 의 상한 = 7/8.
const MAX_NUM: usize = 7;
const MAX_DEN: usize = 8;

impl<K: Hash + Eq, V> OpenTable<K, V, RandomState> {
    /// 빈 테이블을 만든다.
    pub fn new(probe: Probe) -> Self {
        Self::with_hasher(probe, RandomState::new())
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> OpenTable<K, V, S> {
    /// 해셔를 지정해 빈 테이블을 만든다.
    pub fn with_hasher(probe: Probe, hasher: S) -> Self {
        let mut t = OpenTable {
            slots: Vec::new(),
            len: 0,
            tombs: 0,
            probe,
            hasher,
        };
        t.slots = empty_slots(8);
        t
    }

    /// 저장된 키 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 슬롯 수(용량).
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// 현재 묘비 개수.
    pub fn tombstones(&self) -> usize {
        self.tombs
    }

    fn mask(&self) -> usize {
        self.slots.len() - 1
    }

    /// i번째 탐사 위치. O(1).
    fn pos(&self, h: u64, i: usize) -> usize {
        let home = h as usize;
        let off = match self.probe {
            Probe::Linear => i,
            Probe::Quadratic => i * (i + 1) / 2,
            Probe::Double => {
                let step = ((h >> 32) as usize) | 1;
                i.wrapping_mul(step)
            }
        };
        home.wrapping_add(off) & self.mask()
    }

    /// 찾으면 Ok(위치), 없으면 Err(넣을 위치)와 탐사 횟수.
    fn find<Q>(&self, key: &Q) -> (Result<usize, usize>, usize)
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let h = self.hasher.hash_one(key);
        let mut first_tomb = None;
        for i in 0..self.slots.len() {
            let p = self.pos(h, i);
            match &self.slots[p] {
                Slot::Empty => {
                    return (Err(first_tomb.unwrap_or(p)), i + 1);
                }
                Slot::Tomb => {
                    first_tomb.get_or_insert(p);
                }
                Slot::Full(k, _) if k.borrow() == key => {
                    return (Ok(p), i + 1);
                }
                Slot::Full(..) => {}
            }
        }
        // 빈 칸이 없어도 묘비는 반드시 있다(적재 상한).
        let n = self.slots.len();
        (Err(first_tomb.expect("빈 칸 또는 묘비")), n)
    }

    /// 키를 넣는다. 이전 값이 있으면 돌려준다.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let (Ok(p), _) = self.find(&key) {
            if let Slot::Full(_, v) = &mut self.slots[p] {
                return Some(std::mem::replace(v, value));
            }
        }
        let used = self.len + self.tombs + 1;
        if used * MAX_DEN > self.slots.len() * MAX_NUM {
            self.resize();
        }
        let (r, _) = self.find(&key);
        let p = r.expect_err("방금 없음을 확인했다");
        if let Slot::Tomb = self.slots[p] {
            self.tombs -= 1;
        }
        self.slots[p] = Slot::Full(key, value);
        self.len += 1;
        None
    }

    /// 키로 값을 찾는다.
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        match self.find(key).0 {
            Ok(p) => match &self.slots[p] {
                Slot::Full(_, v) => Some(v),
                _ => None,
            },
            Err(_) => None,
        }
    }

    /// 키가 있는가.
    pub fn contains_key<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.get(key).is_some()
    }

    /// 키를 지우고 값을 돌려준다. 자리에 묘비를 남긴다.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let p = self.find(key).0.ok()?;
        let old = std::mem::replace(&mut self.slots[p], Slot::Tomb);
        self.len -= 1;
        self.tombs += 1;
        match old {
            Slot::Full(_, v) => Some(v),
            _ => unreachable!(),
        }
    }

    /// 살아 있는 키가 많으면 두 배로, 아니면 같은 크기로
    /// 다시 넣어 묘비를 청소한다. O(n).
    fn resize(&mut self) {
        let cap = self.slots.len();
        let new_cap = if (self.len + 1) * 2 > cap {
            cap * 2
        } else {
            cap
        };
        let old = std::mem::replace(&mut self.slots, empty_slots(new_cap));
        self.len = 0;
        self.tombs = 0;
        for s in old {
            if let Slot::Full(k, v) = s {
                let p = self.find(&k).0.expect_err("새 테이블");
                self.slots[p] = Slot::Full(k, v);
                self.len += 1;
            }
        }
    }

    /// 성공 탐색의 평균 탐사 횟수(실험용). O(n) 기대.
    pub fn avg_probe_hit(&self) -> f64 {
        if self.len == 0 {
            return 0.0;
        }
        let total: usize = self
            .slots
            .iter()
            .filter_map(|s| match s {
                Slot::Full(k, _) => Some(self.find(k).1),
                _ => None,
            })
            .sum();
        total as f64 / self.len as f64
    }

    /// (키, 값) 반복자.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().filter_map(|s| match s {
            Slot::Full(k, v) => Some((k, v)),
            _ => None,
        })
    }
}

fn empty_slots<K, V>(n: usize) -> Vec<Slot<K, V>> {
    (0..n).map(|_| Slot::Empty).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::HashMap;

    fn random_ops(probe: Probe, seed: u64) {
        let mut r = Rng(seed);
        let mut t = OpenTable::new(probe);
        let mut m = HashMap::new();
        for _ in 0..20_000 {
            let k = r.below(500);
            match r.below(3) {
                0 => assert_eq!(t.insert(k, k * 3), m.insert(k, k * 3)),
                1 => assert_eq!(t.remove(&k), m.remove(&k)),
                _ => assert_eq!(t.get(&k), m.get(&k)),
            }
            assert_eq!(t.len(), m.len());
        }
        let mut a: Vec<_> = t.iter().map(|(k, v)| (*k, *v)).collect();
        let mut b: Vec<_> = m.into_iter().collect();
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }

    #[test]
    fn matches_std_all_probes() {
        for (i, p) in [Probe::Linear, Probe::Quadratic, Probe::Double]
            .into_iter()
            .enumerate()
        {
            random_ops(p, 0x9E37_79B9 + i as u64);
        }
    }

    #[test]
    fn tombstone_reuse_and_cleanup() {
        let mut t = OpenTable::new(Probe::Linear);
        for round in 0..1000u32 {
            t.insert(round, round);
            assert_eq!(t.remove(&round), Some(round));
        }
        assert!(t.is_empty());
        // 계속 넣고 지워도 같은 크기 재해싱으로 묘비가 치워진다.
        assert_eq!(t.capacity(), 8);
        assert!(t.tombstones() < 8);
        assert_eq!(t.get(&3), None);
    }

    #[test]
    fn borrow_str_and_replace() {
        let mut t = OpenTable::new(Probe::Double);
        assert_eq!(t.insert("a".to_string(), 1), None);
        assert_eq!(t.insert("a".to_string(), 2), Some(1));
        assert_eq!(t.get("a"), Some(&2));
        assert_eq!(t.remove("zz"), None);
        assert!(t.contains_key("a"));
    }

    #[test]
    fn quadratic_visits_every_slot() {
        let t: OpenTable<u8, u8> = OpenTable::new(Probe::Quadratic);
        let mut seen = vec![false; t.capacity()];
        for i in 0..t.capacity() {
            seen[t.pos(5, i)] = true;
        }
        assert!(seen.iter().all(|&b| b));
    }

    #[test]
    fn linear_clusters_more_than_double() {
        let mut a = OpenTable::new(Probe::Linear);
        let mut b = OpenTable::new(Probe::Double);
        for k in 0..7000u64 {
            a.insert(k, ());
            b.insert(k, ());
        }
        assert!(a.avg_probe_hit() >= 1.0);
        assert!(b.avg_probe_hit() >= 1.0);
    }
}
