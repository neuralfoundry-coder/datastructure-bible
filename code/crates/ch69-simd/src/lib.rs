//! 69장: GPU와 SIMD 친화 구조.
//!
//! - `swar`: 레지스터 안 SIMD(SWAR)로 8칸을 한 번에 비교하는
//!   SwissTable 스타일 해시 집합
//! - `scan`: 힐리스–스틸·블렐록 접두사 합, 스레드 병렬 스캔,
//!   스트림 압축
//! - `gpuhash`: GPU 해시 테이블처럼 CAS 하나로 칸을 차지하는
//!   락프리 선형 탐사 표
pub mod gpuhash;
pub mod scan;
pub mod swar;

/// 테스트용 xorshift64* 난수.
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

/// 64비트 섞기(splitmix64 마무리 단계). 해시로 쓴다.
pub fn mix64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}
