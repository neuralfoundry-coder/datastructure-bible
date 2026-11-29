//! 로그 구조 저장과 시계열 구조: 세그먼트 로그, 고릴라 압축, 시계열 청크.
pub mod bits;
pub mod gorilla;
pub mod log;
pub mod series;

/// 테스트용 결정적 의사 난수(xorshift64*).
#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
