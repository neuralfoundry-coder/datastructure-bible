//! 47장: 현대 근사 멤버십 필터.
//!
//! - [`CuckooFilter`]: 동적, 삭제 지원
//! - [`Xor8`], [`Ribbon8`]: 정적, 공간 효율
//! - [`QuotientFilter`]: 동적, 연속 메모리, 병합·크기 조정에 유리

pub mod cuckoo;
pub mod hash;
pub mod quotient;
pub mod ribbon;
pub mod xor;

pub use cuckoo::{CuckooFilter, Full};
pub use quotient::QuotientFilter;
pub use ribbon::Ribbon8;
pub use xor::Xor8;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::XorShift;
    use std::collections::{HashMap, HashSet};

    fn keys(n: usize, seed: u64) -> Vec<u64> {
        let mut r = XorShift(seed);
        (0..n).map(|_| r.next_u64()).collect()
    }

    fn fp_rate(q: impl Fn(&u64) -> bool, set: &HashSet<u64>) -> f64 {
        let mut r = XorShift(31337);
        let t = 200_000;
        let mut fp = 0;
        for _ in 0..t {
            let y = r.next_u64();
            if !set.contains(&y) && q(&y) {
                fp += 1;
            }
        }
        fp as f64 / t as f64
    }

    /// 넣기·빼기를 HashMap 다중집합과 무작위로 비교한다.
    #[test]
    fn cuckoo_random_against_multiset() {
        let mut f = CuckooFilter::new(20_000, 7);
        let mut ms: HashMap<u64, u32> = HashMap::new();
        let mut r = XorShift(5);
        for _ in 0..60_000 {
            let x = r.next_u64() % 8000;
            if r.next_u64() % 3 == 0 {
                if let Some(c) = ms.get_mut(&x) {
                    assert!(f.remove(&x));
                    *c -= 1;
                    if *c == 0 {
                        ms.remove(&x);
                    }
                }
            } else if f.insert(&x).is_ok() {
                *ms.entry(x).or_insert(0) += 1;
            }
        }
        assert_eq!(f.len(), ms.values().sum::<u32>() as usize);
        for x in ms.keys() {
            assert!(f.contains(x), "거짓 음성 {x}");
        }
    }

    #[test]
    fn cuckoo_fills_to_high_load_and_fails_cleanly() {
        let mut f = CuckooFilter::new(1 << 14, 11);
        let mut ok = HashSet::new();
        for x in keys(20_000, 3) {
            match f.insert(&x) {
                Ok(()) => {
                    ok.insert(x);
                }
                Err(Full) => break,
            }
        }
        assert!(f.load_factor() > 0.9, "적재율 {}", f.load_factor());
        // 실패한 삽입이 기존 원소를 잃지 않았다.
        assert!(ok.iter().all(|x| f.contains(x)));
        let rate = fp_rate(|y| f.contains(y), &ok);
        // 이론 상한 2b/2^16 ≈ 0.012%
        assert!(rate < 0.0005, "거짓 양성률 {rate}");
    }

    #[test]
    fn xor_and_ribbon_against_hashset() {
        for n in [0usize, 1, 2, 10, 1000, 50_000] {
            let ks = keys(n, n as u64 + 1);
            let set: HashSet<u64> = ks.iter().copied().collect();
            let x = Xor8::build(&ks);
            let rb = Ribbon8::build(&ks, 0.08);
            assert!(ks.iter().all(|k| x.contains(k) && rb.contains(k)));
            if n == 50_000 {
                let rx = fp_rate(|y| x.contains(y), &set);
                let rr = fp_rate(|y| rb.contains(y), &set);
                assert!((rx - 1.0 / 256.0).abs() < 0.0015, "xor {rx}");
                assert!((rr - 1.0 / 256.0).abs() < 0.0015, "ribbon {rr}");
                let bx = x.size_in_bytes() as f64 * 8.0 / n as f64;
                let br = rb.size_in_bytes() as f64 * 8.0 / n as f64;
                assert!(bx < 10.0 && br < 8.8, "{bx} {br}");
            }
        }
    }

    #[test]
    fn xor_handles_duplicates_and_strings() {
        let words = ["사과", "배", "사과", "포도", "배"];
        let f = Xor8::build(&words);
        assert!(words.iter().all(|w| f.contains(w)));
    }

    /// 쿼션트 필터는 지문 수준에서 정확한 집합이므로, 지문 집합을
    /// HashSet 으로 따로 관리하면 답이 정확히 같아야 한다.
    #[test]
    fn quotient_exact_on_fingerprints() {
        let mut f = QuotientFilter::new(12, 6, 77);
        let mut fps = HashSet::new();
        let mut r = XorShift(8);
        for _ in 0..3500 {
            let x = r.next_u64() % 100_000;
            let new = fps.insert(f.fingerprint(&x));
            assert_eq!(f.insert(&x), new);
            assert_eq!(f.len(), fps.len());
        }
        for _ in 0..50_000 {
            let y = r.next_u64() % 200_000;
            assert_eq!(f.contains(&y), fps.contains(&f.fingerprint(&y)));
        }
    }

    #[test]
    fn quotient_wraps_around_the_end() {
        // 몫이 모두 큰 쪽으로 몰리도록 작은 표를 꽉 채운다.
        let mut f = QuotientFilter::new(4, 8, 1);
        let mut fps = HashSet::new();
        let mut x = 0u64;
        while f.len() < 16 {
            let new = fps.insert(f.fingerprint(&x));
            assert_eq!(f.insert(&x), new);
            x += 1;
        }
        for y in 0..x {
            assert!(f.contains(&y));
        }
    }
}
