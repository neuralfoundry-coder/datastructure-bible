//! 52장: CRDT(충돌 없는 복제 자료형) 모음.
//!
//! - [`counter`]: G-카운터, PN-카운터 (상태 기반)
//! - [`orset`]: 관찰-삭제 집합 OR-Set (추가 우선)
//! - [`rga`]: 복제 가능한 증가 배열 RGA (연산 기반 시퀀스)

pub mod counter;
pub mod orset;
pub mod rga;

/// 복제본(replica) 식별자.
pub type ReplicaId = u32;

/// 상태 기반 CRDT(CvRDT). `merge`는 결합·교환·멱등이어야
/// 한다. 즉 상태들이 이루는 반격자(semilattice)의 최소 상계다.
pub trait CvRdt {
    /// 다른 복제본의 상태를 흡수한다.
    fn merge(&mut self, other: &Self);
}

/// 테스트용 작은 의사 난수 생성기(xorshift64*).
#[derive(Clone, Debug)]
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 64비트 값.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// `0..n` 범위의 값.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}
