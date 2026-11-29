//! 원자적 참조 계수 포인터 `MyArc<T>`와 약한 참조 `MyWeak<T>`.
//!
//! 표준 `Arc`와 같은 설계다. 강한 계수가 0이 되면 값을 떨어뜨리고,
//! 약한 계수(강한 참조 전체가 1로 셈)가 0이 되면 할당을 푼다.
use std::ops::Deref;
use std::ptr::NonNull;
use std::sync::atomic::{fence, AtomicUsize, Ordering::*};

struct Inner<T> {
    strong: AtomicUsize,
    weak: AtomicUsize,
    value: std::mem::ManuallyDrop<T>,
}

/// 계수 상한. 넘치면 프로세스를 멈춘다(계수 넘침은 해제 후 사용).
const MAX: usize = isize::MAX as usize;

pub struct MyArc<T> {
    p: NonNull<Inner<T>>,
}

pub struct MyWeak<T> {
    p: NonNull<Inner<T>>,
}

// 안전: 표준 Arc와 같은 조건. 여러 스레드가 &T를 나누므로 Sync,
// 마지막 소유자가 어느 스레드든 T를 떨어뜨리므로 Send가 필요하다.
unsafe impl<T: Send + Sync> Send for MyArc<T> {}
unsafe impl<T: Send + Sync> Sync for MyArc<T> {}
unsafe impl<T: Send + Sync> Send for MyWeak<T> {}
unsafe impl<T: Send + Sync> Sync for MyWeak<T> {}

impl<T> MyArc<T> {
    pub fn new(v: T) -> Self {
        let b = Box::new(Inner {
            strong: AtomicUsize::new(1),
            weak: AtomicUsize::new(1),
            value: std::mem::ManuallyDrop::new(v),
        });
        MyArc {
            p: NonNull::from(Box::leak(b)),
        }
    }

    fn inner(&self) -> &Inner<T> {
        // 안전: 강한 참조가 살아 있는 동안 할당은 살아 있다.
        unsafe { self.p.as_ref() }
    }

    pub fn strong_count(this: &Self) -> usize {
        this.inner().strong.load(Acquire)
    }

    pub fn downgrade(this: &Self) -> MyWeak<T> {
        let old = this.inner().weak.fetch_add(1, Relaxed);
        if old > MAX {
            std::process::abort();
        }
        MyWeak { p: this.p }
    }

    /// 유일한 소유자일 때만 가변 참조를 준다.
    pub fn get_mut(this: &mut Self) -> Option<&mut T> {
        let i = this.inner();
        if i.strong.load(Acquire) == 1 && i.weak.load(Acquire) == 1 {
            // 안전: 다른 강·약 참조가 없다.
            Some(unsafe { &mut this.p.as_mut().value })
        } else {
            None
        }
    }
}

impl<T> Clone for MyArc<T> {
    /// O(1). 새 참조는 기존 참조에서만 생기므로 Relaxed로 충분하다.
    fn clone(&self) -> Self {
        let old = self.inner().strong.fetch_add(1, Relaxed);
        if old > MAX {
            std::process::abort();
        }
        MyArc { p: self.p }
    }
}

impl<T> Deref for MyArc<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner().value
    }
}

impl<T> Drop for MyArc<T> {
    fn drop(&mut self) {
        // Release: 이 스레드의 모든 사용이 해제보다 앞서게 한다.
        if self.inner().strong.fetch_sub(1, Release) != 1 {
            return;
        }
        // Acquire: 다른 스레드들의 사용을 모두 본 뒤에 해제한다.
        fence(Acquire);
        // 안전: 강한 계수가 0이 되었다. 값은 한 번만 떨어진다.
        unsafe { std::mem::ManuallyDrop::drop(&mut self.p.as_mut().value) };
        // 강한 참조 전체가 갖고 있던 약한 계수 1을 돌려준다.
        drop(MyWeak { p: self.p });
    }
}

