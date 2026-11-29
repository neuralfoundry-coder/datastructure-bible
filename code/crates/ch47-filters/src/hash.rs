//! 근사 멤버십 필터용 해시 도우미.
//!
//! 표준 `Hash` 트레이트로 원소를 64비트로 줄이고, 시드를 섞어
//! 서로 독립인 것처럼 행동하는 두 해시 값을 만든다.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// SplitMix64 마무리 함수. 64비트를 고르게 흩뜨린다. O(1).
pub fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// 원소와 시드로 64비트 해시를 만든다. O(원소 크기).
pub fn hash_with_seed<T: Hash + ?Sized>(item: &T, seed: u64) -> u64 {
    let mut h = DefaultHasher::new();
    seed.hash(&mut h);
    item.hash(&mut h);
    mix64(h.finish())
}

/// Kirsch–Mitzenmacher 이중 해싱용 (h1, h2). h2 는 홀수로 만든다.
pub fn double_hash<T: Hash + ?Sized>(item: &T, seed: u64) -> (u64, u64) {
    let a = hash_with_seed(item, seed);
    let b = mix64(a ^ 0x5851_f42d_4c95_7f2d) | 1;
    (a, b)
}

/// 테스트·실험용 작은 의사난수 생성기(xorshift64*).
#[derive(Clone, Debug)]
pub struct XorShift(pub u64);

impl XorShift {
    /// 다음 64비트 난수. O(1).
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
}
