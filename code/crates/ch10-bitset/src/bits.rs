//! 자주 쓰는 비트 트릭. 모두 O(1)이다.

/// 가장 낮은 1 비트만 남긴다. 0이면 0.
pub fn lowest_one(x: u64) -> u64 {
    x & x.wrapping_neg()
}

/// 가장 낮은 1 비트를 지운다.
pub fn clear_lowest(x: u64) -> u64 {
    x & x.wrapping_sub(1)
}

/// 2의 거듭제곱인지 검사한다(0은 아니다).
pub fn is_pow2(x: u64) -> bool {
    x != 0 && clear_lowest(x) == 0
}

/// 하드웨어 명령 없이 1의 개수를 센다(SWAR 방식).
pub fn popcount_swar(mut x: u64) -> u32 {
    x -= (x >> 1) & 0x5555_5555_5555_5555;
    x = (x & 0x3333_3333_3333_3333) + ((x >> 2) & 0x3333_3333_3333_3333);
    x = (x + (x >> 4)) & 0x0f0f_0f0f_0f0f_0f0f;
    (x.wrapping_mul(0x0101_0101_0101_0101) >> 56) as u32
}

/// 한 워드 안에서 k번째(0부터) 1 비트의 위치를 찾는다.
/// 1 비트가 k+1개 미만이면 None. O(워드 안 1의 개수).
pub fn select_in_word(mut x: u64, k: u32) -> Option<u32> {
    for _ in 0..k {
        if x == 0 {
            return None;
        }
        x = clear_lowest(x);
    }
    if x == 0 {
        None
    } else {
        Some(x.trailing_zeros())
    }
}

/// 부분집합 `mask`의 모든 부분집합을 큰 것부터 나열한다.
/// 결과 길이는 2^popcount(mask).
pub fn submasks(mask: u64) -> Vec<u64> {
    let mut out = Vec::new();
    let mut s = mask;
    loop {
        out.push(s);
        if s == 0 {
            break;
        }
        s = (s - 1) & mask;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn tricks_on_edges() {
        assert_eq!(lowest_one(0), 0);
        assert_eq!(lowest_one(0b1011_0000), 0b1_0000);
        assert_eq!(clear_lowest(0b1011_0000), 0b1010_0000);
        assert!(is_pow2(1) && is_pow2(1 << 63));
        assert!(!is_pow2(0) && !is_pow2(6));
        assert_eq!(select_in_word(0b1010, 0), Some(1));
        assert_eq!(select_in_word(0b1010, 1), Some(3));
        assert_eq!(select_in_word(0b1010, 2), None);
        assert_eq!(submasks(0b101), vec![0b101, 0b100, 0b001, 0]);
    }

    #[test]
    fn swar_matches_hardware() {
        let mut r = XorShift(7);
        for _ in 0..10_000 {
            let x = r.next_u64();
            assert_eq!(popcount_swar(x), x.count_ones());
        }
        assert_eq!(popcount_swar(u64::MAX), 64);
    }
}
