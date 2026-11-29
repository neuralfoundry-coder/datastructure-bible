//! 바이트 순서(엔디언)를 손으로 다룬다.

/// `u32`를 리틀 엔디언 바이트로 쪼갠다. 낮은 자리가 먼저. O(1).
pub fn to_le(x: u32) -> [u8; 4] {
    [x as u8, (x >> 8) as u8, (x >> 16) as u8, (x >> 24) as u8]
}

/// `u32`를 빅 엔디언(네트워크 순서) 바이트로 쪼갠다. O(1).
pub fn to_be(x: u32) -> [u8; 4] {
    let mut b = to_le(x);
    b.reverse();
    b
}

/// 리틀 엔디언 바이트에서 `u32`를 복원한다. O(1).
pub fn from_le(b: [u8; 4]) -> u32 {
    (b[0] as u32)
        | (b[1] as u32) << 8
        | (b[2] as u32) << 16
        | (b[3] as u32) << 24
}

/// 신뢰할 수 없는 버퍼에서 길이 접두사(빅 엔디언 u32)를 읽는다.
/// 버퍼가 짧거나 길이가 남은 바이트보다 크면 `None`. 하트블리드
/// 같은 과다 읽기를 막는 경계 검사의 최소형이다. O(1).
pub fn read_len_prefixed(buf: &[u8]) -> Option<&[u8]> {
    let head: [u8; 4] = buf.get(..4)?.try_into().ok()?;
    let n = u32::from_be_bytes(head) as usize;
    buf.get(4..4usize.checked_add(n)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn matches_std() {
        let mut rng = XorShift(3);
        for _ in 0..10_000 {
            let x = rng.next() as u32;
            assert_eq!(to_le(x), x.to_le_bytes());
            assert_eq!(to_be(x), x.to_be_bytes());
            assert_eq!(from_le(to_le(x)), x);
        }
    }

    #[test]
    fn known_value() {
        assert_eq!(to_le(0x1234_5678), [0x78, 0x56, 0x34, 0x12]);
        assert_eq!(to_be(0x1234_5678), [0x12, 0x34, 0x56, 0x78]);
    }

    #[test]
    fn length_prefix_bounds() {
        assert_eq!(
            read_len_prefixed(&[0, 0, 0, 2, 9, 8]),
            Some(&[9, 8][..])
        );
        assert_eq!(read_len_prefixed(&[0, 0, 0, 3, 9, 8]), None);
        assert_eq!(read_len_prefixed(&[0, 0]), None);
        let evil = [0xff, 0xff, 0xff, 0xff, 1];
        assert_eq!(read_len_prefixed(&evil), None);
    }
}
