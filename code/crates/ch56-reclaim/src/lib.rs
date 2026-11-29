//! 56장 메모리 회수 기법: 에포크 기반 회수, RCU, 참조 계수.
//!
//! - `epoch`: 전역 에포크 세 칸 쓰레기 통을 쓰는 최소 EBR.
//! - `rcu`: EBR 위에 얹은 읽기–복사–갱신 셀 `RcuCell`.
//! - `arc`: 원자적 참조 계수 포인터 `MyArc`(강·약 참조).
//! - `stack`: EBR로 노드를 회수하는 트라이버 스택.
pub mod arc;
pub mod epoch;
pub mod rcu;
pub mod stack;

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
