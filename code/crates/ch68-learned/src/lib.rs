//! 68장: 학습형 색인과 데이터 구조.
//!
//! - `pla`: 오차 한계 ε를 지키는 조각별 선형 근사(PGM 스타일)
//! - `rmi`: 2단계 재귀 모델 색인(RMI)
//! - `lbf`: 학습형 블룸 필터(모델 + 백업 블룸 필터)
pub mod lbf;
pub mod pla;
pub mod rmi;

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

/// 정렬 슬라이스 `a[lo..hi]`에서 `x` 이상 첫 위치(전역 인덱스).
pub(crate) fn lower_bound_in(
    a: &[u64],
    lo: usize,
    hi: usize,
    x: u64,
) -> usize {
    lo + a[lo..hi].partition_point(|&k| k < x)
}
