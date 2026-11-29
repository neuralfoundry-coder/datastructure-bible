//! 작은 차분 퍼저: 바이트열 → 연산열 → 모델과 비교 → 축소.

use crate::ring::RingBuf;
use std::collections::VecDeque;

/// 양끝 큐 연산.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    PushBack(u8),
    PushFront(u8),
    PopBack,
    PopFront,
}

/// 검사 대상이 갖춰야 할 최소 인터페이스.
pub trait Deque {
    fn push_back(&mut self, v: u8) -> bool;
    fn push_front(&mut self, v: u8) -> bool;
    fn pop_back(&mut self) -> Option<u8>;
    fn pop_front(&mut self) -> Option<u8>;
    fn snapshot(&self) -> Vec<u8>;
}

impl Deque for RingBuf<u8> {
    fn push_back(&mut self, v: u8) -> bool {
        RingBuf::push_back(self, v).is_ok()
    }
    fn push_front(&mut self, v: u8) -> bool {
        RingBuf::push_front(self, v).is_ok()
    }
    fn pop_back(&mut self) -> Option<u8> {
        RingBuf::pop_back(self)
    }
    fn pop_front(&mut self) -> Option<u8> {
        RingBuf::pop_front(self)
    }
    fn snapshot(&self) -> Vec<u8> {
        self.iter().copied().collect()
    }
}

/// 기준 모델: 용량 제한을 흉내 낸 표준 VecDeque.
pub struct Model {
    q: VecDeque<u8>,
    cap: usize,
}

impl Model {
    pub fn new(cap: usize) -> Self {
        Model {
            q: VecDeque::new(),
            cap,
        }
    }
}

impl Deque for Model {
    fn push_back(&mut self, v: u8) -> bool {
        let ok = self.q.len() < self.cap;
        if ok {
            self.q.push_back(v);
        }
        ok
    }
    fn push_front(&mut self, v: u8) -> bool {
        let ok = self.q.len() < self.cap;
        if ok {
            self.q.push_front(v);
        }
        ok
    }
    fn pop_back(&mut self) -> Option<u8> {
        self.q.pop_back()
    }
    fn pop_front(&mut self) -> Option<u8> {
        self.q.pop_front()
    }
    fn snapshot(&self) -> Vec<u8> {
        self.q.iter().copied().collect()
    }
}

/// 일부러 버그를 심은 안전한 링 버퍼(퍼저 시연용).
/// push_front가 head = 0에서 감싸지 않고 0에 머문다.
pub struct BuggyRing {
    buf: Vec<Option<u8>>,
    head: usize,
    len: usize,
}

impl BuggyRing {
    pub fn new(cap: usize) -> Self {
        BuggyRing {
            buf: vec![None; cap],
            head: 0,
            len: 0,
        }
    }
    fn phys(&self, i: usize) -> usize {
        (self.head + i) % self.buf.len()
    }
}

impl Deque for BuggyRing {
    fn push_back(&mut self, v: u8) -> bool {
        if self.len == self.buf.len() {
            return false;
        }
        let p = self.phys(self.len);
        self.buf[p] = Some(v);
        self.len += 1;
        true
    }
    fn push_front(&mut self, v: u8) -> bool {
        if self.len == self.buf.len() {
            return false;
        }
        self.head = self.head.saturating_sub(1); // 버그
        self.buf[self.head] = Some(v);
        self.len += 1;
        true
    }
    fn pop_back(&mut self) -> Option<u8> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let p = self.phys(self.len);
        self.buf[p].take()
    }
    fn pop_front(&mut self) -> Option<u8> {
        if self.len == 0 {
            return None;
        }
        let v = self.buf[self.head].take();
        self.head = (self.head + 1) % self.buf.len();
        self.len -= 1;
        v
    }
    fn snapshot(&self) -> Vec<u8> {
        (0..self.len)
            .filter_map(|i| self.buf[self.phys(i)])
            .collect()
    }
}

/// 바이트열을 연산열로 해석한다(퍼저 입력 → 구조화된 입력).
/// 바이트 2개가 연산 1개: 종류(하위 2비트)와 값.
pub fn decode(bytes: &[u8]) -> Vec<Op> {
    bytes
        .chunks_exact(2)
        .map(|c| match c[0] & 3 {
            0 => Op::PushBack(c[1]),
            1 => Op::PushFront(c[1]),
            2 => Op::PopBack,
            _ => Op::PopFront,
        })
        .collect()
}

/// 연산열을 두 구현에 똑같이 적용하고, 처음 어긋난 위치를 준다.
/// 반환값, 그리고 매 연산 뒤의 전체 내용을 비교한다. O(n·cap).
pub fn first_divergence<A, B>(
    ops: &[Op],
    a: &mut A,
    b: &mut B,
) -> Option<usize>
where
    A: Deque,
    B: Deque,
{
    for (i, op) in ops.iter().enumerate() {
        let same = match *op {
            Op::PushBack(v) => a.push_back(v) == b.push_back(v),
            Op::PushFront(v) => a.push_front(v) == b.push_front(v),
            Op::PopBack => a.pop_back() == b.pop_back(),
            Op::PopFront => a.pop_front() == b.pop_front(),
        };
        if !same || a.snapshot() != b.snapshot() {
            return Some(i);
        }
    }
    None
}

/// 반례를 지우기 위주로 줄인다(델타 디버깅의 단순판).
/// `fails`가 참인 성질을 유지하며 덩어리를 지워 본다.
pub fn shrink<F>(mut ops: Vec<Op>, fails: F) -> Vec<Op>
where
    F: Fn(&[Op]) -> bool,
{
    assert!(fails(&ops), "처음 입력이 실패해야 한다");
    let mut chunk = ops.len().max(1);
    while chunk >= 1 {
        let mut i = 0;
        let mut progressed = false;
        while i < ops.len() {
            let end = (i + chunk).min(ops.len());
            let mut cand = ops.clone();
            cand.drain(i..end);
            if fails(&cand) {
                ops = cand;
                progressed = true;
            } else {
                i += chunk;
            }
        }
        if !progressed {
            if chunk == 1 {
                break;
            }
            chunk /= 2;
        }
    }
    // 값도 0으로 단순화해 본다.
    for i in 0..ops.len() {
        let simpler = match ops[i] {
            Op::PushBack(_) => Op::PushBack(0),
            Op::PushFront(_) => Op::PushFront(0),
            o => o,
        };
        let mut cand = ops.clone();
        cand[i] = simpler;
        if fails(&cand) {
            ops = cand;
        }
    }
    ops
}

/// 결정적 의사난수(xorshift64*). 퍼저의 변이 엔진 대용.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}
