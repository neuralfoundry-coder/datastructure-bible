//! 16장: 트리의 기초 — 표현법 세 가지와 순회.
pub mod binary;
pub mod repr;

/// 테스트용 xorshift64 난수 생성기(외부 의존성 없음).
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
    /// `0..n` 범위의 정수.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
