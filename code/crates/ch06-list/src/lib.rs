//! 6장: 연결 리스트.
//! 단일 연결(Box), 이중 연결(NonNull, unsafe),
//! 인덱스 기반 이중 연결 리스트와 LRU 캐시.
pub mod doubly;
pub mod indexlist;
pub mod singly;

/// 테스트용 xorshift64 난수.
#[doc(hidden)]
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 난수.
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0..n 난수.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
