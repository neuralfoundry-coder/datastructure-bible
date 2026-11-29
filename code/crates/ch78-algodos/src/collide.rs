//! 약한 해시와 충돌 생성기.
//!
//! h = h·31 + 바이트 (자바 String.hashCode 와 같은 꼴, 32비트).
//! "Aa"와 "BB"는 해시가 같다: 'A'·31 + 'a' = 65·31 + 97 = 2112,
//! 'B'·31 + 'B' = 66·31 + 66 = 2112. 길이가 같은 블록을 이어 붙여도
//! 해시가 같으므로, k개 블록으로 2^k 개의 충돌 키를 만든다.

use std::hash::{BuildHasher, Hasher};

#[derive(Default, Clone)]
pub struct Poly31(u32);

impl Hasher for Poly31 {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(31).wrapping_add(b as u32);
        }
    }
    fn finish(&self) -> u64 {
        self.0 as u64
    }
}

#[derive(Default, Clone)]
pub struct Poly31Build;

impl BuildHasher for Poly31Build {
    type Hasher = Poly31;
    fn build_hasher(&self) -> Poly31 {
        Poly31::default()
    }
}

/// 서로 다른 2^k 개의 문자열, 모두 같은 Poly31 해시. O(2^k · k).
pub fn colliding_keys(k: u32) -> Vec<String> {
    (0..1u32 << k)
        .map(|bits| {
            (0..k)
                .map(|i| if bits >> i & 1 == 0 { "Aa" } else { "BB" })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn h(s: &str) -> u64 {
        let mut p = Poly31::default();
        p.write(s.as_bytes());
        p.finish()
    }

    #[test]
    fn all_collide_and_distinct() {
        let ks = colliding_keys(10);
        assert_eq!(ks.len(), 1024);
        let set: HashSet<_> = ks.iter().collect();
        assert_eq!(set.len(), 1024);
        let h0 = h(&ks[0]);
        assert!(ks.iter().all(|s| h(s) == h0));
        assert_eq!(colliding_keys(0), vec![String::new()]);
    }
}
