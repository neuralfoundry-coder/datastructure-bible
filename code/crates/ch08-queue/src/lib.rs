//! 8장 큐와 덱: 원형 버퍼 덱, 고정 크기 링 버퍼, 단조 덱,
//! 스택 두 개로 만든 큐, 막힘(blocking) 작업 큐.
pub mod monodeque;
pub mod ring;
pub mod twostack;
pub mod workq;

#[cfg(test)]
pub(crate) struct Rng(u64);

#[cfg(test)]
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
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
