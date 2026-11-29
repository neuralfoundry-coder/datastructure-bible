//! 해저드 포인터(hazard pointer)로 메모리를 회수하는 트라이버 스택.
//!
//! 마이클(2004)의 방식을 교육용으로 줄였다. 각 스레드는 지금 읽고
//! 있는 노드 주소를 공용 슬롯에 "공지"하고, 노드를 떼어 낸 스레드는
//! 바로 해제하지 않고 은퇴 목록(retired list)에 넣는다. 은퇴 목록이
//! 문턱을 넘으면 모든 슬롯을 훑어, 아무도 공지하지 않은 노드만
//! 해제한다.
use std::mem::ManuallyDrop;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering::*};
use std::sync::Mutex;

/// 해저드 슬롯 하나. `owned`는 어느 스레드가 이 슬롯을 쓰는지 표시.
struct Slot {
    owned: AtomicBool,
    ptr: AtomicPtr<u8>,
}

/// 해저드 슬롯 묶음과 은퇴 목록.
pub struct Domain {
    slots: Box<[Slot]>,
    retired: Mutex<Vec<Retired>>,
    threshold: usize,
}

struct Retired {
    ptr: *mut u8,
    free: unsafe fn(*mut u8),
}

// 안전: Retired의 포인터는 은퇴한 뒤 어떤 스레드도 새로 얻을 수
// 없는 노드를 가리키며, 해제 함수는 아무 스레드에서나 불러도 된다.
unsafe impl Send for Retired {}

/// 슬롯을 빌린 동안만 살아 있는 손잡이. 놓으면 슬롯을 반납한다.
pub struct Hazard<'d> {
    slot: &'d Slot,
}

impl Hazard<'_> {
    /// `src`를 읽어 공지하고, 공지 뒤에도 값이 그대로인지 검증한다.
    /// 반환된 포인터는 이 손잡이가 다른 값을 공지하거나 놓일 때까지
    /// 해제되지 않는다.
    pub fn protect<T>(&self, src: &AtomicPtr<T>) -> *mut T {
        let mut p = src.load(Acquire);
        loop {
            self.slot.ptr.store(p as *mut u8, SeqCst);
            // 공지와 재확인 사이에 SeqCst가 필요하다: 회수자가 슬롯을
            // 훑는 시점과 전순서를 이뤄야 한다.
            let q = src.load(SeqCst);
            if q == p {
                return p;
            }
            p = q;
        }
    }

    /// 공지를 지운다.
    pub fn clear(&self) {
        self.slot.ptr.store(ptr::null_mut(), Release);
    }
}

impl Drop for Hazard<'_> {
    fn drop(&mut self) {
        self.clear();
        self.slot.owned.store(false, Release);
    }
}

impl Domain {
    /// 슬롯 `n`개, 은퇴 문턱 `threshold`인 도메인.
    pub fn new(n: usize, threshold: usize) -> Self {
        let slots = (0..n)
            .map(|_| Slot {
                owned: AtomicBool::new(false),
                ptr: AtomicPtr::new(ptr::null_mut()),
            })
            .collect();
        Domain {
            slots,
            retired: Mutex::new(Vec::new()),
            threshold,
        }
    }

    /// 빈 슬롯을 하나 빌린다. 모두 쓰는 중이면 돌며 기다린다.
    pub fn acquire(&self) -> Hazard<'_> {
        loop {
            for s in self.slots.iter() {
                if s.owned
                    .compare_exchange(false, true, Acquire, Relaxed)
                    .is_ok()
                {
                    return Hazard { slot: s };
                }
            }
            std::hint::spin_loop();
        }
    }

    /// 노드를 은퇴시킨다. 문턱을 넘으면 회수를 시도한다.
    ///
    /// # Safety
    /// `p`는 이미 공유 구조에서 떼어 내 새 스레드가 얻을 수 없어야
    /// 하고, `free(p)`는 정확히 한 번만 불려도 안전해야 한다.
    pub unsafe fn retire(&self, p: *mut u8, free: unsafe fn(*mut u8)) {
        let mut r = self.retired.lock().unwrap();
        r.push(Retired { ptr: p, free });
        if r.len() >= self.threshold {
            self.scan(&mut r);
        }
    }

    /// 공지된 주소 집합을 모은 뒤, 공지되지 않은 은퇴 노드를 해제.
    /// 비용: 슬롯 H개, 은퇴 R개일 때 O(R log H + H log H).
    fn scan(&self, r: &mut Vec<Retired>) {
        let mut hp: Vec<*mut u8> =
            self.slots.iter().map(|s| s.ptr.load(SeqCst)).collect();
        hp.sort_unstable();
        r.retain(|x| {
            if hp.binary_search(&x.ptr).is_ok() {
                true // 누군가 보고 있다: 다음 기회로 미룬다.
            } else {
                // 안전: retire의 계약에 따라 아무도 새로 얻을 수 없고,
                // 공지도 없으므로 지금 읽는 스레드도 없다.
                unsafe { (x.free)(x.ptr) };
                false
            }
        });
    }

    /// 지금 은퇴 목록에 남은 노드 수.
    pub fn pending(&self) -> usize {
        self.retired.lock().unwrap().len()
    }
}

