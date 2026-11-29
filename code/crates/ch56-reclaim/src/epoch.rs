//! 최소 에포크 기반 회수(EBR, epoch-based reclamation).
//!
//! 프레이저(2004)의 방식. 전역 에포크 E가 있고, 각 참가자는 공유
//! 자료에 손대기 전에 "나는 에포크 e에 있다"고 고정(pin)한다.
//! 에포크 e에 버린 쓰레기는 전역 에포크가 e+2가 되면 해제한다.
//! 그때는 e에 고정했던 참가자가 모두 빠져나갔기 때문이다.
use std::sync::atomic::{fence, AtomicUsize, Ordering::*};
use std::sync::Mutex;

type Deferred = Box<dyn FnOnce() + Send>;

/// 참가자 슬롯 값: 0이면 비활성, 아니면 (에포크 << 1) | 1.
const INACTIVE: usize = 0;

/// 쓰레기 수집기. 참가자 수는 생성 때 정한다.
pub struct Collector {
    epoch: AtomicUsize,
    slots: Box<[AtomicUsize]>,
    taken: Box<[AtomicUsize]>,
    bags: Mutex<[Vec<Deferred>; 3]>,
}

/// 수집기에 등록된 참가자. 스레드 하나가 하나씩 갖는다.
pub struct Handle<'c> {
    c: &'c Collector,
    i: usize,
}

/// 고정(pin) 상태를 나타내는 보호막. 살아 있는 동안 이 스레드가
/// 읽은 공유 노드는 해제되지 않는다.
pub struct Guard<'h> {
    h: &'h Handle<'h>,
    epoch: usize,
}

impl Collector {
    pub fn new(participants: usize) -> Self {
        let mk = |_| AtomicUsize::new(INACTIVE);
        Collector {
            epoch: AtomicUsize::new(0),
            slots: (0..participants).map(mk).collect(),
            taken: (0..participants).map(mk).collect(),
            bags: Mutex::new([Vec::new(), Vec::new(), Vec::new()]),
        }
    }

    /// 빈 참가자 자리를 얻는다. 자리가 없으면 `None`.
    pub fn register(&self) -> Option<Handle<'_>> {
        (0..self.taken.len())
            .find(|&i| {
                self.taken[i]
                    .compare_exchange(0, 1, Acquire, Relaxed)
                    .is_ok()
            })
            .map(|i| Handle { c: self, i })
    }

    /// 현재 전역 에포크.
    pub fn epoch(&self) -> usize {
        self.epoch.load(SeqCst)
    }

    /// 아직 해제를 기다리는 쓰레기 수.
    pub fn pending(&self) -> usize {
        self.bags.lock().unwrap().iter().map(Vec::len).sum()
    }

    /// 모든 활성 참가자가 현재 에포크에 있으면 에포크를 1 올리고,
    /// 두 에포크 전 쓰레기를 해제한다. 비용: 참가자 P명에 O(P) +
    /// 해제할 쓰레기 수.
    pub fn try_advance(&self) -> bool {
        let mut bags = self.bags.lock().unwrap();
        let e = self.epoch.load(SeqCst);
        for s in self.slots.iter() {
            let v = s.load(SeqCst);
            if v != INACTIVE && v >> 1 != e {
                return false; // 뒤처진 참가자가 있다.
            }
        }
        self.epoch.store(e + 1, SeqCst);
        // 모든 활성 참가자가 e에 있으므로 에포크 e-1에 버린 쓰레기,
        // 즉 (e+2) % 3 칸은 이제 아무도 볼 수 없다. 새 에포크 e+1의
        // 칸 (e+1) % 3은 지난 전진 때 이미 비웠다.
        let old = std::mem::take(&mut bags[(e + 2) % 3]);
        drop(bags);
        for f in old {
            f();
        }
        true
    }
}

impl Drop for Collector {
    fn drop(&mut self) {
        for bag in self.bags.get_mut().unwrap().iter_mut() {
            for f in bag.drain(..) {
                f();
            }
        }
    }
}

impl<'c> Handle<'c> {
    /// 현재 에포크에 고정한다. 중첩 고정은 지원하지 않는다.
    pub fn pin(&self) -> Guard<'_> {
        let slot = &self.c.slots[self.i];
        let mut e = self.c.epoch.load(SeqCst);
        loop {
            slot.store((e << 1) | 1, SeqCst);
            // 공지 뒤 전역 에포크를 다시 읽는다. 그사이 올라갔다면
            // 낡은 에포크로 고정한 셈이므로 다시 공지한다.
            fence(SeqCst);
            let now = self.c.epoch.load(SeqCst);
            if now == e {
                break;
            }
            e = now;
        }
        Guard { h: self, epoch: e }
    }
}

impl Drop for Handle<'_> {
    fn drop(&mut self) {
        self.c.slots[self.i].store(INACTIVE, Release);
        self.c.taken[self.i].store(0, Release);
    }
}

impl Guard<'_> {
    /// 이 보호막의 에포크.
    pub fn epoch(&self) -> usize {
        self.epoch
    }

    /// `f`를 안전해질 때까지 미룬다(보통 노드 해제).
    pub fn defer(&self, f: impl FnOnce() + Send + 'static) {
        let mut bags = self.h.c.bags.lock().unwrap();
        bags[self.epoch % 3].push(Box::new(f));
        let n: usize = bags.iter().map(Vec::len).sum();
        drop(bags);
        if n >= 64 {
            self.h.c.try_advance();
        }
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.h.c.slots[self.h.i].store(INACTIVE, Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    #[test]
    fn pinned_reader_blocks_two_advances() {
        let c = Collector::new(2);
        let (a, b) = (c.register().unwrap(), c.register().unwrap());
        assert!(c.register().is_none());
        let freed = Arc::new(AtomicBool::new(false));
        let g = a.pin(); // a는 에포크 0에 머문다.
        {
            let gb = b.pin();
            let f = freed.clone();
            gb.defer(move || f.store(true, SeqCst));
        }
        assert!(c.try_advance()); // 0 -> 1: 모두 0에 있었다.
        assert!(!c.try_advance()); // a가 0에 있어 1 -> 2 불가.
        assert!(!freed.load(SeqCst));
        drop(g);
        assert!(c.try_advance()); // 1 -> 2: 에포크 0의 쓰레기 해제.
        assert!(freed.load(SeqCst));
        assert_eq!(c.pending(), 0);
    }

    #[test]
    fn collector_drop_runs_everything() {
        let n = Arc::new(AtomicUsize::new(0));
        {
            let c = Collector::new(1);
            let h = c.register().unwrap();
            let g = h.pin();
            for _ in 0..10 {
                let n = n.clone();
                g.defer(move || {
                    n.fetch_add(1, SeqCst);
                });
            }
        }
        assert_eq!(n.load(SeqCst), 10);
    }
}
