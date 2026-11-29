//! 압축 폭탄을 막는 RLE 해제기.
//!
//! 형식: (반복 횟수 u16 LE, 바이트) 쌍의 나열. 3바이트로 65535바이트를
//! 만들 수 있으므로 압축비가 최대 21845배다. 중첩 압축이나 겹치는
//! 참조를 쓰는 실제 형식(zip, gzip)은 훨씬 더 크다.
//! 방어: 출력 상한과 압축비 상한을 *쓰기 전에* 검사한다.

#[derive(Debug, PartialEq, Eq)]
pub enum BombError {
    Truncated,
    OutputLimit { limit: usize },
    RatioLimit { ratio: usize },
}

pub struct Limits {
    pub max_output: usize,
    pub max_ratio: usize,
}

pub fn rle_encode(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        let mut n = 1usize;
        while i + n < data.len()
            && data[i + n] == b
            && n < u16::MAX as usize
        {
            n += 1;
        }
        out.extend_from_slice(&(n as u16).to_le_bytes());
        out.push(b);
        i += n;
    }
    out
}

/// O(출력 길이). 상한을 넘는 출력은 한 바이트도 만들지 않는다.
pub fn rle_decode(src: &[u8], lim: &Limits) -> Result<Vec<u8>, BombError> {
    if src.len() % 3 != 0 {
        return Err(BombError::Truncated);
    }
    // 1단계: 출력 크기를 먼저 계산한다(할당 전에 거부).
    let mut total: usize = 0;
    for c in src.chunks_exact(3) {
        let n = u16::from_le_bytes([c[0], c[1]]) as usize;
        total = total.saturating_add(n);
        if total > lim.max_output {
            return Err(BombError::OutputLimit {
                limit: lim.max_output,
            });
        }
    }
    let ratio = total / src.len().max(1);
    if ratio > lim.max_ratio {
        return Err(BombError::RatioLimit { ratio });
    }
    // 2단계: 검증된 크기로 한 번만 할당한다.
    let mut out = Vec::with_capacity(total);
    for c in src.chunks_exact(3) {
        let n = u16::from_le_bytes([c[0], c[1]]) as usize;
        out.extend(std::iter::repeat(c[2]).take(n));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIM: Limits = Limits {
        max_output: 1 << 20,
        max_ratio: 1000,
    };

    #[test]
    fn roundtrip_random() {
        let mut x = 1u64;
        for len in 0..300 {
            let data: Vec<u8> = (0..len)
                .map(|_| {
                    x = x.wrapping_mul(6364136223846793005).wrapping_add(3);
                    (x >> 62) as u8 // 0..4 → 같은 바이트가 자주 이어진다
                })
                .collect();
            assert_eq!(rle_decode(&rle_encode(&data), &LIM), Ok(data));
        }
    }

    #[test]
    fn bombs_rejected_before_allocation() {
        let bomb: Vec<u8> = (0..1000).flat_map(|_| [255, 255, 0]).collect();
        assert_eq!(
            rle_decode(&bomb, &LIM),
            Err(BombError::OutputLimit { limit: 1 << 20 })
        );
        let small = [255u8, 255, 0];
        assert_eq!(
            rle_decode(&small, &LIM),
            Err(BombError::RatioLimit { ratio: 21845 })
        );
        assert_eq!(rle_decode(&[1, 0], &LIM), Err(BombError::Truncated));
        assert_eq!(rle_decode(&[], &LIM), Ok(vec![]));
    }
}
