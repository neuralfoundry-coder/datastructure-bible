//! 75장 국내 기업 사례의 축소판.
//!
//! - `cells`: 쿠팡 배송 구역처럼 위계 격자 칸의 집합으로 구역을
//!   표현하고 압축(compact)한다. H3의 육각형 대신 사각 4분 격자를
//!   쓴 단순화 모형이다.
//! - `cache`: 토스 글의 캐시 함정 대응(만료 지터, 없음 캐시,
//!   키별 단일 적재)을 모은 캐시 어사이드.
//! - `chatrow`: 라인 메시지 ID 목록 표의 행 키 설계(두 사용자 ID로
//!   만든 행 키 + 메시지 ID 버전).
pub mod cache;
pub mod cells;
pub mod chatrow;

/// 결정적 의사 난수(xorshift64*).
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// 씨앗으로 만든다.
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    /// 다음 64비트 값.
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    /// [0, n) 범위 값.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
