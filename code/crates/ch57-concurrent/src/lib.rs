//! 57장 동시성 해시 테이블, 스킵 리스트, 작업 훔치기 덱.
//!
//! - `hashmap`: 버킷별 락프리 연결 리스트로 만든 삽입 전용 해시 맵.
//! - `skiplist`: CAS로 층마다 잇는 삽입 전용 락프리 스킵 리스트.
//! - `deque`: 고정 용량 체이스–레브(Chase–Lev) 작업 훔치기 덱.
pub mod deque;
pub mod hashmap;
pub mod skiplist;

/// 테스트용 결정적 의사 난수(xorshift64*).
pub(crate) struct Rng(u64);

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
    #[cfg(test)]
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
