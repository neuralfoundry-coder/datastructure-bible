//! 27장: 정수 키와 시간에 특화된 현대 우선순위 큐.
//! 반 엠데 보아스 트리, 라딕스 힙, 캘린더 큐, 계층형 타이머 휠.

pub mod calendar;
pub mod radix;
pub mod timer_wheel;
pub mod veb;

#[cfg(test)]
pub(crate) mod rng {
    /// 의존성 없는 의사 난수 생성기(xorshift64*).
    pub struct Rng(pub u64);
    impl Rng {
        pub fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
    }
}
