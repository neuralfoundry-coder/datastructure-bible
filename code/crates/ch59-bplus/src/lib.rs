//! 59장 B+트리 데이터베이스 색인.
//!
//! - `bptree`: 아레나 위의 B+트리(삽입·분할, 삭제·빌림·병합,
//!   잎 연결 리스트 범위 검색).
//! - `crab`: 래치 크래빙에서 어떤 래치가 언제 풀리는지 계산한다.
//! - `bw`: Bw-트리의 매핑 테이블과 델타 사슬(단일 스레드 모형).
pub mod bptree;
pub mod bw;
pub mod crab;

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
