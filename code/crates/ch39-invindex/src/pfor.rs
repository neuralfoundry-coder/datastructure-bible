//! PForDelta 단순판(Zukowski et al. 2006 의 아이디어).
//!
//! 128개 차분 묶음마다 비트 폭 b 를 골라 모든 값을 b 비트로 묶는다.
//! b 비트에 안 들어가는 소수의 큰 값(예외)은 하위 b 비트만 묶음에
//! 두고, 위치와 상위 비트를 따로 VByte 로 저장한다. b 는 전체
//! 크기가 가장 작아지는 값을 고른다.

use crate::vbyte::{decode_one, encode_one};

pub const BLOCK: usize = 128;

/// 값들을 b비트씩 이어 붙인다.
fn pack(vals: &[u32], b: u32, out: &mut Vec<u8>) {
    let mut acc: u64 = 0;
    let mut nbits = 0;
    let mask = if b == 32 { u32::MAX } else { (1u32 << b) - 1 };
    for &v in vals {
        acc |= ((v & mask) as u64) << nbits;
        nbits += b;
        while nbits >= 8 {
            out.push(acc as u8);
            acc >>= 8;
            nbits -= 8;
        }
    }
    if nbits > 0 {
        out.push(acc as u8);
    }
}

fn unpack(buf: &[u8], n: usize, b: u32) -> Option<Vec<u32>> {
    let need = (n * b as usize).div_ceil(8);
    let bytes = buf.get(..need)?;
    let mut v = Vec::with_capacity(n);
    let (mut acc, mut nbits, mut it) = (0u64, 0u32, bytes.iter());
    let mask = if b == 32 {
        u32::MAX as u64
    } else {
        (1u64 << b) - 1
    };
    for _ in 0..n {
        while nbits < b {
            acc |= (*it.next()? as u64) << nbits;
            nbits += 8;
        }
        v.push((acc & mask) as u32);
        acc >>= b;
        nbits -= b;
    }
    Some(v)
}

fn bits(x: u32) -> u32 {
    32 - x.leading_zeros()
}

/// 묶음 하나의 부호 크기(바이트)를 비트 폭 b로 어림한다.
fn cost(vals: &[u32], b: u32) -> usize {
    let exc = vals.iter().filter(|&&v| bits(v) > b).count();
    (vals.len() * b as usize).div_ceil(8) + exc * 4
}

/// 정렬된 서로 다른 문서 번호를 부호화한다.
/// 형식: [개수 VByte] 이후 묶음마다 [b][예외 수][패킹][예외들].
pub fn encode(ids: &[u32]) -> Vec<u8> {
    let mut gaps = Vec::with_capacity(ids.len());
    let mut prev = 0;
    for (i, &d) in ids.iter().enumerate() {
        assert!(i == 0 || d > prev, "정렬된 서로 다른 값이어야 한다");
        gaps.push(d - prev);
        prev = d;
    }
    let mut out = Vec::new();
    encode_one(ids.len() as u32, &mut out);
    for blk in gaps.chunks(BLOCK) {
        let b = (0..=32).min_by_key(|&b| cost(blk, b)).unwrap();
        let exc: Vec<(usize, u32)> = blk
            .iter()
            .enumerate()
            .filter(|(_, &v)| bits(v) > b)
            .map(|(i, &v)| (i, v >> b))
            .collect();
        out.push(b as u8);
        encode_one(exc.len() as u32, &mut out);
        pack(blk, b, &mut out);
        for (i, hi) in exc {
            encode_one(i as u32, &mut out);
            encode_one(hi, &mut out);
        }
    }
    out
}

/// [`encode`]의 역. 손상된 입력이면 `None`.
pub fn decode(buf: &[u8]) -> Option<Vec<u32>> {
    let (n, mut pos) = decode_one(buf, 0)?;
    let n = n as usize;
    // 입력 크기로 보아 불가능한 개수는 미리 거부한다(할당 폭탄 방지).
    if n > buf.len() * 8 + BLOCK {
        return None;
    }
    let mut out = Vec::with_capacity(n);
    let mut prev = 0u32;
    while out.len() < n {
        let len = (n - out.len()).min(BLOCK);
        let b = *buf.get(pos)? as u32;
        if b > 32 {
            return None;
        }
        pos += 1;
        let (ne, p) = decode_one(buf, pos)?;
        pos = p;
        let mut vals = unpack(&buf[pos..], len, b)?;
        pos += (len * b as usize).div_ceil(8);
        for _ in 0..ne {
            let (i, p) = decode_one(buf, pos)?;
            let (hi, p) = decode_one(buf, p)?;
            pos = p;
            let slot = vals.get_mut(i as usize)?;
            let hi = if b == 32 { 0 } else { hi.checked_shl(b)? };
            *slot |= hi;
        }
        for g in vals {
            prev = prev.checked_add(g)?;
            out.push(prev);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{testutil::Rng, vbyte};

    #[test]
    fn edge_cases() {
        for ids in [vec![], vec![0], vec![u32::MAX], vec![0, 1, 2, 3]] {
            assert_eq!(decode(&encode(&ids)), Some(ids));
        }
        assert_eq!(decode(&[]), None);
        assert_eq!(decode(&[0x85, 40]), None); // 비트 폭 40
    }

    #[test]
    fn random_roundtrip_and_size() {
        let rng = Rng::new(77);
        for _ in 0..200 {
            let k = rng.below(2000) as usize;
            let mut ids = rng.sorted_set(k, 100_000);
            // 가끔 큰 간격(예외)을 섞는다.
            if !ids.is_empty() && rng.below(2) == 0 {
                let last = *ids.last().unwrap();
                ids.push(last + 5_000_000);
            }
            let enc = encode(&ids);
            assert_eq!(decode(&enc), Some(ids.clone()));
            if ids.len() > 1000 {
                assert!(enc.len() <= vbyte::encode_postings(&ids).len());
            }
        }
    }

    #[test]
    fn truncated_never_panics() {
        let rng = Rng::new(3);
        let ids = rng.sorted_set(1000, 1 << 20);
        let enc = encode(&ids);
        for cut in 0..enc.len() {
            let _ = decode(&enc[..cut]);
        }
    }
}
