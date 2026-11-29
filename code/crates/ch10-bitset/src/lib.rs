//! 10장: 비트 집합, 비트 트릭, 랭크·셀렉트 사전.
pub mod bits;
pub mod bitset;
pub mod rank_select;

pub use bitset::BitSet;
pub use rank_select::RankSelect;

/// 테스트용 결정적 의사난수(xorshift64*). 외부 crate 없이 쓴다.
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 64비트 값을 낸다. O(1).
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// `0..n` 범위의 값을 낸다(n > 0).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}
