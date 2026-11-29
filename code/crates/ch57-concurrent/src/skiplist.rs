//! 삽입 전용 락프리 스킵 리스트(집합).
//!
//! 노드는 높이 h의 탑(tower)을 갖고, 0층부터 위로 한 층씩 CAS로
//! 잇는다. 0층에 이어진 순간이 "삽입 시점"(선형화 지점)이다. 위층은
//! 지름길일 뿐이라 늦게 이어져도 정확성은 0층이 책임진다. 지우기를
//! 넣으려면 해리스(Harris)식 표시 포인터와 메모리 회수가 필요하다.
use crate::Rng;
use std::cell::RefCell;
use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering::*};

const MAX_H: usize = 20;

struct Node<K> {
    key: Option<K>, // 머리 노드만 None
    next: Box<[AtomicPtr<Node<K>>]>,
}

impl<K> Node<K> {
    fn new(key: Option<K>, h: usize) -> *mut Self {
        let next =
            (0..h).map(|_| AtomicPtr::new(ptr::null_mut())).collect();
        Box::into_raw(Box::new(Node { key, next }))
    }
}

thread_local! {
    static RNG: RefCell<Rng> = RefCell::new(Rng::new(
        &RNG as *const _ as u64 ^ 0x9E37_79B9_7F4A_7C15,
    ));
}

/// 높이: 1/2 확률로 한 층씩 오른다. 기대 높이 2.
fn random_height() -> usize {
    let x = RNG.with(|r| r.borrow_mut().next());
    ((x.trailing_ones() as usize) + 1).min(MAX_H)
}

/// 기대 O(log n) 검색·삽입. 검색은 락도 CAS도 쓰지 않는다.
pub struct SkipSet<K> {
    head: *mut Node<K>,
    len: AtomicUsize,
}

// 안전: 노드는 삽입 뒤 키가 바뀌지 않고, 링크는 원자적으로 바뀐다.
unsafe impl<K: Send + Sync> Send for SkipSet<K> {}
unsafe impl<K: Send + Sync> Sync for SkipSet<K> {}

impl<K: Ord> SkipSet<K> {
    pub fn new() -> Self {
        SkipSet {
            head: Node::new(None, MAX_H),
            len: AtomicUsize::new(0),
        }
    }

    /// 층마다 key보다 작은 마지막 노드(pred)와 그다음(succ)을 구한다.
    fn find(
        &self,
        key: &K,
        preds: &mut [*mut Node<K>; MAX_H],
        succs: &mut [*mut Node<K>; MAX_H],
    ) -> bool {
        let mut x = self.head;
        for lv in (0..MAX_H).rev() {
            loop {
                // 안전: 노드는 집합이 살아 있는 동안 해제되지 않는다.
                let nx = unsafe { (&(*x).next)[lv].load(Acquire) };
                if nx.is_null() {
                    break;
                }
                let k = unsafe { (*nx).key.as_ref().unwrap() };
                if k < key {
                    x = nx;
                } else {
                    break;
                }
            }
            preds[lv] = x;
            succs[lv] = unsafe { (&(*x).next)[lv].load(Acquire) };
        }
        let s = succs[0];
        !s.is_null() && unsafe { (*s).key.as_ref() } == Some(key)
    }

    pub fn contains(&self, key: &K) -> bool {
        let mut p = [ptr::null_mut(); MAX_H];
        let mut s = [ptr::null_mut(); MAX_H];
        self.find(key, &mut p, &mut s)
    }

    /// 새 키면 넣고 `true`, 이미 있으면 `false`.
    pub fn insert(&self, key: K) -> bool {
        let mut preds = [ptr::null_mut(); MAX_H];
        let mut succs = [ptr::null_mut(); MAX_H];
        let h = random_height();
        let n = Node::new(Some(key), h);
        // 안전: n은 아직 이 스레드만 안다.
        let nk = unsafe { (*n).key.as_ref().unwrap() };
        // 0층: 여기서 성공하면 삽입이 확정된다.
        loop {
            if self.find(nk, &mut preds, &mut succs) {
                // 안전: n은 공개되지 않았다.
                drop(unsafe { Box::from_raw(n) });
                return false;
            }
            unsafe { (&(*n).next)[0].store(succs[0], Relaxed) };
            let p0 = unsafe { &(&(*preds[0]).next)[0] };
            if p0.compare_exchange(succs[0], n, AcqRel, Acquire).is_ok() {
                break;
            }
        }
        self.len.fetch_add(1, Relaxed);
        // 위층: 실패하면 그 층의 위치를 다시 찾아 재시도한다.
        for lv in 1..h {
            loop {
                unsafe { (&(*n).next)[lv].store(succs[lv], Relaxed) };
                let pl = unsafe { &(&(*preds[lv]).next)[lv] };
                if pl
                    .compare_exchange(succs[lv], n, AcqRel, Acquire)
                    .is_ok()
                {
                    break;
                }
                self.find(nk, &mut preds, &mut succs);
            }
        }
        true
    }

    pub fn len(&self) -> usize {
        self.len.load(Relaxed)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 0층을 따라 오름차순으로 키를 복제해 모은다. O(n).
    pub fn to_vec(&self) -> Vec<K>
    where
        K: Clone,
    {
        let mut out = Vec::new();
        let mut x = unsafe { (&(*self.head).next)[0].load(Acquire) };
        while !x.is_null() {
            unsafe {
                out.push((*x).key.clone().unwrap());
                x = (&(*x).next)[0].load(Acquire);
            }
        }
        out
    }
}

impl<K: Ord> Default for SkipSet<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K> Drop for SkipSet<K> {
    fn drop(&mut self) {
        let mut x = self.head;
        while !x.is_null() {
            // 안전: &mut self이므로 독점 접근. 0층에 모든 노드가 있다.
            let b = unsafe { Box::from_raw(x) };
            x = b.next[0].load(Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn random_vs_btreeset() {
        let s = SkipSet::new();
        let mut b = BTreeSet::new();
        let mut r = Rng::new(3);
        for _ in 0..30_000 {
            let k = r.below(10_000);
            if r.below(2) == 0 {
                assert_eq!(s.insert(k), b.insert(k));
            } else {
                assert_eq!(s.contains(&k), b.contains(&k));
            }
        }
        assert_eq!(s.to_vec(), b.into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn concurrent_inserts_sorted_unique() {
        let s = Arc::new(SkipSet::new());
        let hs: Vec<_> = (0..4u64)
            .map(|t| {
                let s = s.clone();
                thread::spawn(move || {
                    let mut wins = 0;
                    for i in 0..5_000u64 {
                        // 키 공간이 겹치게: 스레드끼리 다툰다.
                        if s.insert((i * 7 + t) % 12_000) {
                            wins += 1;
                        }
                    }
                    wins
                })
            })
            .collect();
        let wins: usize = hs.into_iter().map(|h| h.join().unwrap()).sum();
        let v = s.to_vec();
        assert_eq!(v.len(), wins);
        assert_eq!(s.len(), wins);
        assert!(v.windows(2).all(|w| w[0] < w[1]));
        let want: BTreeSet<u64> = (0..4u64)
            .flat_map(|t| (0..5_000u64).map(move |i| (i * 7 + t) % 12_000))
            .collect();
        assert_eq!(v, want.into_iter().collect::<Vec<_>>());
    }
}
