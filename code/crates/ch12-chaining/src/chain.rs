//! 분리 체이닝(separate chaining) 해시 맵.
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};
use std::mem;

type Link<K, V> = Option<Box<Node<K, V>>>;

struct Node<K, V> {
    hash: u64, // 재해싱 때 다시 해시하지 않으려고 저장
    key: K,
    value: V,
    next: Link<K, V>,
}

/// 버킷마다 단일 연결 리스트를 두는 해시 맵.
/// 용량은 2의 거듭제곱, 최대 적재율은 3/4이다.
pub struct ChainMap<K, V, S = RandomState> {
    buckets: Vec<Link<K, V>>,
    len: usize,
    hasher: S,
}

const MIN_CAP: usize = 8;

impl<K: Hash + Eq, V> ChainMap<K, V, RandomState> {
    /// 빈 맵. 첫 삽입 때 버킷을 만든다.
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Hash + Eq, V> Default for ChainMap<K, V, RandomState> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> ChainMap<K, V, S> {
    /// 해시 함수를 지정해 만든다.
    pub fn with_hasher(hasher: S) -> Self {
        ChainMap {
            buckets: Vec::new(),
            len: 0,
            hasher,
        }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 버킷 수.
    pub fn capacity(&self) -> usize {
        self.buckets.len()
    }

    /// 적재율 n/m.
    pub fn load_factor(&self) -> f64 {
        if self.buckets.is_empty() {
            0.0
        } else {
            self.len as f64 / self.buckets.len() as f64
        }
    }

    fn index(&self, hash: u64) -> usize {
        // 상위 비트를 쓰도록 섞은 뒤 2의 거듭제곱으로 축소.
        let h = hash ^ (hash >> 32);
        (h as usize) & (self.buckets.len() - 1)
    }

    /// 가장 긴 체인 길이(진단용). O(n + m).
    pub fn max_chain(&self) -> usize {
        let mut best = 0;
        for b in &self.buckets {
            let (mut c, mut cur) = (0, b.as_deref());
            while let Some(n) = cur {
                c += 1;
                cur = n.next.as_deref();
            }
            best = best.max(c);
        }
        best
    }

    /// 버킷 수를 `new_cap`(2의 거듭제곱)으로 바꾸고 노드를 옮긴다.
    /// 노드는 새로 할당하지 않고 포인터만 옮긴다. O(n + m).
    fn resize(&mut self, new_cap: usize) {
        debug_assert!(new_cap.is_power_of_two());
        let mut fresh: Vec<Link<K, V>> = Vec::with_capacity(new_cap);
        fresh.resize_with(new_cap, || None);
        let old = mem::replace(&mut self.buckets, fresh);
        for mut head in old {
            while let Some(mut node) = head {
                head = node.next.take();
                let i = self.index(node.hash);
                node.next = self.buckets[i].take();
                self.buckets[i] = Some(node);
            }
        }
    }

    fn grow_if_needed(&mut self) {
        let m = self.buckets.len();
        if m == 0 {
            self.resize(MIN_CAP);
        } else if (self.len + 1) * 4 > m * 3 {
            self.resize(m * 2); // 적재율 3/4 초과 시 두 배
        }
    }

    /// 넣는다. 같은 키가 있으면 값을 바꾸고 옛 값을 돌려준다.
    /// 기대 O(1 + α), 재해싱은 상각 O(1).
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let hash = self.hasher.hash_one(&key);
        if let Some(v) = self.get_mut_hashed(hash, &key) {
            return Some(mem::replace(v, value));
        }
        self.grow_if_needed();
        let i = self.index(hash);
        let next = self.buckets[i].take();
        self.buckets[i] = Some(Box::new(Node {
            hash,
            key,
            value,
            next,
        }));
        self.len += 1;
        None
    }

    fn get_mut_hashed(&mut self, hash: u64, key: &K) -> Option<&mut V> {
        if self.buckets.is_empty() {
            return None;
        }
        let i = self.index(hash);
        let mut cur = self.buckets[i].as_deref_mut();
        while let Some(n) = cur {
            // 해시를 먼저 비교하면 비싼 키 비교를 대부분 건너뛴다.
            if n.hash == hash && n.key == *key {
                return Some(&mut n.value);
            }
            cur = n.next.as_deref_mut();
        }
        None
    }

    /// 조회. 기대 O(1 + α).
    pub fn get(&self, key: &K) -> Option<&V> {
        if self.buckets.is_empty() {
            return None;
        }
        let hash = self.hasher.hash_one(key);
        let mut cur = self.buckets[self.index(hash)].as_deref();
        while let Some(n) = cur {
            if n.hash == hash && n.key == *key {
                return Some(&n.value);
            }
            cur = n.next.as_deref();
        }
        None
    }

    /// 가변 조회. 기대 O(1 + α).
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let hash = self.hasher.hash_one(key);
        self.get_mut_hashed(hash, key)
    }