impl Drop for Domain {
    fn drop(&mut self) {
        // &mut self이므로 이제 아무 스레드도 공지하지 않는다.
        for x in self.retired.get_mut().unwrap().drain(..) {
            // 안전: 도메인과 함께 모든 손잡이가 사라졌다.
            unsafe { (x.free)(x.ptr) };
        }
    }
}

struct Node<T> {
    value: ManuallyDrop<T>,
    next: *mut Node<T>,
}

/// 노드 메모리만 풀고 값은 떨어뜨리지 않는다(값은 pop이 가져갔다).
unsafe fn free_node<T>(p: *mut u8) {
    drop(Box::from_raw(p as *mut Node<T>));
}

/// 해저드 포인터로 보호되는 제네릭 트라이버 스택.
///
/// push, pop 모두 경합이 없으면 O(1). 해제는 은퇴 문턱마다 한 번
/// 일괄로 이뤄져, 은퇴 노드 수는 O(H + 문턱)으로 제한된다.
pub struct HpStack<T> {
    head: AtomicPtr<Node<T>>,
    domain: Domain,
}

// 안전: 값 T는 push한 스레드에서 pop한 스레드로 옮겨 갈 뿐이다.
unsafe impl<T: Send> Send for HpStack<T> {}
unsafe impl<T: Send> Sync for HpStack<T> {}

impl<T> HpStack<T> {
    /// 동시에 최대 `threads`개 스레드가 pop하는 스택.
    pub fn new(threads: usize) -> Self {
        HpStack {
            head: AtomicPtr::new(ptr::null_mut()),
            domain: Domain::new(threads, 2 * threads + 8),
        }
    }

    pub fn push(&self, v: T) {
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

    pub fn pop(&self) -> Option<T> {
        let hz = self.domain.acquire();
        loop {
            let h = hz.protect(&self.head);
            if h.is_null() {
                return None;
            }
            // 안전: h는 공지·검증되었으므로 해제되지 않았다.
            let next = unsafe { (*h).next };
            if self.head.compare_exchange(h, next, AcqRel, Acquire).is_ok()
            {
                hz.clear();
                // 안전: CAS에 이긴 스레드만 값을 꺼낸다(한 번뿐).
                let v = unsafe { ptr::read(&*(*h).value) };
                // 안전: h는 더 이상 head에서 닿지 않는다.
                unsafe { self.domain.retire(h as *mut u8, free_node::<T>) };
                return Some(v);
            }
        }
    }

    /// 은퇴했지만 아직 해제되지 않은 노드 수.
    pub fn pending(&self) -> usize {
        self.domain.pending()
    }
}

impl<T> Drop for HpStack<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn random_vs_vec() {
        let mut r = Rng::new(7);
        let s = HpStack::new(1);
        let mut v = Vec::new();
        for _ in 0..50_000 {
            if r.below(3) > 0 {
                let x = r.next();
                s.push(x);
                v.push(x);
            } else {
                assert_eq!(s.pop(), v.pop());
            }
            assert!(s.pending() < 2 + 8);
        }
    }

    struct Counted(Arc<AtomicUsize>);
    impl Drop for Counted {
        fn drop(&mut self) {
            self.0.fetch_add(1, Relaxed);
        }
    }

    /// 값은 정확히 한 번씩 떨어진다(누수도 이중 해제도 없다).
    #[test]
    fn drops_exactly_once() {
        let d = Arc::new(AtomicUsize::new(0));
        {
            let s = Arc::new(HpStack::new(4));
            let hs: Vec<_> = (0..4)
                .map(|_| {
                    let (s, d) = (s.clone(), d.clone());
                    thread::spawn(move || {
                        for i in 0..10_000 {
                            s.push(Counted(d.clone()));
                            if i % 3 != 0 {
                                drop(s.pop());
                            }
                        }
                    })
                })
                .collect();
            for h in hs {
                h.join().unwrap();
            }
        }
        assert_eq!(d.load(Relaxed), 40_000);
    }

    #[test]
    fn concurrent_sum() {
        let s = Arc::new(HpStack::new(8));
        let hs: Vec<_> = (0..8u64)
            .map(|t| {
                let s = s.clone();
                thread::spawn(move || {
                    let mut sum = 0u64;
                    for i in 0..5_000u64 {
                        s.push(t * 5_000 + i);
                        if let Some(x) = s.pop() {
                            sum += x;
                        }
                    }
                    sum
                })
            })
            .collect();
        let mut total: u64 =
            hs.into_iter().map(|h| h.join().unwrap()).sum();
        while let Some(x) = s.pop() {
            total += x;
        }
        let n = 40_000u64;
        assert_eq!(total, n * (n - 1) / 2);
    }
}
