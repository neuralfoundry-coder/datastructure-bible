//! 49장: 카디널리티·유사도·분위수 스케치.
//!
//! - [`hll::HyperLogLog`]: 서로 다른 원소 수 추정
//! - [`minhash::MinHash`]: 자카드 유사도 추정과 LSH 밴딩
//! - [`tdigest::TDigest`]: 스트림 분위수 추정

pub mod hll;
pub mod minhash;
pub mod tdigest;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// SplitMix64 최종 섞기 함수. 64비트를 고르게 흩뜨린다. O(1).
pub fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// `seed`를 섞은 64비트 해시. 같은 seed면 같은 값이다.
pub fn hash_with_seed<T: Hash + ?Sized>(x: &T, seed: u64) -> u64 {
    let mut h = DefaultHasher::new();
    seed.hash(&mut h);
    x.hash(&mut h);
    mix64(h.finish() ^ seed)
}
