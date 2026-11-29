//! 74장 오픈소스 인프라 자료구조의 축소판.
//!
//! - `listpack`: 레디스 7의 리스트팩. 연속 바이트 배열에 항목을
//!   [인코딩+데이터][역방향 길이] 꼴로 이어 붙인다.
//! - `quicklist`: 리스트팩 노드를 이중 연결한 레디스 리스트.
//! - `zset`: 스킵 리스트 + 해시 표로 된 정렬 집합(순위 포함).
//! - `segindex`: 카프카 로그 세그먼트의 희소 오프셋 색인.
pub mod listpack;
pub mod quicklist;
pub mod segindex;
pub mod zset;

/// 테스트·스킵 리스트용 결정적 의사 난수(xorshift64*).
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
