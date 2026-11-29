//! 고정 용량 체이스–레브(Chase–Lev) 작업 훔치기 덱.
//!
//! 주인(owner) 스레드 하나만 바닥(bottom)에서 push·pop하고, 여러
//! 도둑(thief)은 꼭대기(top)에서 steal한다. 메모리 순서는 Lê 외
//! (PPoPP 2013)의 C11 버전을 따른다. 칸은 `AtomicU64`라 데이터
//! 경쟁이 없다. 크기가 자라는 버전은 옛 버퍼 회수가 필요하다(56장).
use std::sync::atomic::{fence, AtomicI64, AtomicU64, Ordering::*};
use std::sync::Arc;

struct Inner {
    top: AtomicI64,
    bottom: AtomicI64,
    buf: Box<[AtomicU64]>,
}

impl Inner {
    fn cell(&self, i: i64) -> &AtomicU64 {
        &self.buf[(i as usize) & (self.buf.len() - 1)]
    }
}

/// 주인 쪽 손잡이. 복제할 수 없어 주인은 언제나 하나다.
pub struct Worker {
    q: Arc<Inner>,
}

/// 도둑 쪽 손잡이. 얼마든지 복제해 나눠 줄 수 있다.
#[derive(Clone)]
pub struct Stealer {
    q: Arc<Inner>,
}

/// steal의 결과. `Retry`는 다른 도둑이나 주인과 경합해 졌다는 뜻.
#[derive(Debug, PartialEq, Eq)]
pub enum Steal {
    Empty,
    Success(u64),
    Retry,
}

/// 용량 `cap`(2의 거듭제곱으로 올림)인 덱을 만든다.
pub fn deque(cap: usize) -> (Worker, Stealer) {
    let cap = cap.max(2).next_power_of_two();
    let q = Arc::new(Inner {
        top: AtomicI64::new(0),
        bottom: AtomicI64::new(0),
        buf: (0..cap).map(|_| AtomicU64::new(0)).collect(),
    });
    (Worker { q: q.clone() }, Stealer { q })
}

impl Worker {
    /// 바닥에 넣는다. O(1), 경합 없음. 가득 차면 `Err(x)`.
    pub fn push(&self, x: u64) -> Result<(), u64> {
        let q = &*self.q;
        let b = q.bottom.load(Relaxed);
        let t = q.top.load(Acquire);
        if b - t >= q.buf.len() as i64 {
            return Err(x);
        }
        q.cell(b).store(x, Relaxed);
        fence(Release); // 칸 쓰기를 bottom 공개보다 앞세운다.
        q.bottom.store(b + 1, Relaxed);
        Ok(())
    }

    /// 바닥에서 꺼낸다(LIFO). 마지막 하나일 때만 도둑과 CAS로 다툰다.
    pub fn pop(&self) -> Option<u64> {
        let q = &*self.q;
        let b = q.bottom.load(Relaxed) - 1;
        q.bottom.store(b, Relaxed);
        // 핵심 울타리: bottom 감소와 top 읽기의 순서를 도둑의
        // top 읽기·bottom 읽기와 전순서로 맞춘다.
        fence(SeqCst);
        let t = q.top.load(Relaxed);
        if t > b {
            q.bottom.store(b + 1, Relaxed); // 비어 있었다.
            return None;
        }
        let x = q.cell(b).load(Relaxed);
        if t < b {
            return Some(x); // 둘 이상 남아 있어 도둑과 겹칠 수 없다.
        }
        // 마지막 하나: top을 올려 도둑과 경쟁한다.
        let won = q.top.compare_exchange(t, t + 1, SeqCst, Relaxed).is_ok();
        q.bottom.store(b + 1, Relaxed);
        won.then_some(x)
    }

    pub fn len(&self) -> usize {
        let b = self.q.bottom.load(Relaxed);
        let t = self.q.top.load(Relaxed);
        (b - t).max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Stealer {
    /// 꼭대기에서 훔친다(FIFO 쪽). 락프리.
    pub fn steal(&self) -> Steal {
        let q = &*self.q;
        let t = q.top.load(Acquire);
        fence(SeqCst);
        let b = q.bottom.load(Acquire);
        if t >= b {
            return Steal::Empty;
        }
        // CAS 전에 읽는다. CAS에 지면 이 값은 버린다.
        let x = q.cell(t).load(Relaxed);
        match q.top.compare_exchange(t, t + 1, SeqCst, Relaxed) {
            Ok(_) => Steal::Success(x),
            Err(_) => Steal::Retry,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::VecDeque;
    use std::sync::atomic::AtomicBool;
    use std::thread;

    /// 한 스레드에서 push/pop/steal을 VecDeque와 비교한다.
    #[test]
    fn sequential_vs_vecdeque() {
        let (w, s) = deque(32);
        let mut d = VecDeque::new();
        let mut r = Rng::new(11);
        for _ in 0..100_000 {
            match r.below(3) {
                0 => {
                    let x = r.next();
                    let ok = d.len() < 32;
                    assert_eq!(w.push(x).is_ok(), ok);
                    if ok {
                        d.push_back(x);
                    }
                }
                1 => assert_eq!(w.pop(), d.pop_back()),
                _ => {
                    let want = match d.pop_front() {
                        Some(x) => Steal::Success(x),
                        None => Steal::Empty,
                    };
                    assert_eq!(s.steal(), want);
                }
            }
            assert_eq!(w.len(), d.len());
        }
    }

    /// 주인 하나와 도둑 셋: 모든 작업이 정확히 한 번 처리된다.
    #[test]
    fn every_task_exactly_once() {
        const N: u64 = 200_000;
        let (w, s) = deque(1024);
        let done = Arc::new(AtomicBool::new(false));
        let thieves: Vec<_> = (0..3)
            .map(|_| {
                let (s, done) = (s.clone(), done.clone());
                thread::spawn(move || {
                    let mut got = Vec::new();
                    loop {
                        match s.steal() {
                            Steal::Success(x) => got.push(x),
                            Steal::Retry => {}
                            Steal::Empty if done.load(SeqCst) => break,
                            Steal::Empty => std::hint::spin_loop(),
                        }
                    }
                    got
                })
            })
            .collect();
        let mut mine = Vec::new();
        for i in 0..N {
            while w.push(i).is_err() {
                if let Some(x) = w.pop() {
                    mine.push(x);
                }
            }
            if i % 3 == 0 {
                if let Some(x) = w.pop() {
                    mine.push(x);
                }
            }
        }
        while let Some(x) = w.pop() {
            mine.push(x);
        }
        done.store(true, SeqCst);
        for t in thieves {
            mine.extend(t.join().unwrap());
        }
        mine.sort_unstable();
        assert_eq!(mine, (0..N).collect::<Vec<_>>());
    }
}
