//! 55장 락프리 스택과 큐: CAS, ABA 문제, 마이클–스콧 큐,
//! 해저드 포인터.
//!
//! - `tagged`: 꼬리표(tag) 붙은 인덱스로 ABA를 막는 아레나 기반
//!   트라이버 스택과 마이클–스콧 큐(unsafe 없음).
//! - `aba`: ABA 문제를 한 스레드에서 결정적으로 재현하는 모형.
//! - `hazard`: 해저드 포인터로 노드를 안전하게 회수하는 제네릭
//!   트라이버 스택.
pub mod aba;
pub mod hazard;
pub mod tagged;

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
