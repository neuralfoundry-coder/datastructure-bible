//! 26장: 이항 힙, 피보나치 힙, 그리고 다익스트라와의 관계.

pub mod binomial;
pub mod dijkstra;
pub mod fibonacci;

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
