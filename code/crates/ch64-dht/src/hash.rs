//! 해시 함수 모음. 표준 라이브러리만 쓴다.

/// splitmix64 최종화 함수. 64비트를 고르게 섞는다. O(1).
pub fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 바이트열의 64비트 해시(FNV-1a 뒤에 mix64). O(길이).
pub fn hash64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    mix64(h)
}

/// 램핑–비치의 점프 일관 해시(2014). 키를 0..buckets 중
/// 하나로 보낸다. 기대 O(log buckets), 메모리 O(1).
pub fn jump_hash(mut key: u64, buckets: u32) -> u32 {
    assert!(buckets > 0, "버킷은 1개 이상");
    let mut b: i64 = -1;
    let mut j: i64 = 0;
    while j < buckets as i64 {
        b = j;
        key = key.wrapping_mul(2_862_933_555_777_941_757).wrapping_add(1);
        let r = ((key >> 33) + 1) as f64;
        j = ((b + 1) as f64 * ((1u64 << 31) as f64 / r)) as i64;
    }
    b as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_moves_only_to_new_bucket() {
        // 버킷을 n -> n+1 로 늘리면 키는 그대로이거나 n 으로만 간다.
        for k in 0..20_000u64 {
            let key = mix64(k);
            for n in 1..40u32 {
                let a = jump_hash(key, n);
                let b = jump_hash(key, n + 1);
                assert!(a < n);
                assert!(b == a || b == n);
            }
        }
    }

    #[test]
    fn jump_is_balanced() {
        let n = 10u32;
        let mut cnt = [0usize; 10];
        for k in 0..100_000u64 {
            cnt[jump_hash(mix64(k), n) as usize] += 1;
        }
        for c in cnt {
            assert!((9_000..11_000).contains(&c), "{c}");
        }
    }
}
