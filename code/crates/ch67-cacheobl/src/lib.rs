//! 67장: 캐시 인식·캐시 무시 구조.
//!
//! - `cachesim`: 블록 단위 LRU 캐시 모형(미스 수 세기)
//! - `layout`: 정렬 배열·BFS(Eytzinger)·반 엠데 보아스 배치 탐색
//! - `transpose`: 순진한 전치와 캐시 무시 재귀 전치
//! - `soa`: 구조체의 배열(AoS)과 배열의 구조체(SoA)
pub mod cachesim;
pub mod layout;
pub mod soa;
pub mod transpose;

/// 테스트용 작은 의사난수 생성기(xorshift64*).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}
