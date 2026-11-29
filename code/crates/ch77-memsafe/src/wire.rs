//! 길이 필드를 믿지 않는 파서.
//!
//! 2014년 하트블리드(CVE-2014-0160)는 TLS 하트비트 메시지의
//! "페이로드 길이" 필드를 실제 받은 바이트 수와 비교하지 않고 그만큼
//! 복사해 돌려준 버그였다. 여기서는 같은 메시지 형식을 안전하게 읽는다.
//!
//! 하트비트 메시지: [종류 1B][페이로드 길이 2B, 빅엔디언][페이로드][패딩]
//! RFC 6520: 패딩은 16바이트 이상, 길이가 맞지 않으면 조용히 버린다.

#[derive(Debug, PartialEq, Eq)]
pub enum WireError {
    /// 버퍼가 머리말보다 짧다.
    Truncated,
    /// 선언한 길이 + 최소 패딩이 실제 메시지를 넘는다.
    LengthMismatch { claimed: usize, actual: usize },
    /// 개수 필드가 남은 바이트로 담을 수 있는 수보다 크다.
    TooManyItems { claimed: u32, max_possible: usize },
}

const MIN_PADDING: usize = 16;

/// 하트비트 요청에서 페이로드 조각을 꺼낸다. 복사하지 않고 빌린다.
/// 반환된 슬라이스는 `msg` 안에 있음이 타입으로 보장된다. O(1).
pub fn heartbeat_payload(msg: &[u8]) -> Result<&[u8], WireError> {
    let [_kind, hi, lo, rest @ ..] = msg else {
        return Err(WireError::Truncated);
    };
    let claimed = u16::from_be_bytes([*hi, *lo]) as usize;
    // 하트블리드의 C 코드에는 바로 이 비교가 없었다.
    if claimed + MIN_PADDING > rest.len() {
        return Err(WireError::LengthMismatch {
            claimed,
            actual: rest.len().saturating_sub(MIN_PADDING),
        });
    }
    Ok(&rest[..claimed])
}

/// [개수 u32 BE][원소 u16 BE × 개수] 형식을 읽는다.
/// 개수 필드만 보고 `Vec::with_capacity(count)` 를 하면 4바이트짜리
/// 조작된 메시지 하나로 수십 GB를 할당하게 만들 수 있다.
/// 그래서 남은 바이트로 가능한 최대 개수를 먼저 계산한다. O(개수).
pub fn decode_u16_list(buf: &[u8]) -> Result<Vec<u16>, WireError> {
    let [a, b, c, d, rest @ ..] = buf else {
        return Err(WireError::Truncated);
    };
    let claimed = u32::from_be_bytes([*a, *b, *c, *d]);
    let max_possible = rest.len() / 2;
    if claimed as usize > max_possible {
        return Err(WireError::TooManyItems {
            claimed,
            max_possible,
        });
    }
    let out = rest
        .chunks_exact(2)
        .take(claimed as usize)
        .map(|p| u16::from_be_bytes([p[0], p[1]]))
        .collect();
    Ok(out)
}

/// 원소 `count`개, 원소당 `size`바이트의 버퍼 크기.
/// 곱이 넘치면 None. C의 `malloc(count * size)` 넘침 버그를 막는다.
pub fn alloc_size(count: usize, size: usize) -> Option<usize> {
    count
        .checked_mul(size)
        .filter(|&n| n <= isize::MAX as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hb(claimed: u16, payload: &[u8], pad: usize) -> Vec<u8> {
        let mut m = vec![1];
        m.extend_from_slice(&claimed.to_be_bytes());
        m.extend_from_slice(payload);
        m.extend(std::iter::repeat(0xAA).take(pad));
        m
    }

    #[test]
    fn honest_heartbeat() {
        let m = hb(4, b"bird", 16);
        assert_eq!(heartbeat_payload(&m), Ok(&b"bird"[..]));
    }

    #[test]
    fn heartbleed_request_rejected() {
        // 4바이트를 보내고 64KB 가까이 돌려 달라고 한다.
        let m = hb(0xFFFF, b"bird", 16);
        assert_eq!(
            heartbeat_payload(&m),
            Err(WireError::LengthMismatch {
                claimed: 65535,
                actual: 4
            })
        );
        assert_eq!(heartbeat_payload(&[1, 0]), Err(WireError::Truncated));
        let short_pad = hb(4, b"bird", 15);
        assert!(heartbeat_payload(&short_pad).is_err());
    }

    #[test]
    fn every_prefix_is_safe() {
        // 모든 잘린 입력에서 패닉 없이 오류나 올바른 값을 낸다.
        let m = hb(5, b"hello", 20);
        for n in 0..=m.len() {
            let _ = heartbeat_payload(&m[..n]);
            let _ = decode_u16_list(&m[..n]);
        }
    }

    #[test]
    fn list_count_bomb_rejected() {
        let mut m = u32::MAX.to_be_bytes().to_vec();
        m.extend_from_slice(&[0, 1, 0, 2]);
        assert_eq!(
            decode_u16_list(&m),
            Err(WireError::TooManyItems {
                claimed: u32::MAX,
                max_possible: 2
            })
        );
        let mut ok = 2u32.to_be_bytes().to_vec();
        ok.extend_from_slice(&[0, 1, 0, 2, 9]);
        assert_eq!(decode_u16_list(&ok), Ok(vec![1, 2]));
    }

    #[test]
    fn alloc_size_overflow() {
        assert_eq!(alloc_size(10, 8), Some(80));
        assert_eq!(alloc_size(usize::MAX / 2, 4), None);
        assert_eq!(alloc_size(0, usize::MAX), Some(0));
    }
}
