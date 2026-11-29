//! 4장: 데이터 구조를 위한 Rust.
//! 소유권(Box) 스택, 공유 소유권(Rc/Weak) 트리,
//! 인덱스 아레나, unsafe 원시 버퍼를 구현한다.
pub mod arena;
pub mod rawbuf;
pub mod shared;
pub mod stack;

/// 테스트용 작은 의사 난수 생성기(xorshift64).
#[doc(hidden)]
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 64비트 난수를 돌려준다.
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0..n 범위 난수.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
