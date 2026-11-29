//! 37장: 접미사 배열과 접미사 트리.
//!
//! - [`naive`]: 정렬로 만드는 기준 구현, O(n^2 log n)
//! - [`doubling`]: 접두사 배가(prefix doubling), O(n log^2 n)
//! - [`sais`]: SA-IS 유도 정렬, O(n)
//! - [`lcp`]: 카사이(Kasai) LCP 배열, O(n)
//! - [`search`]: 접미사 배열 위 패턴 검색, O(m log n)
//! - [`ukkonen`]: 우코넨 온라인 접미사 트리, O(n log σ)

pub mod doubling;
pub mod lcp;
pub mod naive;
pub mod sais;
pub mod search;
pub mod ukkonen;

#[cfg(test)]
pub(crate) mod testutil {
    use std::cell::Cell;
    /// 테스트용 xorshift 난수 생성기(외부 crate 없이).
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
        /// 알파벳 크기 `sigma`인 길이 `n`의 무작위 바이트 문자열.
        pub fn text(&self, n: usize, sigma: u8) -> Vec<u8> {
            (0..n)
                .map(|_| b'a' + self.below(sigma as u64) as u8)
                .collect()
        }
    }
}
