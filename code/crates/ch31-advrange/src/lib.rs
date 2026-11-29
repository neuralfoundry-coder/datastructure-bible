//! 31장 고급 구간 구조: 퍼시스턴트 세그먼트 트리, 머지 소트 트리,
//! 제곱근 분할, 모의 알고리즘.

pub mod mergetree;
pub mod mo;
pub mod persistent;
pub mod sqrt;

/// 테스트용 작은 의사난수 생성기(xorshift64*). 외부 crate 없이
/// 무작위 연산 시퀀스를 재현 가능하게 만든다.
#[cfg(test)]
pub(crate) struct Rng(u64);

#[cfg(test)]
impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }
    pub(crate) fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// [0, n) 범위의 정수.
    pub(crate) fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
