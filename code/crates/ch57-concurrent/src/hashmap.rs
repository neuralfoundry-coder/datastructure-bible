//! 삽입 전용 락프리 해시 맵.
//!
//! 버킷 배열은 고정이고, 버킷마다 머리에 새 노드를 CAS로 붙인다.
//! 노드를 지우지 않으므로 회수 문제가 없고, 노드는 맵이 사라질 때
//! 한꺼번에 해제한다. 지우기와 크기 조정이 필요하면 56장의 회수
//! 기법과 분할 순서 리스트(split-ordered list)가 필요하다.
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};
use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering::*};

struct Node<K, V> {
    hash: u64,
    key: K,
    value: V,
    next: *mut Node<K, V>,
}

/// 기대 O(1) 조회·삽입(적재율 n/m에 비례). 조회는 대기 없음.
pub struct InsertOnlyMap<K, V, S = RandomState> {
    buckets: Box<[AtomicPtr<Node<K, V>>]>,
    len: AtomicUsize,
    hasher: S,
}

// 안전: 노드는 삽입 뒤 바뀌지 않고, &K·&V가 여러 스레드에 나뉜다.
unsafe impl<K: Send + Sync, V: Send + Sync, S: Send> Send
    for InsertOnlyMap<K, V, S>
{
}
unsafe impl<K: Send + Sync, V: Send + Sync, S: Sync> Sync
    for InsertOnlyMap<K, V, S>
{
}

impl<K: Hash + Eq, V> InsertOnlyMap<K, V> {
    /// 버킷 `m`개(2의 거듭제곱으로 올림)인 맵.
    pub fn with_buckets(m: usize) -> Self {
        let m = m.max(1).next_power_of_two();
        InsertOnlyMap {
            buckets: (0..m)
                .map(|_| AtomicPtr::new(ptr::null_mut()))
                .collect(),
            len: AtomicUsize::new(0),
            hasher: RandomState::new(),
        }
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> InsertOnlyMap<K, V, S> {
    fn slot(&self, h: u64) -> &AtomicPtr<Node<K, V>> {
        &self.buckets[(h as usize) & (self.buckets.len() - 1)]
    }

    fn find(&self, mut p: *mut Node<K, V>, h: u64, k: &K) -> Option<&V> {
        while !p.is_null() {
            // 안전: 노드는 맵이 살아 있는 동안 해제·수정되지 않는다.
            let n = unsafe { &*p };
            if n.hash == h && n.key == *k {
                return Some(&n.value);
            }
            p = n.next;
        }
        None
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        let h = self.hasher.hash_one(k);
        self.find(self.slot(h).load(Acquire), h, k)
    }

    /// 키가 없으면 넣고 `Ok(&새 값)`, 이미 있으면 `Err(&기존 값)`.
    /// 같은 키를 동시에 넣어도 정확히 한 스레드만 이긴다.
    pub fn insert(&self, k: K, v: V) -> Result<&V, &V> {
        let h = self.hasher.hash_one(&k);
        let slot = self.slot(h);
        let mut head = slot.load(Acquire);
        if let Some(old) = self.find(head, h, &k) {
            return Err(old);
        }
        let n = Box::into_raw(Box::new(Node {
            hash: h,
            key: k,
            value: v,
            next: head,
        }));
        loop {
            match slot.compare_exchange_weak(head, n, AcqRel, Acquire) {
                Ok(_) => {
                    self.len.fetch_add(1, Relaxed);
                    // 안전: n은 이제 맵이 소유하며 해제되지 않는다.
                    return Ok(unsafe { &(*n).value });
                }
                Err(cur) => {
                    // 그사이 붙은 노드들만 다시 검사한다.
                    let mut p = cur;
                    while p != head {
                        // 안전: 위와 같다.
                        let m = unsafe { &*p };
                        if m.hash == h && unsafe { m.key == (*n).key } {
                            // 안전: n은 공개된 적이 없다.
                            drop(unsafe { Box::from_raw(n) });
                            return Err(&m.value);
                        }
                        p = m.next;
                    }
                    head = cur;
                    // 안전: n은 아직 이 스레드만 안다.
                    unsafe { (*n).next = head };
                }
            }
        }
    }

    pub fn len(&self) -> usize {
        self.len.load(Relaxed)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<K, V, S> Drop for InsertOnlyMap<K, V, S> {
    fn drop(&mut self) {
        for b in self.buckets.iter_mut() {
            let mut p = *b.get_mut();
            while !p.is_null() {
                // 안전: &mut self이므로 독점 접근이다.
                let n = unsafe { Box::from_raw(p) };
                p = n.next;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn random_vs_std() {
        let m = InsertOnlyMap::with_buckets(64);
        let mut s = HashMap::new();
        let mut r = Rng::new(57);
        for _ in 0..50_000 {
            let k = r.below(5_000);
            if r.below(2) == 0 {
                let v = r.next();
                let mine = m.insert(k, v).map(|x| *x).map_err(|x| *x);
                match s.get(&k) {
                    Some(&old) => assert_eq!(mine, Err(old)),
                    None => {
                        assert_eq!(mine, Ok(v));
                        s.insert(k, v);
                    }
                }
            } else {
                assert_eq!(m.get(&k), s.get(&k));
            }
        }
        assert_eq!(m.len(), s.len());
    }

    /// 같은 키를 여러 스레드가 다퉈도 승자는 정확히 하나다.
    #[test]
    fn one_winner_per_key() {
        let m = Arc::new(InsertOnlyMap::with_buckets(16));
        let hs: Vec<_> = (0..8u64)
            .map(|t| {
                let m = m.clone();
                thread::spawn(move || {
                    (0..2_000u64)
                        .filter(|&k| m.insert(k, t).is_ok())
                        .count()
                })
            })
            .collect();
        let wins: usize = hs.into_iter().map(|h| h.join().unwrap()).sum();
        assert_eq!(wins, 2_000);
        assert_eq!(m.len(), 2_000);
        for k in 0..2_000u64 {
            assert!(m.get(&k).is_some());
        }
    }
}
