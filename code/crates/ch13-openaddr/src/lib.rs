//! 13장: 개방 주소법 해시 테이블.
//!
//! - [`OpenTable`]: 선형·이차 탐사와 이중 해싱, 묘비 삭제
//! - [`RobinHoodMap`]: 로빈후드 해싱과 뒤로 당기기 삭제

pub mod open;
pub mod robin;

pub use open::{OpenTable, Probe};
pub use robin::RobinHoodMap;

#[cfg(test)]
pub(crate) mod rng {
    /// 테스트용 xorshift64* 난수 생성기.
    pub struct Rng(pub u64);
    impl Rng {
        pub fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
        pub fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }
}
