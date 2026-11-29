//! 상한이 있는 막힘 작업 큐(bounded blocking queue).
//! 생산자는 가득 차면 기다리고(배압, backpressure), 소비자는 비면
//! 기다린다. `Mutex` + `Condvar` 두 개로 만든다.
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};

struct State<T> {
    q: VecDeque<T>,
    closed: bool,
}

/// 여러 생산자·여러 소비자(MPMC) 큐.
pub struct WorkQueue<T> {
    st: Mutex<State<T>>,
    not_full: Condvar,
    not_empty: Condvar,
    cap: usize,
}

impl<T> WorkQueue<T> {
    /// 용량 `cap`(> 0).
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0);
        WorkQueue {
            st: Mutex::new(State {
                q: VecDeque::with_capacity(cap),
                closed: false,
            }),
            not_full: Condvar::new(),
            not_empty: Condvar::new(),
            cap,
        }
    }

    /// 넣는다. 가득 차면 자리가 날 때까지 잠든다.
    /// 닫힌 큐면 `Err(x)`.
    pub fn push(&self, x: T) -> Result<(), T> {
        let mut g = self.st.lock().unwrap();
        // 깨어나도 조건을 다시 확인한다(가짜 깨어남 대비).
        while g.q.len() == self.cap && !g.closed {
            g = self.not_full.wait(g).unwrap();
        }
        if g.closed {
            return Err(x);
        }
        g.q.push_back(x);
        self.not_empty.notify_one();
        Ok(())
    }

    /// 가득 차면 기다리지 않고 거절한다(부하 차단, load shedding).
    pub fn try_push(&self, x: T) -> Result<(), T> {
        let mut g = self.st.lock().unwrap();
        if g.closed || g.q.len() == self.cap {
            return Err(x);
        }
        g.q.push_back(x);
        self.not_empty.notify_one();
        Ok(())
    }

    /// 꺼낸다. 비면 잠든다. 닫혔고 비었으면 `None`.
    pub fn pop(&self) -> Option<T> {
        let mut g = self.st.lock().unwrap();
        while g.q.is_empty() && !g.closed {
            g = self.not_empty.wait(g).unwrap();
        }
        let x = g.q.pop_front();
        if x.is_some() {
            self.not_full.notify_one();
        }
        x
    }

    /// 닫는다. 남은 작업은 계속 꺼낼 수 있다.
    pub fn close(&self) {
        let mut g = self.st.lock().unwrap();
        g.closed = true;
        self.not_empty.notify_all();
        self.not_full.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn mpmc_every_item_once() {
        let q = Arc::new(WorkQueue::new(8));
        let mut prods = Vec::new();
        for p in 0..4u64 {
            let q = Arc::clone(&q);
            prods.push(thread::spawn(move || {
                for i in 0..10_000u64 {
                    q.push(p * 1_000_000 + i).unwrap();
                }
            }));
        }
        let mut cons = Vec::new();
        for _ in 0..3 {
            let q = Arc::clone(&q);
            cons.push(thread::spawn(move || {
                let mut got = Vec::new();
                while let Some(x) = q.pop() {
                    got.push(x);
                }
                got
            }));
        }
        for h in prods {
            h.join().unwrap();
        }
        q.close();
        let mut all: Vec<u64> = Vec::new();
        for h in cons {
            all.extend(h.join().unwrap());
        }
        all.sort();
        let mut want: Vec<u64> = (0..4u64)
            .flat_map(|p| (0..10_000).map(move |i| p * 1_000_000 + i))
            .collect();
        want.sort();
        assert_eq!(all, want);
    }

    #[test]
    fn try_push_sheds_load_and_close() {
        let q = WorkQueue::new(2);
        assert!(q.try_push(1).is_ok());
        assert!(q.try_push(2).is_ok());
        assert_eq!(q.try_push(3), Err(3));
        q.close();
        assert_eq!(q.push(4), Err(4));
        assert_eq!(q.pop(), Some(1));
        assert_eq!(q.pop(), Some(2));
        assert_eq!(q.pop(), None);
    }
}
