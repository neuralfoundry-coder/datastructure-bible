//! 5장: 배열과 동적 배열.
//! 직접 만든 `MyVec<T>`, 성장 정책 실험, 행·열 우선 행렬.
pub mod growth;
pub mod matrix;
pub mod myvec;

/// 테스트용 xorshift64 난수.
#[doc(hidden)]
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 난수.
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0..n 난수.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
