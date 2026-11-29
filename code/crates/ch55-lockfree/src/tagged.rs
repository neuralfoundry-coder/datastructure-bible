//! 꼬리표 붙은 인덱스(tagged index)로 만든 락프리 스택과 큐.
//!
//! 노드는 고정 크기 아레나에 있고 절대 해제되지 않는다. 대신
//! 자유 목록(free list)으로 재활용한다. 재활용이 ABA를 부르므로
//! 64비트 워드의 위 32비트에 꼬리표, 아래 32비트에 인덱스를 담고
//! CAS가 성공할 때마다 꼬리표를 1 올린다.
use std::sync::atomic::{AtomicU64, Ordering::*};

const NIL: u32 = u32::MAX;

/// (꼬리표, 인덱스)를 한 워드로 묶는다.
#[inline]
fn pack(tag: u32, idx: u32) -> u64 {
    ((tag as u64) << 32) | idx as u64
}

#[inline]
fn idx(w: u64) -> u32 {
    w as u32
}

#[inline]
fn tag(w: u64) -> u32 {
    (w >> 32) as u32
}

struct Node {
    value: AtomicU64,
    /// 스택·큐 안에서의 다음 노드.
    next: AtomicU64,
    /// 자유 목록 안에서의 다음 노드.
    free_next: AtomicU64,
}

/// 노드 아레나와 락프리 자유 목록(그 자체가 트라이버 스택).
struct Arena {
    nodes: Box<[Node]>,
    free: AtomicU64,
}

impl Arena {
    fn new(cap: usize) -> Self {
        assert!(cap < NIL as usize);
        let nodes: Box<[Node]> = (0..cap)
            .map(|i| {
                let nx = if i + 1 < cap { (i + 1) as u32 } else { NIL };
                Node {
                    value: AtomicU64::new(0),
                    next: AtomicU64::new(pack(0, NIL)),
                    free_next: AtomicU64::new(pack(0, nx)),
                }
            })
            .collect();
        let first = if cap > 0 { 0 } else { NIL };
        Arena {
            nodes,
            free: AtomicU64::new(pack(0, first)),
        }
    }

    fn node(&self, i: u32) -> &Node {
        &self.nodes[i as usize]
    }

    /// 자유 목록에서 노드 하나를 꺼낸다. 비었으면 `None`.
    fn alloc(&self) -> Option<u32> {
        let mut top = self.free.load(Acquire);
        loop {
            if idx(top) == NIL {
                return None;
            }
            // 다른 스레드가 먼저 꺼냈다면 쓰레기 값일 수 있지만,
            // 그 경우 꼬리표가 바뀌어 아래 CAS가 실패한다.
            let nx = self.node(idx(top)).free_next.load(Relaxed);
            let new = pack(tag(top).wrapping_add(1), idx(nx));
            match self.free.compare_exchange_weak(top, new, AcqRel, Acquire)
            {
                Ok(_) => return Some(idx(top)),
                Err(cur) => top = cur,
            }
        }
    }

    /// 노드를 자유 목록에 돌려준다.
    fn release(&self, i: u32) {
        let mut top = self.free.load(Relaxed);
        loop {
            self.node(i).free_next.store(top, Relaxed);
            let new = pack(tag(top).wrapping_add(1), i);
            match self
                .free
                .compare_exchange_weak(top, new, Release, Relaxed)
            {
                Ok(_) => return,
                Err(cur) => top = cur,
            }
        }
    }
}

/// 트라이버(Treiber) 락프리 스택. 용량은 고정이다.
///
/// `push`, `pop` 모두 경합이 없으면 CAS 한두 번, 즉 O(1)이다.
/// 락프리: 어떤 스레드가 멈춰도 다른 스레드는 진행한다.
pub struct TaggedStack {
    arena: Arena,
    head: AtomicU64,
}

impl TaggedStack {
    /// 최대 `cap`개를 담는 스택을 만든다.
    pub fn with_capacity(cap: usize) -> Self {
        TaggedStack {
            arena: Arena::new(cap),
            head: AtomicU64::new(pack(0, NIL)),
        }
    }

