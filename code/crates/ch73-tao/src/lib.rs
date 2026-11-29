//! 73장 메타·아마존·넷플릭스 사례의 축소판.
//!
//! - `assoc`: TAO의 연관(association) 목록. (id1, 종류)마다
//!   시간 역순으로 정렬된 간선 목록과 개수를 둔다.
//! - `ring`: 다이나모의 일관 해싱 링과 가상 노드, 선호 목록.
//! - `memtable`: RocksDB·LevelDB의 쓰기 경로 축소판. 정렬된
//!   메모리 표와 불변 SSTable 층, 톰스톤.
pub mod assoc;
pub mod memtable;
pub mod ring;

/// 테스트용 결정적 의사 난수(xorshift64*).
#[cfg(test)]
pub(crate) struct Rng(u64);

#[cfg(test)]
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
