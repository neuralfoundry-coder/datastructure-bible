//! 에포크 기반 회수로 노드를 해제하는 트라이버 스택.
use crate::epoch::Guard;
use std::mem::ManuallyDrop;
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering::*};

struct Node<T> {
    value: ManuallyDrop<T>,
    next: *mut Node<T>,
}

/// 원시 포인터를 다른 스레드의 지연 해제 함수로 넘기기 위한 포장.
struct SendPtr<T>(*mut Node<T>);
// 안전: 지연 함수가 불릴 때는 이 노드를 보는 스레드가 없다.
unsafe impl<T> Send for SendPtr<T> {}

/// EBR로 보호되는 락프리 스택. push·pop은 경합이 없으면 O(1).
pub struct EpochStack<T> {
    head: AtomicPtr<Node<T>>,
}

// 안전: 값은 push한 스레드에서 pop한 스레드로 옮겨 갈 뿐이다.
unsafe impl<T: Send> Send for EpochStack<T> {}
unsafe impl<T: Send> Sync for EpochStack<T> {}

impl<T: Send + 'static> EpochStack<T> {
    pub fn new() -> Self {
        EpochStack {
            head: AtomicPtr::new(ptr::null_mut()),
        }
    }

    pub fn push(&self, v: T, _g: &Guard) {
        let n = Box::into_raw(Box::new(Node {
            value: ManuallyDrop::new(v),
            next: ptr::null_mut(),
        }));
        let mut h = self.head.load(Relaxed);
        loop {
            // 안전: n은 아직 이 스레드만 안다.
            unsafe { (*n).next = h };
            match self.head.compare_exchange_weak(h, n, Release, Relaxed) {
                Ok(_) => return,
                Err(cur) => h = cur,
            }
        }
    }

    /// 고정된 동안 읽은 노드는 해제되지 않으므로 `(*h).next`가 안전.
    pub fn pop(&self, g: &Guard) -> Option<T> {
        let mut h = self.head.load(Acquire);
        loop {
            if h.is_null() {
                return None;
            }
            // 안전: g가 살아 있는 동안 h는 해제되지 않는다.
            let next = unsafe { (*h).next };
            match self.head.compare_exchange(h, next, AcqRel, Acquire) {
                Ok(_) => {
                    // 안전: CAS 승자만 값을 한 번 꺼낸다.
                    let v = unsafe { ptr::read(&*(*h).value) };
                    let p = SendPtr(h);
                    g.defer(move || {
                        let p = p;
                        // 안전: 두 에포크가 지나 아무도 보지 않는다.
                        drop(unsafe { Box::from_raw(p.0) });
                    });
                    return Some(v);
                }
                Err(cur) => h = cur,
            }
        }
    }
}

impl<T: Send + 'static> Default for EpochStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for EpochStack<T> {
    fn drop(&mut self) {
        let mut h = *self.head.get_mut();
        while !h.is_null() {
            // 안전: &mut self이므로 독점 접근이다.
            let mut b = unsafe { Box::from_raw(h) };
            unsafe { ManuallyDrop::drop(&mut b.value) };
            h = b.next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::Collector;
    use crate::Rng;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn random_vs_vec() {
        let c = Collector::new(1);
        let h = c.register().unwrap();
        let s = EpochStack::new();
        let mut v = Vec::new();
        let mut r = Rng::new(56);
        for _ in 0..50_000 {
            let g = h.pin();
            if r.below(2) == 0 {
                let x = r.next();
                s.push(x, &g);
                v.push(x);
            } else {
                assert_eq!(s.pop(&g), v.pop());
            }
        }
        drop(h);
        assert!(c.pending() < 200);
    }

    struct Counted(Arc<AtomicUsize>);
    impl Drop for Counted {
        fn drop(&mut self) {
            self.0.fetch_add(1, SeqCst);
        }
    }

    #[test]
    fn concurrent_drops_exactly_once() {
        let d = Arc::new(AtomicUsize::new(0));
        {
            let c = Arc::new(Collector::new(4));
            let s = Arc::new(EpochStack::new());
            let hs: Vec<_> = (0..4)
                .map(|_| {
                    let (c, s, d) = (c.clone(), s.clone(), d.clone());
                    thread::spawn(move || {
                        let h = c.register().unwrap();
                        for i in 0..10_000 {
                            let g = h.pin();
                            s.push(Counted(d.clone()), &g);
                            if i % 4 != 0 {
                                drop(s.pop(&g));
                            }
                        }
                    })
                })
                .collect();
            for h in hs {
                h.join().unwrap();
            }
        }
        assert_eq!(d.load(SeqCst), 40_000);
    }
}
