//! 7장 스택: 배열 스택, 연결 스택, 최소 스택과 응용(괄호 검사,
//! 후위 표기, 단조 스택).
pub mod apps;
pub mod linked;
pub mod monotonic;
pub mod stack;

/// 테스트용 결정적 의사 난수(xorshift64*). 외부 의존성을 피한다.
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
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
