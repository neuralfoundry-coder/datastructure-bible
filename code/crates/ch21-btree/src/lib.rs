//! 21장 B-트리와 B+트리 실습 crate.
//!
//! - [`btree`]: CLRS식 최소 차수 t의 B-트리(선제 분할·선제 보충)
//! - [`bplus`]: 잎이 연결 리스트로 이어진 B+트리(범위 스캔)

pub mod bplus;
pub mod btree;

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
