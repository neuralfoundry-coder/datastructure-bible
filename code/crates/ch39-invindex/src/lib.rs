//! 39장: 역색인과 검색 엔진 구조.
//!
//! - [`vbyte`]: 가변 바이트(VByte) 부호와 차분(d-gap)
//! - [`pfor`]: 블록 비트 패킹 + 예외(PForDelta 단순판)
//! - [`intersect`]: 포스팅 교집합(병합, 갤로핑)
//! - [`index`]: 토큰화, 역색인 구축, 불리언·BM25 질의

pub mod index;
pub mod intersect;
pub mod pfor;
pub mod vbyte;

#[cfg(test)]
pub(crate) mod testutil {
    use std::cell::Cell;
    /// 테스트용 xorshift 난수 생성기.
    pub struct Rng(Cell<u64>);
    impl Rng {
        pub fn new(seed: u64) -> Self {
            Rng(Cell::new(seed))
        }
        pub fn next(&self) -> u64 {
            let mut x = self.0.get();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0.set(x);
            x
        }
        pub fn below(&self, n: u64) -> u64 {
            self.next() % n
        }
        /// 0..universe 에서 뽑은 정렬된 서로 다른 값들.
        pub fn sorted_set(&self, k: usize, universe: u32) -> Vec<u32> {
            let mut v: Vec<u32> = (0..k)
                .map(|_| self.below(universe as u64) as u32)
                .collect();
            v.sort_unstable();
            v.dedup();
            v
        }
    }
}
