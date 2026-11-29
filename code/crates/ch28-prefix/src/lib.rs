//! 28장: 누적 합, 차분 배열, 2차원 누적 합, 희소 테이블.
//!
//! - [`prefix`]: 1차원 누적 합과 차분 배열 (역원이 있는 연산)
//! - [`grid`]: 2차원 누적 합과 2차원 차분 배열
//! - [`sparse`]: 희소 테이블 (멱등 연산의 O(1) 구간 질의)

pub mod grid;
pub mod prefix;
pub mod sparse;

/// 테스트용 작은 의사 난수 생성기 (xorshift64*).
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
    /// `[0, n)` 범위의 정수.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    /// `[-m, m]` 범위의 정수.
    pub fn signed(&mut self, m: i64) -> i64 {
        (self.next() % (2 * m as u64 + 1)) as i64 - m
    }
}
