//! 블룸 필터. 해시 두 개로 $k$개를 만드는 이중 해싱을 쓴다.
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub struct Bloom {
    bits: Vec<u64>,
    m: u64,
    k: u32,
}

impl Bloom {
    /// 원소 `n`개, 원소당 `bits_per_key` 비트. $k = 0.69 b$로 고른다.
    pub fn new(n: usize, bits_per_key: usize) -> Self {
        let m = (n.max(1) * bits_per_key).max(64) as u64;
        let k = ((bits_per_key as f64) * 0.69).round().clamp(1.0, 30.0);
        Bloom {
            bits: vec![0; m.div_ceil(64) as usize],
            m,
            k: k as u32,
        }
    }

    fn hashes<T: Hash>(x: &T) -> (u64, u64) {
        let mut h = DefaultHasher::new();
        x.hash(&mut h);
        let a = h.finish();
        // 두 번째 해시는 첫 해시를 섞어 만든다. 홀수로 맞춰 순환을 피함.
        let b = a.rotate_left(32).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        (a, b)
    }

    pub fn insert<T: Hash>(&mut self, x: &T) {
        let (a, b) = Self::hashes(x);
        for i in 0..self.k as u64 {
            let p = a.wrapping_add(i.wrapping_mul(b)) % self.m;
            self.bits[(p / 64) as usize] |= 1 << (p % 64);
        }
    }

    /// 거짓이면 확실히 없다. 참이면 "아마" 있다.
    pub fn may_contain<T: Hash>(&self, x: &T) -> bool {
        let (a, b) = Self::hashes(x);
        (0..self.k as u64).all(|i| {
            let p = a.wrapping_add(i.wrapping_mul(b)) % self.m;
            self.bits[(p / 64) as usize] >> (p % 64) & 1 == 1
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_false_negative_and_fpr() {
        let mut b = Bloom::new(10_000, 10);
        for i in 0..10_000u64 {
            b.insert(&i);
        }
        assert!((0..10_000u64).all(|i| b.may_contain(&i)));
        let fp = (10_000..110_000u64).filter(|i| b.may_contain(i)).count();
        let rate = fp as f64 / 100_000.0;
        // 이론값은 약 0.8%. 넉넉하게 2% 이하.
        assert!(rate < 0.02, "fpr = {rate}");
    }
}