    /// 삭제. 리스트에서 노드를 떼어 낸다. 기대 O(1 + α).
    pub fn remove(&mut self, key: &K) -> Option<V> {
        if self.buckets.is_empty() {
            return None;
        }
        let hash = self.hasher.hash_one(key);
        let i = self.index(hash);
        // `link`는 "다음 노드를 가리키는 칸"을 따라간다.
        let mut link = &mut self.buckets[i];
        loop {
            match link {
                None => return None,
                Some(n) if n.hash == hash && n.key == *key => {
                    let mut node = link.take().unwrap();
                    *link = node.next.take();
                    self.len -= 1;
                    return Some(node.value);
                }
                Some(n) => link = &mut n.next,
            }
        }
    }

    /// 모든 (키, 값) 쌍. 순서는 정해져 있지 않다. O(n + m).
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.buckets.iter().flat_map(|b| {
            let mut cur = b.as_deref();
            std::iter::from_fn(move || {
                let n = cur?;
                cur = n.next.as_deref();
                Some((&n.key, &n.value))
            })
        })
    }
}

impl<K, V, S> Drop for ChainMap<K, V, S> {
    /// 긴 체인을 재귀로 해제하면 스택이 넘칠 수 있어 반복으로 푼다.
    fn drop(&mut self) {
        for b in &mut self.buckets {
            let mut cur = b.take();
            while let Some(mut n) = cur {
                cur = n.next.take();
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
    fn basic_and_edges() {
        let mut m: ChainMap<String, i32> = ChainMap::new();
        assert_eq!(m.get(&"x".into()), None);
        assert_eq!(m.remove(&"x".into()), None);
        assert_eq!(m.insert("a".into(), 1), None);
        assert_eq!(m.insert("a".into(), 2), Some(1));
        *m.get_mut(&"a".into()).unwrap() += 10;
        assert_eq!(m.get(&"a".into()), Some(&12));
        assert_eq!(m.remove(&"a".into()), Some(12));
        assert!(m.is_empty());
    }

    #[test]
    fn load_factor_stays_bounded() {
        let mut m = ChainMap::new();
        for i in 0..10_000u32 {
            m.insert(i, i);
            assert!(m.load_factor() <= 0.75);
        }
        assert_eq!(m.capacity(), 16_384);
        assert!(m.max_chain() < 12);
    }

    #[test]
    fn random_ops_match_std() {
        let mut r = XorShift(42);
        let mut a = ChainMap::new();
        let mut b = HashMap::new();
        for _ in 0..50_000 {
            let k = r.next_u64() % 2_000;
            let v = r.next_u64();
            match v % 4 {
                0 | 1 => assert_eq!(a.insert(k, v), b.insert(k, v)),
                2 => assert_eq!(a.remove(&k), b.remove(&k)),
                _ => assert_eq!(a.get(&k), b.get(&k)),
            }
            assert_eq!(a.len(), b.len());
        }
        let mut x: Vec<_> = a.iter().map(|(k, v)| (*k, *v)).collect();
        let mut y: Vec<_> = b.into_iter().collect();
        x.sort();
        y.sort();
        assert_eq!(x, y);
    }

    #[test]
    fn worst_case_hash_still_correct_and_drop_is_safe() {
        // 모든 키가 한 버킷: 체인 길이 n. 정확성은 유지된다.
        let mut m = ChainMap::with_hasher(ConstBuild);
        for i in 0..2_000u32 {
            m.insert(i, i);
        }
        assert_eq!(m.max_chain(), 2_000);
        assert_eq!(m.get(&1234), Some(&1234));
        let mut big = ChainMap::with_hasher(ConstBuild);
        for i in 0..200_000u32 {
            // insert 는 체인 전체를 비교해 O(n^2)이므로, 시험
            // 속도를 위해 노드를 직접 머리에 붙여 긴 체인을 만든다.
            let next = big.buckets.first_mut().and_then(|b| b.take());
            if big.buckets.is_empty() {
                big.resize(8);
            }
            big.buckets[0] = Some(Box::new(Node {
                hash: 0,
                key: i,
                value: (),
                next,
            }));
        }
        drop(big); // 재귀 해제였다면 스택 넘침
    }
}
