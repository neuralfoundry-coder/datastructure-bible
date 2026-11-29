//! UTF-8과 UTF-16 부호화·복호화를 손으로 구현한다.

/// 복호화 오류.
#[derive(Debug, PartialEq, Eq)]
pub enum Utf8Error {
    /// `at` 위치의 바이트가 올바른 시작 바이트가 아니다.
    BadLead { at: usize },
    /// 이어지는 바이트(10xxxxxx)가 와야 할 자리에 다른 값.
    BadCont { at: usize },
    /// 끝에서 바이트가 모자란다.
    Truncated { at: usize },
    /// 최단 길이로 쓰지 않은 부호화(overlong). 보안상 거부한다.
    Overlong { at: usize },
    /// 서로게이트(U+D800..=U+DFFF) 또는 U+10FFFF 초과.
    BadScalar { at: usize },
}

/// 코드 포인트 하나를 UTF-8로 쓴다. 1–4바이트.
pub fn encode_utf8(c: char, out: &mut Vec<u8>) {
    let u = c as u32;
    if u < 0x80 {
        out.push(u as u8);
    } else if u < 0x800 {
        out.push(0xC0 | (u >> 6) as u8);
        out.push(0x80 | (u & 0x3F) as u8);
    } else if u < 0x1_0000 {
        out.push(0xE0 | (u >> 12) as u8);
        out.push(0x80 | ((u >> 6) & 0x3F) as u8);
        out.push(0x80 | (u & 0x3F) as u8);
    } else {
        out.push(0xF0 | (u >> 18) as u8);
        out.push(0x80 | ((u >> 12) & 0x3F) as u8);
        out.push(0x80 | ((u >> 6) & 0x3F) as u8);
        out.push(0x80 | (u & 0x3F) as u8);
    }
}

/// 엄격한 UTF-8 복호화. overlong·서로게이트·범위 초과를 거부한다.
/// 시간 O(n).
pub fn decode_utf8(b: &[u8]) -> Result<Vec<char>, Utf8Error> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let lead = b[i];
        let (n, init, min) = match lead {
            0x00..=0x7F => (1, lead as u32, 0),
            0xC0..=0xDF => (2, (lead & 0x1F) as u32, 0x80),
            0xE0..=0xEF => (3, (lead & 0x0F) as u32, 0x800),
            0xF0..=0xF7 => (4, (lead & 0x07) as u32, 0x1_0000),
            _ => return Err(Utf8Error::BadLead { at: i }),
        };
        if i + n > b.len() {
            return Err(Utf8Error::Truncated { at: i });
        }
        let mut u = init;
        for k in 1..n {
            let c = b[i + k];
            if c & 0xC0 != 0x80 {
                return Err(Utf8Error::BadCont { at: i + k });
            }
            u = (u << 6) | (c & 0x3F) as u32;
        }
        if u < min {
            return Err(Utf8Error::Overlong { at: i });
        }
        match char::from_u32(u) {
            Some(c) => out.push(c),
            None => return Err(Utf8Error::BadScalar { at: i }),
        }
        i += n;
    }
    Ok(out)
}

/// 코드 포인트 하나를 UTF-16 코드 단위로 쓴다(1개 또는 대리 쌍 2개).
pub fn encode_utf16(c: char, out: &mut Vec<u16>) {
    let u = c as u32;
    if u < 0x1_0000 {
        out.push(u as u16);
    } else {
        let v = u - 0x1_0000;
        out.push(0xD800 | (v >> 10) as u16);
        out.push(0xDC00 | (v & 0x3FF) as u16);
    }
}

/// UTF-16 복호화. 짝 없는 서로게이트는 `None`.
pub fn decode_utf16(w: &[u16]) -> Option<Vec<char>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < w.len() {
        let a = w[i] as u32;
        if (0xD800..0xDC00).contains(&a) {
            let b = *w.get(i + 1)? as u32;
            if !(0xDC00..0xE000).contains(&b) {
                return None;
            }
            let u = 0x1_0000 + ((a - 0xD800) << 10) + (b - 0xDC00);
            out.push(char::from_u32(u)?);
            i += 2;
        } else {
            out.push(char::from_u32(a)?);
            i += 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn known_bytes() {
        let mut v = Vec::new();
        for c in ['A', 'é', '한', '😀'] {
            encode_utf8(c, &mut v);
        }
        assert_eq!(
            v,
            [0x41, 0xC3, 0xA9, 0xED, 0x95, 0x9C, 0xF0, 0x9F, 0x98, 0x80]
        );
        let mut w = Vec::new();
        encode_utf16('😀', &mut w);
        assert_eq!(w, [0xD83D, 0xDE00]);
    }

    #[test]
    fn rejects_malformed() {
        use Utf8Error::*;
        assert_eq!(decode_utf8(&[0xC0, 0xAF]), Err(Overlong { at: 0 }));
        assert_eq!(
            decode_utf8(&[0xED, 0xA0, 0x80]),
            Err(BadScalar { at: 0 })
        );
        assert_eq!(decode_utf8(&[0xE2, 0x82]), Err(Truncated { at: 0 }));
        assert_eq!(decode_utf8(&[0x80]), Err(BadLead { at: 0 }));
        assert_eq!(
            decode_utf8(&[0xE2, 0x28, 0xA1]),
            Err(BadCont { at: 1 })
        );
        assert_eq!(
            decode_utf8(&[0xF4, 0x90, 0x80, 0x80]),
            Err(BadScalar { at: 0 })
        );
        assert_eq!(decode_utf16(&[0xD800]), None);
        assert_eq!(decode_utf16(&[0xDC00, 0x41]), None);
    }

    fn rand_char(r: &mut Rng) -> char {
        loop {
            let u = match r.below(4) {
                0 => r.below(0x80),
                1 => r.below(0x800),
                2 => r.below(0x1_0000),
                _ => r.below(0x11_0000),
            } as u32;
            if let Some(c) = char::from_u32(u) {
                return c;
            }
        }
    }

    #[test]
    fn random_against_std() {
        let mut rng = Rng::new(9);
        for _ in 0..2_000 {
            let s: String =
                (0..rng.below(20)).map(|_| rand_char(&mut rng)).collect();
            let mut v = Vec::new();
            let mut w = Vec::new();
            for c in s.chars() {
                encode_utf8(c, &mut v);
                encode_utf16(c, &mut w);
            }
            assert_eq!(v, s.as_bytes());
            let w2: Vec<u16> = s.encode_utf16().collect();
            assert_eq!(w, w2);
            let cs: Vec<char> = s.chars().collect();
            assert_eq!(decode_utf8(&v).unwrap(), cs);
            assert_eq!(decode_utf16(&w).unwrap(), cs);
        }
    }

    #[test]
    fn random_bytes_agree_with_std() {
        let mut rng = Rng::new(77);
        for _ in 0..50_000 {
            let n = rng.below(6) as usize;
            let b: Vec<u8> = (0..n).map(|_| rng.next() as u8).collect();
            let mine = decode_utf8(&b).ok();
            let std = std::str::from_utf8(&b)
                .ok()
                .map(|s| s.chars().collect::<Vec<_>>());
            assert_eq!(mine, std, "{b:x?}");
        }
    }
}
