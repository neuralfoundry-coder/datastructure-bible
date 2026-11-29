//! 정수 키를 `m`개 버킷으로 보내는 고전 해시.

/// 나눗셈법: k mod m. m은 2의 거듭제곱에서 먼 소수가 좋다. O(1).
pub fn division(k: u64, m: u64) -> u64 {
    k % m
}

/// 2^64 / 황금비. 크누스가 권한 곱셈 상수.
pub const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// 곱셈법(피보나치 해싱): (k * A mod 2^64)의 상위 `bits` 비트.
/// 버킷 수는 2^bits. 1 <= bits <= 64. O(1).
pub fn fibonacci(k: u64, bits: u32) -> u64 {
    assert!((1..=64).contains(&bits));
    k.wrapping_mul(GOLDEN) >> (64 - bits)
}

/// 비트를 고루 섞는 64비트 최종 혼합(MurmurHash3의 fmix64).
/// 전단사이므로 서로 다른 입력은 서로 다른 출력을 낸다.
pub fn fmix64(mut k: u64) -> u64 {
    k ^= k >> 33;
    k = k.wrapping_mul(0xff51_afd7_ed55_8ccd);
    k ^= k >> 33;
    k = k.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    k ^= k >> 33;
    k
}

/// 버킷별 개수를 센다. 분포 실험용.
pub fn histogram(
    keys: impl Iterator<Item = u64>,
    m: usize,
    h: impl Fn(u64) -> u64,
) -> Vec<usize> {
    let mut c = vec![0; m];
    for k in keys {
        c[h(k) as usize] += 1;
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn division_with_power_of_two_is_bad() {
        // 키가 모두 16의 배수이면 m = 16 에서 한 버킷에 몰린다.
        let keys = (0..1000u64).map(|i| i * 16);
        let h = histogram(keys, 16, |k| division(k, 16));
        assert_eq!(h[0], 1000);
        // 소수 m = 17 이면 고르게 퍼진다.
        let keys = (0..1000u64).map(|i| i * 16);
        let h = histogram(keys, 17, |k| division(k, 17));
        assert!(h.iter().all(|&c| (55..=65).contains(&c)));
    }

    #[test]
    fn fibonacci_spreads_strided_keys() {
        let keys = (0..1024u64).map(|i| i * 1024);
        let h = histogram(keys, 64, |k| fibonacci(k, 6));
        assert!(h.iter().all(|&c| c > 0 && c < 40));
        assert_eq!(fibonacci(0, 64), 0);
    }

    #[test]
    fn fmix64_avalanche() {
        // 입력 1비트를 바꾸면 출력 비트의 절반 정도가 바뀌어야 한다.
        let mut r = XorShift(99);
        let mut total = 0u64;
        let trials = 2000;
        for _ in 0..trials {
            let x = r.next_u64();
            let bit = r.next_u64() % 64;
            let d = fmix64(x) ^ fmix64(x ^ (1 << bit));
            total += d.count_ones() as u64;
        }
        let avg = total as f64 / trials as f64;
        assert!((30.0..34.0).contains(&avg), "평균 {avg}");
    }
}