impl<T> MyWeak<T> {
    /// 값이 살아 있으면 강한 참조로 올린다. CAS 반복.
    pub fn upgrade(&self) -> Option<MyArc<T>> {
        // 안전: 약한 참조가 살아 있는 동안 할당은 살아 있다.
        let i = unsafe { self.p.as_ref() };
        let mut n = i.strong.load(Relaxed);
        loop {
            if n == 0 {
                return None; // 값은 이미 떨어졌다. 0에서 살리면 안 된다.
            }
            if n > MAX {
                std::process::abort();
            }
            match i.strong.compare_exchange_weak(n, n + 1, Acquire, Relaxed)
            {
                Ok(_) => return Some(MyArc { p: self.p }),
                Err(cur) => n = cur,
            }
        }
    }
}

impl<T> Drop for MyWeak<T> {
    fn drop(&mut self) {
        // 안전: 약한 계수를 들고 있으므로 할당은 살아 있다.
        let i = unsafe { self.p.as_ref() };
        if i.weak.fetch_sub(1, Release) == 1 {
            fence(Acquire);
            // 안전: 강·약 참조가 모두 사라졌다.
            drop(unsafe { Box::from_raw(self.p.as_ptr()) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::sync::Arc;
    use std::thread;

    struct D(Arc<AtomicUsize>);
    impl Drop for D {
        fn drop(&mut self) {
            self.0.fetch_add(1, SeqCst);
        }
    }

    /// 무작위 clone/drop/downgrade/upgrade를 표준 Arc와 비교한다.
    #[test]
    fn random_vs_std_arc() {
        let mut r = Rng::new(9);
        let (d1, d2) =
            (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let mut mine = vec![MyArc::new(D(d1.clone()))];
        let mut std_ = vec![Arc::new(D(d2.clone()))];
        let (mut wm, mut ws) = (Vec::new(), Vec::new());
        for _ in 0..20_000 {
            match r.below(4) {
                0 if !mine.is_empty() => {
                    let k = r.below(mine.len() as u64) as usize;
                    mine.push(mine[k].clone());
                    std_.push(std_[k].clone());
                }
                1 if !mine.is_empty() => {
                    let k = r.below(mine.len() as u64) as usize;
                    mine.swap_remove(k);
                    std_.swap_remove(k);
                }
                2 if !mine.is_empty() => {
                    wm.push(MyArc::downgrade(&mine[0]));
                    ws.push(Arc::downgrade(&std_[0]));
                }
                _ if !wm.is_empty() => {
                    let k = r.below(wm.len() as u64) as usize;
                    let (a, b) = (wm[k].upgrade(), ws[k].upgrade());
                    assert_eq!(a.is_some(), b.is_some());
                    if let (Some(a), Some(b)) = (a, b) {
                        mine.push(a);
                        std_.push(b);
                    }
                }
                _ => {}
            }
            if let (Some(a), Some(b)) = (mine.first(), std_.first()) {
                assert_eq!(MyArc::strong_count(a), Arc::strong_count(b));
            }
            assert_eq!(d1.load(SeqCst), d2.load(SeqCst));
        }
        drop((mine, std_, wm, ws));
        assert_eq!(d1.load(SeqCst), 1);
        assert_eq!(d2.load(SeqCst), 1);
    }

    #[test]
    fn get_mut_only_when_unique() {
        let mut a = MyArc::new(5);
        *MyArc::get_mut(&mut a).unwrap() += 1;
        let w = MyArc::downgrade(&a);
        assert!(MyArc::get_mut(&mut a).is_none());
        drop(w);
        let b = a.clone();
        assert!(MyArc::get_mut(&mut a).is_none());
        drop(b);
        assert_eq!(*a, 6);
    }

    #[test]
    fn threads_share_and_drop_once() {
        let d = Arc::new(AtomicUsize::new(0));
        let a = MyArc::new(D(d.clone()));
        let w = MyArc::downgrade(&a);
        let hs: Vec<_> = (0..8)
            .map(|_| {
                let a = a.clone();
                thread::spawn(move || {
                    let v: Vec<_> = (0..1000).map(|_| a.clone()).collect();
                    drop(v);
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        assert_eq!(MyArc::strong_count(&a), 1);
        drop(a);
        assert!(w.upgrade().is_none());
        assert_eq!(d.load(SeqCst), 1);
    }
}
