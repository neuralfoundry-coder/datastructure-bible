//! 17장: 이진 탐색 트리 — 탐색·삽입·삭제·후속자·범위 질의.
pub mod bst;
pub mod height;

pub use bst::Bst;

/// 테스트·실험용 xorshift64 난수 생성기.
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
    /// 피셔–예이츠 섞기.
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}