    /// 값을 넣는다. 아레나가 가득 차면 `Err(v)`.
    pub fn push(&self, v: u64) -> Result<(), u64> {
        let n = self.arena.alloc().ok_or(v)?;
        self.arena.node(n).value.store(v, Relaxed);
        let mut h = self.head.load(Relaxed);
        loop {
            self.arena.node(n).next.store(h, Relaxed);
            let new = pack(tag(h).wrapping_add(1), n);
            match self.head.compare_exchange_weak(h, new, Release, Relaxed)
            {
                Ok(_) => return Ok(()),
                Err(cur) => h = cur,
            }
        }
    }

    /// 맨 위 값을 꺼낸다. 비었으면 `None`.
    pub fn pop(&self) -> Option<u64> {
        let mut h = self.head.load(Acquire);
        loop {
            if idx(h) == NIL {
                return None;
            }
            let node = self.arena.node(idx(h));
            let nx = node.next.load(Relaxed);
            let v = node.value.load(Relaxed);
            let new = pack(tag(h).wrapping_add(1), idx(nx));
            match self.head.compare_exchange_weak(h, new, AcqRel, Acquire) {
                Ok(_) => {
                    self.arena.release(idx(h));
                    return Some(v);
                }
                Err(cur) => h = cur,
            }
        }
    }
}

/// 마이클–스콧(Michael–Scott) 락프리 큐. 용량은 고정이다.
///
/// 더미(sentinel) 노드 하나를 항상 두고, `head`는 더미를,
/// `tail`은 마지막 노드나 그 바로 앞을 가리킨다.
/// `enqueue`, `dequeue` 모두 경합이 없으면 O(1)이다.
pub struct MsQueue {
    arena: Arena,
    head: AtomicU64,
    tail: AtomicU64,
}

impl MsQueue {
    /// 최대 `cap`개를 담는 큐를 만든다(더미용 노드 1개 추가).
    pub fn with_capacity(cap: usize) -> Self {
        let arena = Arena::new(cap + 1);
        let dummy = arena.alloc().expect("더미 노드");
        let w = pack(0, dummy);
        MsQueue {
            arena,
            head: AtomicU64::new(w),
            tail: AtomicU64::new(w),
        }
    }

    /// 꼬리에 값을 넣는다. 가득 차면 `Err(v)`.
    pub fn enqueue(&self, v: u64) -> Result<(), u64> {
        let n = self.arena.alloc().ok_or(v)?;
        let node = self.arena.node(n);
        node.value.store(v, Relaxed);
        let old = node.next.load(Relaxed);
        node.next
            .store(pack(tag(old).wrapping_add(1), NIL), Relaxed);
        loop {
            let t = self.tail.load(Acquire);
            let tn = self.arena.node(idx(t));
            let next = tn.next.load(Acquire);
            if t != self.tail.load(Acquire) {
                continue; // tail이 그사이 바뀌었다. 다시 읽는다.
            }
            if idx(next) == NIL {
                // (1) 마지막 노드의 next에 새 노드를 단다.
                let linked = pack(tag(next).wrapping_add(1), n);
                if tn
                    .next
                    .compare_exchange(next, linked, Release, Relaxed)
                    .is_ok()
                {
                    // (2) tail을 새 노드로 민다. 실패해도 괜찮다.
                    let nt = pack(tag(t).wrapping_add(1), n);
                    let _ =
                        self.tail.compare_exchange(t, nt, Release, Relaxed);
                    return Ok(());
                }
            } else {
                // tail이 뒤처졌다. 남을 도와 앞으로 민다(helping).
                let nt = pack(tag(t).wrapping_add(1), idx(next));
                let _ = self.tail.compare_exchange(t, nt, Release, Relaxed);
            }
        }
    }

