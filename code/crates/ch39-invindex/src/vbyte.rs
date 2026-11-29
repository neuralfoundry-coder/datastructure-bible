//! 가변 바이트(variable-byte) 부호.
//!
//! 7비트씩 끊어 바이트에 담고, 마지막 바이트의 최상위 비트를 1로
//! 표시한다(루씬 VInt 와는 표시 비트의 뜻이 반대인 변형).
//! 작은 수일수록 적은 바이트를 쓴다: 0–127은 1바이트.

/// 값 하나를 덧붙인다. O(바이트 수).
pub fn encode_one(mut x: u32, out: &mut Vec<u8>) {
    while x >= 128 {
        out.push((x & 127) as u8);
        x >>= 7;
    }
    out.push(x as u8 | 128);
}

/// 값 하나를 읽고 다음 위치를 돌려준다. 잘린 입력이나 32비트를
/// 넘는 값은 `None`.
pub fn decode_one(buf: &[u8], mut pos: usize) -> Option<(u32, usize)> {
    let mut x: u64 = 0;
    let mut shift = 0;
    loop {
        let b = *buf.get(pos)?;
        pos += 1;
        x |= ((b & 127) as u64) << shift;
        if b & 128 != 0 {
            return u32::try_from(x).ok().map(|v| (v, pos));
        }
        shift += 7;
        if shift > 28 {
            return None; // 5바이트를 넘는 부호는 거부
        }
    }
}

/// 정렬된 문서 번호 목록을 차분(d-gap) + VByte 로 부호화한다.
/// 첫 값은 그대로, 이후는 앞 값과의 차를 저장한다.
pub fn encode_postings(ids: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(ids.len());
    let mut prev = 0;
    for (i, &d) in ids.iter().enumerate() {
        assert!(i == 0 || d > prev, "정렬된 서로 다른 값이어야 한다");
        encode_one(d - prev, &mut out);
        prev = d;
    }
    out
}

/// [`encode_postings`]의 역. 손상된 입력이면 `None`.
pub fn decode_postings(buf: &[u8]) -> Option<Vec<u32>> {
    let (mut pos, mut prev) = (0, 0u32);
    let mut v = Vec::new();
    while pos < buf.len() {
        let (gap, next) = decode_one(buf, pos)?;
        prev = prev.checked_add(gap)?;
        v.push(prev);
        pos = next;
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;

    #[test]
    fn sizes() {
        let mut b = Vec::new();
        encode_one(127, &mut b);
        assert_eq!(b.len(), 1);
        b.clear();
        encode_one(128, &mut b);
        assert_eq!(b, vec![0, 129]);
        b.clear();
        encode_one(u32::MAX, &mut b);
        assert_eq!(b.len(), 5);
        assert_eq!(decode_one(&b, 0), Some((u32::MAX, 5)));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(decode_one(&[0, 0], 0), None); // 끝 표시 없음
        assert_eq!(decode_one(&[0, 0, 0, 0, 0, 128], 0), None);
        assert_eq!(decode_one(&[127, 127, 127, 127, 0x9f], 0), None);
    }

    #[test]
    fn random_roundtrip() {
        let rng = Rng::new(1);
        for _ in 0..300 {
            let ids = rng.sorted_set(rng.below(500) as usize, 1 << 30);
            let enc = encode_postings(&ids);
            assert_eq!(decode_postings(&enc), Some(ids.clone()));
            // 차분 덕분에 원래 4바이트보다 작다(밀도가 높을 때).
            if ids.len() > 400 {
                assert!(enc.len() < ids.len() * 4);
            }
        }
    }
}
