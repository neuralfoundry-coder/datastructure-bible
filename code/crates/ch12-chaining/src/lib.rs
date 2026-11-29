//! 12장: 체이닝 해시 테이블.
//! - `ChainMap`: 연결 리스트 버킷 + 적재율 기반 재해싱
//! - `TreeBinMap`: 긴 버킷을 정렬 트리로 바꾸는 자바 8식 구조
pub mod chain;
pub mod treebin;

pub use chain::ChainMap;
pub use treebin::TreeBinMap;

use std::hash::{BuildHasher, Hasher};

/// 테스트용 결정적 의사난수(xorshift64*).
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 64비트 값. O(1).
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

/// 모든 키를 같은 값으로 보내는 최악의 해시(공격 흉내용).
#[derive(Clone, Copy, Default)]
pub struct ConstBuild;

/// `ConstBuild`가 만드는 해셔. 언제나 0을 낸다.
pub struct ConstHasher;

impl Hasher for ConstHasher {
    fn write(&mut self, _: &[u8]) {}
    fn finish(&self) -> u64 {
        0
    }
}

impl BuildHasher for ConstBuild {
    type Hasher = ConstHasher;
    fn build_hasher(&self) -> ConstHasher {
        ConstHasher
    }
}
