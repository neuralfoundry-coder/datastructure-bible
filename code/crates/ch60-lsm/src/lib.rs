//! 60장 LSM 트리.
//!
//! - `bloom`: SSTable마다 붙는 블룸 필터.
//! - `sstable`: 블록·희소 색인·블룸 필터를 가진 불변 정렬 런.
//! - `merge`: 최신 우선 k-way 병합(묘비 처리 포함).
//! - `lsm`: 멤테이블 + 레벨, 레벨형·계층형 컴팩션.
pub mod bloom;
pub mod lsm;
pub mod merge;
pub mod sstable;

/// 테스트용 결정적 의사 난수(xorshift64*).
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