    /// 머리에서 값을 꺼낸다. 비었으면 `None`.
    pub fn dequeue(&self) -> Option<u64> {
        loop {
            let h = self.head.load(Acquire);
            let t = self.tail.load(Acquire);
            let next = self.arena.node(idx(h)).next.load(Acquire);
            if h != self.head.load(Acquire) {
                continue;
            }
            if idx(h) == idx(t) {
                if idx(next) == NIL {
                    return None; // 더미만 남았다: 빈 큐.
                }
                let nt = pack(tag(t).wrapping_add(1), idx(next));
                let _ = self.tail.compare_exchange(t, nt, Release, Relaxed);
            } else {
                // CAS 전에 값을 읽어야 한다. CAS 후에는 다른 스레드가
                // 이 노드를 꺼내 재활용할 수 있다.
                let v = self.arena.node(idx(next)).value.load(Relaxed);
                let nh = pack(tag(h).wrapping_add(1), idx(next));
                if self
                    .head
                    .compare_exchange(h, nh, AcqRel, Relaxed)
                    .is_ok()
                {
                    // 옛 더미를 돌려주고, next가 새 더미가 된다.
                    self.arena.release(idx(h));
                    return Some(v);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::VecDeque;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn empty_and_full() {
        let s = TaggedStack::with_capacity(2);
        assert_eq!(s.pop(), None);
        assert!(s.push(1).is_ok() && s.push(2).is_ok());
        assert_eq!(s.push(3), Err(3));
        assert_eq!(s.pop(), Some(2));
        let q = MsQueue::with_capacity(1);
        assert_eq!(q.dequeue(), None);
        assert!(q.enqueue(7).is_ok());
        assert_eq!(q.enqueue(8), Err(8));
        assert_eq!(q.dequeue(), Some(7));
        assert_eq!(q.dequeue(), None);
        let z = TaggedStack::with_capacity(0);
        assert_eq!(z.push(1), Err(1));
    }

    #[test]
    fn random_vs_std() {
        let mut r = Rng::new(55);
        let s = TaggedStack::with_capacity(64);
        let q = MsQueue::with_capacity(64);
        let (mut vs, mut vq) = (Vec::new(), VecDeque::new());
        for _ in 0..100_000 {
            let x = r.next();
            if r.below(2) == 0 {
                let ok = vs.len() < 64;
                assert_eq!(s.push(x).is_ok(), ok);
                if ok {
                    vs.push(x);
                }
                let ok = vq.len() < 64;
                assert_eq!(q.enqueue(x).is_ok(), ok);
                if ok {
                    vq.push_back(x);
                }
            } else {
                assert_eq!(s.pop(), vs.pop());
                assert_eq!(q.dequeue(), vq.pop_front());
            }
        }
    }

    /// 여러 스레드가 넣고 빼도 값이 사라지거나 두 번 나오지 않는다.
    #[test]
    fn concurrent_conservation() {
        const T: u64 = 4;
        const N: u64 = 20_000;
        let s = Arc::new(TaggedStack::with_capacity(1024));
        let q = Arc::new(MsQueue::with_capacity(1024));
        let hs: Vec<_> = (0..T)
            .map(|t| {
                let (s, q) = (s.clone(), q.clone());
                thread::spawn(move || {
                    let mut got = Vec::new();
                    for i in 0..N {
                        let v = t * N + i;
                        while s.push(v).is_err() {}
                        while q.enqueue(v).is_err() {}
                        if let Some(x) = s.pop() {
                            got.push(x);
                        }
                        if let Some(x) = q.dequeue() {
                            got.push(x);
                        }
                    }
                    got
                })
            })
            .collect();
        let mut all: Vec<u64> =
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect();
        while let Some(x) = s.pop() {
            all.push(x);
        }
        while let Some(x) = q.dequeue() {
            all.push(x);
        }
        all.sort_unstable();
        let mut want: Vec<u64> = (0..T * N).flat_map(|v| [v, v]).collect();
        want.sort_unstable();
        assert_eq!(all, want);
    }

    /// 한 생산자·한 소비자에서 큐는 FIFO 순서를 지킨다.
    #[test]
    fn spsc_fifo_order() {
        let q = Arc::new(MsQueue::with_capacity(256));
        let p = q.clone();
        let h = thread::spawn(move || {
            for i in 0..50_000u64 {
                while p.enqueue(i).is_err() {}
            }
        });
        let mut expect = 0;
        while expect < 50_000 {
            if let Some(x) = q.dequeue() {
                assert_eq!(x, expect);
                expect += 1;
            }
        }
        h.join().unwrap();
    }
}
