//! 29장: 세그먼트 트리.
//!
//! - [`monoid`]: 모노이드와 작용(게으른 전파용) 트레이트
//! - [`recursive`]: 재귀형 세그먼트 트리 (점 갱신, 구간 질의, 이진 탐색)
//! - [`lazy`]: 게으른 전파 세그먼트 트리 (구간 갱신, 구간 질의)
//! - [`iterative`]: 반복형(상향식) 세그먼트 트리

pub mod iterative;
pub mod lazy;
pub mod monoid;
pub mod recursive;

/// 테스트용 xorshift 난수 생성기.
#[cfg(test)]
pub(crate) struct Rng(u64);

#[cfg(test)]
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn signed(&mut self, m: i64) -> i64 {
        (self.next() % (2 * m as u64 + 1)) as i64 - m
    }
    /// 비어 있지 않을 수도 있는 무작위 반열린 구간 `[l, r)`.
    pub fn range(&mut self, n: usize) -> (usize, usize) {
        let l = self.below(n + 1);
        let r = l + self.below(n + 1 - l);
        (l, r)
    }
}
