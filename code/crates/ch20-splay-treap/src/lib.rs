//! 20장 스플레이 트리와 트립 실습 crate.
//!
//! - [`splay`]: 부모 인덱스를 둔 아레나 위의 상향식 스플레이 트리
//! - [`treap`]: 크기 필드를 가진 분할·병합 기반 트립

pub mod splay;
pub mod treap;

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
