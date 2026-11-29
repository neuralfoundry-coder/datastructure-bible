//! 51장: 함수형 자료구조.
//!
//! - [`hamt::HamtMap`]: 해시 배열 매핑 트라이(HAMT) 영속 맵
//! - [`pvec::PVec`]: 32갈래 트라이 영속 벡터(클로저 방식)

pub mod hamt;
pub mod pvec;

#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
