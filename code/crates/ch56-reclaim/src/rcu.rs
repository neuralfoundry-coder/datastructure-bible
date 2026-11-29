//! 읽기–복사–갱신(RCU, read-copy-update) 셀.
//!
//! 읽는 쪽은 고정한 뒤 포인터 하나를 읽고 그대로 따라간다. 락도,
//! 쓰기도, 계수 증가도 없다. 쓰는 쪽은 새 사본을 만들어 포인터를
//! 원자적으로 바꾸고, 옛 사본은 유예 기간(grace period)이 지난 뒤
//! 해제한다. 여기서는 유예 기간을 에포크 두 번 전진으로 구현한다.
use crate::epoch::Guard;
use std::sync::atomic::{AtomicPtr, Ordering::*};
use std::sync::Mutex;

struct SendBox<T>(*mut T);
// 안전: 지연 해제 시점에는 아무 독자도 이 값을 보지 않는다.
unsafe impl<T: Send> Send for SendBox<T> {}

/// 많이 읽고 가끔 쓰는 값을 담는 RCU 셀.
pub struct RcuCell<T> {
    ptr: AtomicPtr<T>,
    writer: Mutex<()>,
}

// 안전: 여러 스레드가 &T를 함께 읽으므로 T: Sync, 옛 값을 다른
// 스레드에서 해제하므로 T: Send가 필요하다.
unsafe impl<T: Send + Sync> Sync for RcuCell<T> {}
unsafe impl<T: Send> Send for RcuCell<T> {}

impl<T: Send + Sync + 'static> RcuCell<T> {
    pub fn new(v: T) -> Self {
        RcuCell {
            ptr: AtomicPtr::new(Box::into_raw(Box::new(v))),
            writer: Mutex::new(()),
        }
    }

    /// 읽기: O(1), 대기 없음(wait-free). 반환된 참조는 보호막보다
    /// 오래 살 수 없다.
    pub fn read<'g>(&self, _g: &'g Guard) -> &'g T {
        // 안전: 포인터는 null이 아니고, 보호막이 사는 동안 해제되지
        // 않는다(해제는 두 에포크 뒤로 미뤄진다).
        unsafe { &*self.ptr.load(Acquire) }
    }

    /// 갱신: 현재 값으로 새 값을 계산해 갈아 끼운다. 쓰는 쪽끼리는
    /// 뮤텍스로 직렬화한다(RCU는 독자–저자 동기화만 없앤다).
    pub fn update(&self, g: &Guard, f: impl FnOnce(&T) -> T) {
        let _w = self.writer.lock().unwrap();
        let old = self.ptr.load(Acquire);
        // 안전: 저자 락을 잡았으므로 old는 아직 살아 있는 현재 값.
        let new = Box::into_raw(Box::new(f(unsafe { &*old })));
        self.ptr.store(new, Release);
        let b = SendBox(old);
        g.defer(move || {
            let b = b;
            // 안전: 유예 기간이 지나 old를 보는 독자가 없다.
            drop(unsafe { Box::from_raw(b.0) });
        });
    }
}

impl<T> Drop for RcuCell<T> {
    fn drop(&mut self) {
        // 안전: &mut self이므로 독자가 없다.
        drop(unsafe { Box::from_raw(*self.ptr.get_mut()) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::Collector;
    use std::sync::Arc;
    use std::thread;

    /// 독자는 언제나 (a, b)가 a + b = 1000인 일관된 사본만 본다.
    #[test]
    fn readers_see_consistent_snapshots() {
        let c = Arc::new(Collector::new(5));
        let cell = Arc::new(RcuCell::new((1000u64, 0u64)));
        let readers: Vec<_> = (0..4)
            .map(|_| {
                let (c, cell) = (c.clone(), cell.clone());
                thread::spawn(move || {
                    let h = c.register().unwrap();
                    let mut last = 0;
                    for _ in 0..20_000 {
                        let g = h.pin();
                        let &(a, b) = cell.read(&g);
                        assert_eq!(a + b, 1000);
                        assert!(b >= last, "갱신은 되돌아가지 않는다");
                        last = b;
                    }
                })
            })
            .collect();
        let h = c.register().unwrap();
        for _ in 0..1000 {
            let g = h.pin();
            cell.update(&g, |&(a, b)| (a - 1, b + 1));
        }
        for r in readers {
            r.join().unwrap();
        }
        let g = h.pin();
        assert_eq!(*cell.read(&g), (0, 1000));
    }
}
