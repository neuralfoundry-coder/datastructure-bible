//! 3장 실습: 분할상환 분석.
//!
//! 비용을 직접 세는 동적 배열, 이진 카운터, 다중 팝 스택을
//! 구현하고 이론이 예측한 상한을 테스트로 확인한다.

pub mod counter;
pub mod dynarray;

/// 테스트용 xorshift64 의사난수 생성기.
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 값. O(1).
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}
