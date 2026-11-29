//! 35장: 대규모 그래프 저장. CSR, 속성 그래프, 트리플 저장소,
//! TAO 방식 연관 저장소.

pub mod csr;
pub mod property;
pub mod tao;
pub mod triple;

#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}
