//! 15장: 해시 집합과 다중 집합, 일관 해싱 맛보기.
//!
//! - [`LinearMap`]: 묘비 없는 선형 탐사(Knuth 알고리즘 R 삭제)
//! - [`HashSet`]: 집합 연산(합·교·차·대칭차·부분집합)
//! - [`Multiset`]: 개수를 세는 다중 집합(bag)
//! - [`Ring`], [`jump_hash`]: 일관 해싱

pub mod linear;
pub mod multiset;
pub mod ring;
pub mod set;

pub use linear::LinearMap;
pub use multiset::Multiset;
pub use ring::{jump_hash, Ring};
pub use set::HashSet;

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
