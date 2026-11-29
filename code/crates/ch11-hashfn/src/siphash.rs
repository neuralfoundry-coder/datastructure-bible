//! SipHash-2-4 (Aumasson·Bernstein 2012). 128비트 비밀 키를 받는
//! 의사난수 함수(PRF)로, 해시 홍수 공격을 막으려고 만들었다.

/// SipHash-2-4 상태. 입력 바이트당 O(1).
pub struct SipHash24 {
    v: [u64; 4],
    tail: u64,
    ntail: usize,
    len: usize,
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

impl SipHash24 {
    /// 키 (k0, k1)로 초기화한다.
    pub fn new(k0: u64, k1: u64) -> Self {
        SipHash24 {
            v: [
                k0 ^ 0x736f_6d65_7073_6575, // "somepseu"
                k1 ^ 0x646f_7261_6e64_6f6d, // "dorandom"
                k0 ^ 0x6c79_6765_6e65_7261, // "lygenera"
                k1 ^ 0x7465_6462_7974_6573, // "tedbytes"
            ],
            tail: 0,
            ntail: 0,
            len: 0,
        }
    }

    fn compress(&mut self, m: u64) {
        self.v[3] ^= m;
        round(&mut self.v); // c = 2 회
        round(&mut self.v);
        self.v[0] ^= m;
    }

    /// 바이트를 더 먹인다. 8바이트가 모이면 압축한다.
    pub fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.tail |= (b as u64) << (8 * self.ntail);
            self.ntail += 1;
            if self.ntail == 8 {
                self.compress(self.tail);
                self.tail = 0;
                self.ntail = 0;
            }
        }
        self.len += bytes.len();
    }

    /// 64비트 결과. 상태는 바꾸지 않는다.
    pub fn finish(&self) -> u64 {
        let mut s = SipHash24 {
            v: self.v,
            ..SipHash24::new(0, 0)
        };
        let b = ((self.len as u64 & 0xff) << 56) | self.tail;
        s.compress(b);
        s.v[2] ^= 0xff;
        for _ in 0..4 {
            round(&mut s.v); // d = 4 회
        }
        s.v[0] ^ s.v[1] ^ s.v[2] ^ s.v[3]
    }
}

/// 한 번에 계산한다.
pub fn siphash24(k0: u64, k1: u64, bytes: &[u8]) -> u64 {
    let mut h = SipHash24::new(k0, k1);
    h.write(bytes);
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn reference_vector() {
        // 논문 부록의 키 00..0f, 메시지 00..0e 의 결과.
        let k0 = u64::from_le_bytes([0, 1, 2, 3, 4, 5, 6, 7]);
        let k1 = u64::from_le_bytes([8, 9, 10, 11, 12, 13, 14, 15]);
        let msg: Vec<u8> = (0..15).collect();
        assert_eq!(siphash24(k0, k1, &msg), 0xa129_ca61_49be_45e5);
    }

    #[test]
    #[allow(deprecated)]
    fn matches_std_siphasher_on_random_input() {
        use std::hash::{Hasher, SipHasher};
        let mut r = XorShift(5);
        for len in 0..100 {
            let (k0, k1) = (r.next_u64(), r.next_u64());
            let msg: Vec<u8> =
                (0..len).map(|_| r.next_u64() as u8).collect();
            let mut s = SipHasher::new_with_keys(k0, k1);
            s.write(&msg);
            // 쪼개서 먹여도 같아야 한다.
            let mut mine = SipHash24::new(k0, k1);
            let cut = len / 3;
            mine.write(&msg[..cut]);
            mine.write(&msg[cut..]);
            assert_eq!(mine.finish(), s.finish(), "len {len}");
        }
    }
}
