//! 런 길이 부호화와 Parquet식 RLE/비트 패킹 혼합 부호화.

/// (값, 반복 횟수) 쌍의 열. 같은 값이 길게 이어질 때 유리하다.
pub fn rle_encode<T: PartialEq + Clone>(v: &[T]) -> Vec<(T, u32)> {
    let mut out: Vec<(T, u32)> = Vec::new();
    for x in v {
        match out.last_mut() {
            Some((y, n)) if y == x && *n < u32::MAX => *n += 1,
            _ => out.push((x.clone(), 1)),
        }
    }
    out
}

/// 런 길이 부호를 푼다. O(출력 길이).
pub fn rle_decode<T: Clone>(runs: &[(T, u32)]) -> Vec<T> {
    let mut out = Vec::new();
    for (x, n) in runs {
        out.extend(std::iter::repeat(x.clone()).take(*n as usize));
    }
    out
}

/// LEB128 가변 길이 정수 쓰기.
pub fn put_uvarint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

/// LEB128 읽기. 잘못된 입력이면 `None`.
pub fn get_uvarint(buf: &[u8], pos: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let b = *buf.get(*pos)?;
        *pos += 1;
        v |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            return Some(v);
        }
    }
    None // 10바이트를 넘는 varint: 손상 또는 공격.
}

/// 반복이 이 길이 이상이면 RLE 런으로 쓴다.
const MIN_RUN: usize = 8;

/// Parquet식 혼합 부호화. 헤더 varint의 최하위 비트가
/// 0이면 RLE 런(개수 << 1), 1이면 8개 묶음 비트 패킹(묶음 수 << 1 | 1).
/// 모든 값은 `width`비트 이하여야 한다. O(n).
pub fn hybrid_encode(v: &[u32], width: u32) -> Vec<u8> {
    assert!(width <= 32);
    let vb = width.div_ceil(8) as usize;
    let mut out = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let mut j = i;
        while j < v.len() && v[j] == v[i] {
            j += 1;
        }
        if j - i >= MIN_RUN {
            put_uvarint(&mut out, ((j - i) as u64) << 1);
            out.extend_from_slice(&v[i].to_le_bytes()[..vb]);
            i = j;
            continue;
        }
        // 다음 긴 런이 나올 때까지 8개 단위로 비트 패킹.
        let start = i;
        let mut k = i;
        while k < v.len() {
            let mut r = k;
            while r < v.len() && v[r] == v[k] {
                r += 1;
            }
            if r - k >= MIN_RUN && (k - start) % 8 == 0 {
                break;
            }
            k += 1;
        }
        let groups = (k - start).div_ceil(8);
        put_uvarint(&mut out, ((groups as u64) << 1) | 1);
        let mut acc = 0u64;
        let mut nbits = 0;
        for g in 0..groups * 8 {
            let x = v.get(start + g).copied().unwrap_or(0) as u64;
            acc |= x << nbits;
            nbits += width;
            while nbits >= 8 {
                out.push(acc as u8);
                acc >>= 8;
                nbits -= 8;
            }
        }
        i = (start + groups * 8).min(v.len());
    }
    out
}

/// 혼합 부호를 `n`개 값으로 푼다. 손상된 입력이면 `None`.
pub fn hybrid_decode(buf: &[u8], width: u32, n: usize) -> Option<Vec<u32>> {
    let vb = width.div_ceil(8) as usize;
    let mask = if width == 32 {
        u32::MAX
    } else {
        (1u32 << width) - 1
    };
    let mut out = Vec::with_capacity(n);
    let mut pos = 0;
    while out.len() < n {
        let h = get_uvarint(buf, &mut pos)?;
        if h & 1 == 0 {
            let cnt = (h >> 1) as usize;
            // 헤더가 남은 개수보다 크면 거부: 메모리 폭탄 방지.
            if cnt == 0 || cnt > n - out.len() {
                return None;
            }
            let mut b = [0u8; 4];
            b[..vb].copy_from_slice(buf.get(pos..pos + vb)?);
            pos += vb;
            out.extend(std::iter::repeat(u32::from_le_bytes(b)).take(cnt));
        } else {
            let groups = (h >> 1) as usize;
            let need = groups.checked_mul(width as usize)?;
            if groups == 0 || pos.checked_add(need)? > buf.len() {
                return None;
            }
            let mut acc = 0u64;
            let mut nbits = 0;
            for _ in 0..groups * 8 {
                while nbits < width {
                    acc |= (buf[pos] as u64) << nbits;
                    pos += 1;
                    nbits += 8;
                }
                if out.len() < n {
                    out.push((acc as u32) & mask);
                }
                acc = if width == 0 { acc } else { acc >> width };
                nbits -= width;
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn rle_roundtrip() {
        let v = vec!['a', 'a', 'b', 'c', 'c', 'c'];
        let r = rle_encode(&v);
        assert_eq!(r, vec![('a', 2), ('b', 1), ('c', 3)]);
        assert_eq!(rle_decode(&r), v);
        assert!(rle_encode::<u8>(&[]).is_empty());
    }

    #[test]
    fn varint() {
        for x in [0u64, 1, 127, 128, 300, u64::MAX] {
            let mut b = Vec::new();
            put_uvarint(&mut b, x);
            let mut p = 0;
            assert_eq!(get_uvarint(&b, &mut p), Some(x));
            assert_eq!(p, b.len());
        }
        let mut p = 0;
        assert_eq!(get_uvarint(&[0x80; 11], &mut p), None);
    }

    #[test]
    fn hybrid_example() {
        let mut v = vec![3u32; 100];
        v.extend([1, 2, 3, 0, 1]);
        let e = hybrid_encode(&v, 2);
        assert!(e.len() < 8, "100개 런 + 5개 패킹: {} 바이트", e.len());
        assert_eq!(hybrid_decode(&e, 2, v.len()).unwrap(), v);
    }

    #[test]
    fn hybrid_random() {
        let mut r = Rng(11);
        for _ in 0..500 {
            let w = 1 + r.below(32) as u32;
            let n = r.below(300) as usize;
            let mut v = Vec::new();
            while v.len() < n {
                let x = (r.next() as u32) >> (32 - w);
                let run = if r.below(3) == 0 { r.below(40) } else { 1 };
                for _ in 0..=run {
                    v.push(x);
                }
            }
            v.truncate(n);
            let e = hybrid_encode(&v, w);
            assert_eq!(hybrid_decode(&e, w, n).unwrap(), v);
        }
    }

    #[test]
    fn hybrid_rejects_bomb() {
        // 헤더가 "런 길이 40억"이라고 거짓말한다.
        let mut b = Vec::new();
        put_uvarint(&mut b, 4_000_000_000u64 << 1);
        b.push(1);
        assert_eq!(hybrid_decode(&b, 8, 10), None);
        assert_eq!(hybrid_decode(&[0x03], 8, 8), None);
    }
}
