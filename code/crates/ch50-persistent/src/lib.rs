//! 50장: 영속 자료구조.
//!
//! - [`plist::List`]: 구조 공유 영속 스택(단일 연결 리스트)
//! - [`pqueue::Queue`]: 두 리스트로 만든 영속 큐
//! - [`ptree::PMap`]: 경로 복사(path copying) 트립 맵
//! - [`fatnode::FatArray`]: 팻 노드(fat node) 부분 영속 배열

pub mod fatnode;
pub mod plist;
pub mod pqueue;
pub mod ptree;

/// 테스트용 결정적 난수(xorshift64*).
#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
