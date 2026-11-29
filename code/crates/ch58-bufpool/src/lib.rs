//! 58장 페이지와 버퍼 풀.
//!
//! - `page`: 슬롯 페이지(slotted page). 가변 길이 레코드 저장.
//! - `replacer`: 교체 정책 트레이트와 LRU·CLOCK 구현.
//! - `pool`: 고정(pin)·더티 표시를 하는 버퍼 풀.
//! - `wal`: 쓰기 앞 로그와 재실행(redo) 복구.
pub mod page;
pub mod pool;
pub mod replacer;
pub mod wal;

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
