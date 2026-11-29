//! FNV-1a 64비트 해시와 `Hasher`·`BuildHasher` 구현.
use std::hash::{BuildHasher, Hasher};

const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a: 바이트마다 XOR 후 곱한다. 바이트당 O(1).
/// 빠르지만 키가 없어 해시 홍수 공격에 무력하다.
#[derive(Clone, Copy, Debug)]
pub struct Fnv1a(u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Fnv1a(OFFSET)
    }
}

impl Hasher for Fnv1a {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(PRIME);
        }
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

/// `HashMap::with_hasher(FnvBuild)` 로 쓴다.
#[derive(Clone, Copy, Debug, Default)]
pub struct FnvBuild;

impl BuildHasher for FnvBuild {
    type Hasher = Fnv1a;
    fn build_hasher(&self) -> Fnv1a {
        Fnv1a::default()
    }
}

/// 바이트열의 FNV-1a 값.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h = Fnv1a::default();
    h.write(bytes);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::HashMap;

    #[test]
    fn known_vectors() {
        // FNV 공식 시험 벡터.
        assert_eq!(fnv1a(b""), 0xcbf29ce484222325);
        assert_eq!(fnv1a(b"a"), 0xaf63dc4c8601ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x85944171f73967e8);
    }

    #[test]
    fn hashmap_with_fnv_matches_default() {
        let mut r = XorShift(77);
        let mut a: HashMap<u64, u64, FnvBuild> =
            HashMap::with_hasher(FnvBuild);
        let mut b: HashMap<u64, u64> = HashMap::new();
        for _ in 0..20_000 {
            let k = r.next_u64() % 1000;
            let v = r.next_u64();
            match v % 3 {
                0 => assert_eq!(a.insert(k, v), b.insert(k, v)),
                1 => assert_eq!(a.remove(&k), b.remove(&k)),
                _ => assert_eq!(a.get(&k), b.get(&k)),
            }
        }
        assert_eq!(a.len(), b.len());
    }
}
