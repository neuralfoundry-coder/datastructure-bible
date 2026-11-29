//! 락 분할 해시 맵: 키의 해시로 조각(shard)을 고르고 조각마다
//! 읽기–쓰기 락을 둔다. DashMap과 같은 설계다.
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

/// 조각 수가 2의 거듭제곱인 동시성 해시 맵.
/// 연산은 기대 O(1), 서로 다른 조각의 연산은 동시에 진행된다.
pub struct StripedMap<K, V, S = RandomState> {
    shards: Box<[RwLock<HashMap<K, V, S>>]>,
    hasher: S,
    shift: u32,
}

impl<K: Hash + Eq, V> StripedMap<K, V> {
    /// 조각 `2^bits`개로 만든다(무작위 해시 시드).
    pub fn new(bits: u32) -> Self {
        Self::with_hasher(bits, RandomState::new())
    }
}

impl<K: Hash + Eq, V, S: BuildHasher + Clone> StripedMap<K, V, S> {
    /// 해셔를 지정해 만든다.
    pub fn with_hasher(bits: u32, hasher: S) -> Self {
        assert!((1..=16).contains(&bits));
        let shards = (0..1usize << bits)
            .map(|_| RwLock::new(HashMap::with_hasher(hasher.clone())))
            .collect();
        Self {
            shards,
            hasher,
            shift: 64 - bits,
        }
    }

    /// 키가 속한 조각 번호. 해시의 *상위* 비트를 쓴다.
    /// 하위 비트는 조각 안 HashMap이 다시 쓰므로 겹치지 않게.
    pub fn shard_of(&self, k: &K) -> usize {
        (self.hasher.hash_one(k) >> self.shift) as usize
    }

