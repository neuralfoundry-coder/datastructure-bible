//! 38장: 압축 색인 — BWT, 순위 비트 벡터, 웨이블릿 트리, FM-인덱스.
//!
//! - [`bwt`]: 버로우즈–휠러 변환과 역변환(LF 매핑), MTF
//! - [`bitvec`]: rank/select 비트 벡터
//! - [`wavelet`]: 웨이블릿 트리(access, rank, select, quantile)
//! - [`fm`]: FM-인덱스(후방 검색, locate, extract)

pub mod bitvec;
pub mod bwt;
pub mod fm;
pub mod wavelet;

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
        pub fn text(&self, n: usize, sigma: u8) -> Vec<u8> {
            (0..n)
                .map(|_| b'a' + self.below(sigma as u64) as u8)
                .collect()
        }
    }
}
