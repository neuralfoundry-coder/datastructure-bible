//! 42장: 쿼드트리와 옥트리.
//!
//! - [`orthtree`]: 차원 D 의 점 영역(PR) 트리. D=2 면 쿼드트리,
//!   D=3 이면 옥트리다. 삽입·삭제·상자 질의·k-최근접 이웃.
//! - [`image`]: 이미지를 압축하는 영역 쿼드트리.
//! - [`morton`]: 모턴(Z-순서) 부호. 포인터 없는 선형 쿼드트리의 열쇠.

pub mod image;
pub mod morton;
pub mod orthtree;

/// 테스트용 의사 난수 생성기(xorshift64*).
#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}