    fn read(&self, i: usize) -> RwLockReadGuard<'_, HashMap<K, V, S>> {
        // 독(poison)은 다른 스레드가 쥔 채 패닉했다는 뜻이다.
        // 이 맵은 연산마다 불변식이 지켜지므로 그대로 쓴다.
        self.shards[i].read().unwrap_or_else(|e| e.into_inner())
    }

    fn write(&self, i: usize) -> RwLockWriteGuard<'_, HashMap<K, V, S>> {
        self.shards[i].write().unwrap_or_else(|e| e.into_inner())
    }

    /// 넣고 이전 값을 돌려준다.
    pub fn insert(&self, k: K, v: V) -> Option<V> {
        let i = self.shard_of(&k);
        self.write(i).insert(k, v)
    }

    /// 지우고 값을 돌려준다.
    pub fn remove(&self, k: &K) -> Option<V> {
        self.write(self.shard_of(k)).remove(k)
    }

    /// 값을 복사해 돌려준다. 참조를 밖으로 내보내지 않는다.
    pub fn get_cloned(&self, k: &K) -> Option<V>
    where
        V: Clone,
    {
        self.read(self.shard_of(k)).get(k).cloned()
    }

    /// 읽기 락을 쥔 채 클로저에 값을 빌려준다.
    pub fn with<R>(&self, k: &K, f: impl FnOnce(Option<&V>) -> R) -> R {
        f(self.read(self.shard_of(k)).get(k))
    }

    /// 원자적 읽기–수정–쓰기. 없으면 `init`으로 만든다.
    /// 클로저 안에서 같은 맵을 다시 부르면 교착된다.
    pub fn update<R>(
        &self,
        k: K,
        init: impl FnOnce() -> V,
        f: impl FnOnce(&mut V) -> R,
    ) -> R {
        let i = self.shard_of(&k);
        let mut g = self.write(i);
        f(g.entry(k).or_insert_with(init))
    }

    /// 두 키를 한꺼번에 고친다. 조각 번호 순서로 락을 잡아
    /// 교착(deadlock)을 막는다.
    pub fn update_pair(
        &self,
        a: &K,
        b: &K,
        f: impl FnOnce(Option<&mut V>, Option<&mut V>),
    ) {
        let (ia, ib) = (self.shard_of(a), self.shard_of(b));
        if ia == ib {
            let mut g = self.write(ia);
            if a == b {
                return f(g.get_mut(a), None);
            }
            // 같은 조각의 서로 다른 두 키: a를 잠시 빼서 빌린다.
            let mut ea = g.remove_entry(a);
            f(ea.as_mut().map(|e| &mut e.1), g.get_mut(b));
            if let Some((ka, va)) = ea {
                g.insert(ka, va);
            }
            return;
        }
        let (lo, hi) = (ia.min(ib), ia.max(ib));
        let mut g_lo = self.write(lo);
        let mut g_hi = self.write(hi);
        let (ga, gb) = if ia < ib {
            (&mut g_lo, &mut g_hi)
        } else {
            (&mut g_hi, &mut g_lo)
        };
        f(ga.get_mut(a), gb.get_mut(b));
    }

    /// 전체 원소 수. 조각을 차례로 읽으므로 순간 스냅숏이
    /// 아니다(약한 일관성).
    pub fn len(&self) -> usize {
        (0..self.shards.len()).map(|i| self.read(i).len()).sum()
    }

    /// 비었는가(약한 일관성).
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 조각별 원소 수(부하 분포 관찰용).
    pub fn shard_sizes(&self) -> Vec<usize> {
        (0..self.shards.len()).map(|i| self.read(i).len()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    struct Rng(u64);
    impl Rng {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
    }

    #[test]
    fn random_ops_match_std_hashmap() {
        let m = StripedMap::new(3);
        let mut n = HashMap::new();
        let mut r = Rng(12345);
        for _ in 0..20_000 {
            let k = r.below(200);
            match r.below(4) {
                0 | 1 => {
                    let v = r.below(1000);
                    assert_eq!(m.insert(k, v), n.insert(k, v));
                }
                2 => assert_eq!(m.remove(&k), n.remove(&k)),
                _ => assert_eq!(m.get_cloned(&k), n.get(&k).copied()),
            }
        }
        assert_eq!(m.len(), n.len());
        assert_eq!(m.shard_sizes().iter().sum::<usize>(), n.len());
    }

    #[test]
    fn concurrent_counters_are_exact() {
        let m = Arc::new(StripedMap::new(4));
        let hs: Vec<_> = (0..8u64)
            .map(|t| {
                let m = Arc::clone(&m);
                thread::spawn(move || {
                    for i in 0..5_000u64 {
                        m.update((i + t) % 64, || 0u64, |c| *c += 1);
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        let total: u64 =
            (0..64).map(|k| m.get_cloned(&k).unwrap_or(0)).sum();
        assert_eq!(total, 40_000);
    }

    #[test]
    fn pair_transfers_conserve_money_without_deadlock() {
        let m = Arc::new(StripedMap::new(2));
        for k in 0..16u64 {
            m.insert(k, 1_000i64);
        }
        let hs: Vec<_> = (0..6u64)
            .map(|t| {
                let m = Arc::clone(&m);
                thread::spawn(move || {
                    let mut r = Rng(t + 1);
                    for _ in 0..3_000 {
                        let a = r.below(16);
                        let b = r.below(16);
                        m.update_pair(&a, &b, |x, y| {
                            if let (Some(x), Some(y)) = (x, y) {
                                *x -= 7;
                                *y += 7;
                            }
                        });
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        let sum: i64 = (0..16).map(|k| m.get_cloned(&k).unwrap()).sum();
        assert_eq!(sum, 16_000);
    }

    #[test]
    fn poisoned_shard_still_usable() {
        let m = Arc::new(StripedMap::new(1));
        m.insert(1u8, 1u8);
        let m2 = Arc::clone(&m);
        let _ = thread::spawn(move || {
            m2.update(1, || 0, |_| panic!("일부러 패닉"));
        })
        .join();
        assert_eq!(m.get_cloned(&1), Some(1));
        assert_eq!(m.with(&1, |v| v.copied()), Some(1));
    }
}
