//! SipHash-2-4 (Aumasson & Bernstein, 2012).
//! 128비트 비밀 키를 모르는 공격자는 충돌을 미리 계산할 수 없다.
//! 바이트당 O(1), 메시지 하나 O(길이).

use std::hash::{BuildHasher, Hasher};

#[derive(Clone, Debug)]
pub struct SipHasher24 {
    v: [u64; 4],
    tail: u64, // 아직 8바이트가 안 된 꼬리
    ntail: usize,
    len: usize, // 전체 바이트 수(하위 8비트만 쓴다)
}

#[inline]
fn round(v: &mut [u64; 4]) {
    v[0] = v[0].wrapping_add(v[1]);
    v[1] = v[1].rotate_left(13) ^ v[0];
    v[0] = v[0].rotate_left(32);
    v[2] = v[2].wrapping_add(v[3]);
    v[3] = v[3].rotate_left(16) ^ v[2];
    v[0] = v[0].wrapping_add(v[3]);
    v[3] = v[3].rotate_left(21) ^ v[0];
    v[2] = v[2].wrapping_add(v[1]);
    v[1] = v[1].rotate_left(17) ^ v[2];
    v[2] = v[2].rotate_left(32);
}

impl SipHasher24 {
    pub fn new_with_keys(k0: u64, k1: u64) -> Self {
        SipHasher24 {
            v: [
                k0 ^ 0x736f_6d65_7073_6575,
                k1 ^ 0x646f_7261_6e64_6f6d,
                k0 ^ 0x6c79_6765_6e65_7261,
                k1 ^ 0x7465_6462_7974_6573,
            ],
            tail: 0,
            ntail: 0,
            len: 0,
        }
    }
    fn compress(&mut self, m: u64) {
        self.v[3] ^= m;
        round(&mut self.v);
        round(&mut self.v);
        self.v[0] ^= m;
    }
}

impl Hasher for SipHasher24 {
    fn write(&mut self, bytes: &[u8]) {
        self.len = self.len.wrapping_add(bytes.len());
        for &b in bytes {
            self.tail |= (b as u64) << (8 * self.ntail);
            self.ntail += 1;
            if self.ntail == 8 {
                let m = self.tail;
                self.compress(m);
                self.tail = 0;
                self.ntail = 0;
            }
        }
    }
    fn finish(&self) -> u64 {
        let mut s = self.clone();
        let b = ((s.len as u64 & 0xff) << 56) | s.tail;
        s.compress(b);
        s.v[2] ^= 0xff;
        for _ in 0..4 {
            round(&mut s.v);
        }
        s.v[0] ^ s.v[1] ^ s.v[2] ^ s.v[3]
    }
}

/// 비밀 키를 담은 해시 생성기. 표마다(또는 프로세스마다) 새 키를 쓴다.
#[derive(Clone, Debug)]
pub struct SipBuild {
    k0: u64,
    k1: u64,
}

impl SipBuild {
    pub fn new(k0: u64, k1: u64) -> Self {
        SipBuild { k0, k1 }
    }
    /// 운영체제 난수가 섞인 std `RandomState`에서 키를 얻는다.
    pub fn random() -> Self {
        let r = std::collections::hash_map::RandomState::new();
        SipBuild {
            k0: r.hash_one(1u8),
            k1: r.hash_one(2u8),
        }
    }
}

impl BuildHasher for SipBuild {
    type Hasher = SipHasher24;
    fn build_hasher(&self) -> SipHasher24 {
        SipHasher24::new_with_keys(self.k0, self.k1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_vector_empty() {
        // 논문 부록의 키 00..0f, 빈 메시지 시험 벡터.
        let k0 = u64::from_le_bytes([0, 1, 2, 3, 4, 5, 6, 7]);
        let k1 = u64::from_le_bytes([8, 9, 10, 11, 12, 13, 14, 15]);
        let h = SipHasher24::new_with_keys(k0, k1);
        assert_eq!(h.finish(), 0x726f_db47_dd0e_0e31);
    }

    #[test]
    #[allow(deprecated)]
    fn matches_std_siphash24() {
        // std::hash::SipHasher 는 (폐기 예정이지만) SipHash-2-4 다.
        let mut x = 0x1234_5678_9abc_def0u64;
        for len in 0..200usize {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let (k0, k1) = (x, x.rotate_left(17) ^ 0xabcdef);
            let msg: Vec<u8> =
                (0..len).map(|i| (x >> (i % 56)) as u8).collect();
            let mut a = SipHasher24::new_with_keys(k0, k1);
            let mut b = std::hash::SipHasher::new_with_keys(k0, k1);
            // 조각 나눠 쓰기도 같은 결과여야 한다
            let cut = len / 3;
            a.write(&msg[..cut]);
            a.write(&msg[cut..]);
            b.write(&msg);
            assert_eq!(a.finish(), b.finish(), "len {len}");
        }
    }
}
