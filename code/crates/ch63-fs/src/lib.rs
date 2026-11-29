//! 파일 시스템 자료구조: 아이노드 블록 맵, 익스텐트 맵,
//! 카피 온 라이트 B-트리와 스냅숏.
pub mod cow;
pub mod extent;
pub mod inode;

/// 테스트용 결정적 의사 난수(xorshift64*).
#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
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
