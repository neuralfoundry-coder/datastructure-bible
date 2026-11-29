//! 19장 레드–블랙 트리 실습 crate.
//!
//! - [`llrb`]: 세지윅의 좌편향 레드–블랙 트리(`Box` 기반, 안전 코드)
//! - [`rb`]: CLRS식 고전 레드–블랙 트리(배열 아레나 + 부모 인덱스)
//! - [`Rng`]: 테스트용 xorshift 난수 생성기

pub mod llrb;
pub mod rb;

/// 외부 crate 없이 쓰는 64비트 xorshift 난수 생성기.
pub struct Rng(u64);

impl Rng {
    /// 0이 아닌 씨앗으로 생성기를 만든다.
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }
    /// 다음 64비트 난수. O(1).
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// `0..n` 범위의 난수. O(1).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
