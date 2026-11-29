//! 티켓 락: 번호표를 뽑고 자기 차례를 기다리는 공정한 락.
use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU32, Ordering};

/// 선입선출로 공정한 스핀 락. 획득 O(대기자 수) 스핀.
pub struct TicketLock<T> {
    next: AtomicU32,
    serving: AtomicU32,
    data: UnsafeCell<T>,
}

// 안전 불변식: `data`에는 `serving`과 같은 번호표를 쥔 스레드
// 하나만 접근한다. 따라서 T가 Send이면 여러 스레드가 락을
// 공유해도 데이터 경합이 없다.
unsafe impl<T: Send> Sync for TicketLock<T> {}
unsafe impl<T: Send> Send for TicketLock<T> {}

/// 락을 쥐고 있다는 증거. 떨어뜨리면(drop) 풀린다.
pub struct TicketGuard<'a, T> {
    lock: &'a TicketLock<T>,
}

impl<T> TicketLock<T> {
    /// 새 락.
    pub const fn new(v: T) -> Self {
        Self {
            next: AtomicU32::new(0),
            serving: AtomicU32::new(0),
            data: UnsafeCell::new(v),
        }
    }
    /// 번호표를 뽑고 차례가 올 때까지 돈다.
    pub fn lock(&self) -> TicketGuard<'_, T> {
        // Relaxed: 번호표 발급은 순서만 필요하다.
        let my = self.next.fetch_add(1, Ordering::Relaxed);
        // Acquire: 앞 사람이 Release로 남긴 쓰기를 본다.
        while self.serving.load(Ordering::Acquire) != my {
            std::hint::spin_loop();
        }
        TicketGuard { lock: self }
    }
    /// 락을 소비하고 안의 값을 꺼낸다.
    pub fn into_inner(self) -> T {
        self.data.into_inner()
    }
}

impl<T> Deref for TicketGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // 안전: 가드가 살아 있는 동안 이 스레드만 접근한다.
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for TicketGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // 안전: 위와 같고, &mut self라 가드 안에서도 유일하다.
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for TicketGuard<'_, T> {
    fn drop(&mut self) {
        // Release: 임계 구역의 쓰기를 다음 사람에게 넘긴다.
        self.lock.serving.fetch_add(1, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn counts_exactly_under_contention() {
        let l = Arc::new(TicketLock::new(0u64));
        let hs: Vec<_> = (0..4)
            .map(|_| {
                let l = Arc::clone(&l);
                thread::spawn(move || {
                    for _ in 0..20_000 {
                        *l.lock() += 1;
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        let l = Arc::try_unwrap(l).ok().unwrap();
        assert_eq!(l.into_inner(), 80_000);
    }

    #[test]
    fn non_copy_payload() {
        let l = TicketLock::new(Vec::new());
        l.lock().push("가");
        l.lock().push("나");
        assert_eq!(*l.lock(), vec!["가", "나"]);
    }
}
