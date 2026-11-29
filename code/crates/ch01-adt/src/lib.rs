//! 1장 실습: 추상 자료형(ADT)과 여러 구현.
//!
//! 같은 인터페이스(트레이트) 뒤에 서로 다른 표현을 숨기고,
//! 무작위 연산 시퀀스로 표준 라이브러리와 결과를 비교한다.

pub mod set;
pub mod stack;

/// 테스트용 작은 의사난수 생성기(xorshift64).
/// 외부 crate 없이 재현 가능한 무작위 입력을 만든다.
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 64비트 값을 돌려준다. O(1).
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// `0..n` 범위의 값을 돌려준다(n > 0). O(1).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
