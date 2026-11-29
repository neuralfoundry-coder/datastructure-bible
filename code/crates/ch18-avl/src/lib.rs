//! 18장: AVL 트리 — 균형 인수, 네 가지 회전, 높이 보장.
pub mod avl;
pub mod fib;

pub use avl::Avl;

/// 테스트용 xorshift64 난수 생성기.
pub struct XorShift(pub u64);

impl XorShift {
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
