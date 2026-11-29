//! 14장: 현대 해시 테이블.
//!
//! - [`SwissMap`]: 제어 바이트 그룹 탐사(SwissTable 축소판)
//! - [`CuckooMap`]: 두 표 쿠쿠 해싱
//! - [`HopscotchMap`]: 홉스카치 해싱(이웃 H = 32)
//! - [`PerfectMap`]: 정적 완전 해싱(해시 후 변위)

pub mod cuckoo;
pub mod hopscotch;
pub mod perfect;
pub mod swiss;

pub use cuckoo::CuckooMap;
pub use hopscotch::HopscotchMap;
pub use perfect::PerfectMap;
pub use swiss::SwissMap;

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
