//! 2장 실습: 메모리 모델.
//!
//! 정렬과 패딩 계산, 바이트 순서, 범프 할당기, 캐시 라인
//! 패딩을 직접 구현하고 표준 라이브러리와 비교한다.

pub mod arena;
pub mod bytes;
pub mod layout;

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
