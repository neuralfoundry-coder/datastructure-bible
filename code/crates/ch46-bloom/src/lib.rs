//! 46장: 블룸 필터와 변형들.
//!
//! - [`BloomFilter`]: 표준 블룸 필터(이중 해싱)
//! - [`CountingBloom`]: 4비트 계수형, 삭제 지원
//! - [`PartitionedBloom`], [`BlockedBloom`]: 분할형, 블록형

pub mod bloom;
pub mod counting;
pub mod hash;
pub mod partitioned;

pub use bloom::{
    false_positive_rate, optimal_bits, optimal_hashes, BloomFilter,
};
pub use counting::CountingBloom;
pub use partitioned::{BlockedBloom, PartitionedBloom};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::XorShift;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn parameters_match_formulas() {
        // n = 1000, p = 1% 이면 m ≈ 9586, k ≈ 7
        let m = optimal_bits(1000, 0.01);
        assert_eq!(m, 9586);
        assert_eq!(optimal_hashes(m, 1000), 7);
        let p = false_positive_rate(m, 1000, 7);
        assert!((p - 0.01).abs() < 0.001, "p = {p}");
    }

    #[test]
    fn empty_filter_says_no() {
        let f: BloomFilter<str> = BloomFilter::new(64, 3, 1);
        assert!(!f.contains("anything"));
        assert_eq!(f.ones(), 0);
    }

    #[test]
    fn tiny_filter_still_has_no_false_negative() {
        let mut f = BloomFilter::new(1, 1, 7);
        for i in 0..100u32 {
            f.insert(&i);
        }
        assert!((0..100u32).all(|i| f.contains(&i)));
    }

    /// 무작위 연산을 HashSet 과 비교: 거짓 음성 0, 거짓 양성률은
    /// 이론값의 1.5배 이내.
    #[test]
    fn random_against_hashset() {
        let mut rng = XorShift(0xdead_beef);
        let n = 20_000;
        let mut f = BloomFilter::with_rate(n, 0.01, 42);
        let mut set = HashSet::new();
        for _ in 0..n {
            let x = rng.next_u64();
            f.insert(&x);
            set.insert(x);
        }
        for x in &set {
            assert!(f.contains(x), "거짓 음성");
        }
        let trials = 100_000;
        let mut fp = 0;
        for _ in 0..trials {
            let y = rng.next_u64();
            if !set.contains(&y) && f.contains(&y) {
                fp += 1;
            }
        }
        let rate = fp as f64 / trials as f64;
        assert!(rate < 0.015, "거짓 양성률 {rate}");
        let est = f.estimate_len();
        assert!((est - n as f64).abs() < n as f64 * 0.05);
    }

    #[test]
    fn union_is_bitwise_or() {
        let mut a = BloomFilter::new(4096, 4, 9);
        let mut b = BloomFilter::new(4096, 4, 9);
        for i in 0..100u64 {
            a.insert(&i);
            b.insert(&(i + 1000));
        }
        a.union_with(&b);
        assert!((0..100u64).all(|i| a.contains(&i)));
        assert!((1000..1100u64).all(|i| a.contains(&i)));
    }

    /// 무작위 넣기·빼기를 HashMap 다중집합과 비교한다.
    #[test]
    fn counting_random_against_multiset() {
        let mut rng = XorShift(12345);
        let mut f = CountingBloom::new(40_000, 5, 3);
        let mut ms: HashMap<u64, u32> = HashMap::new();
        for _ in 0..50_000 {
            let x = rng.next_u64() % 3000;
            if rng.next_u64() % 3 == 0 {
                if let Some(c) = ms.get_mut(&x) {
                    assert!(f.remove(&x));
                    *c -= 1;
                    if *c == 0 {
                        ms.remove(&x);
                    }
                }
            } else {
                f.insert(&x);
                *ms.entry(x).or_insert(0) += 1;
            }
            if let Some(&c) = ms.get(&x) {
                assert!(f.contains(&x));
                assert!(f.estimate_count(&x) as u32 >= c.min(15));
            }
        }
        for x in ms.keys() {
            assert!(f.contains(x), "삭제 뒤 거짓 음성");
        }
    }

    #[test]
    fn counting_remove_absent_is_refused() {
        let mut f: CountingBloom<str> = CountingBloom::new(100, 3, 0);
        f.insert("a");
        assert!(!f.remove("zzz") || f.contains("a"));
        assert!(f.remove("a"));
        assert!(!f.contains("a"));
    }

    #[test]
    fn counter_saturates_without_wrapping() {
        let mut f = CountingBloom::new(8, 2, 0);
        for _ in 0..40 {
            f.insert(&1u8);
        }
        assert_eq!(f.estimate_count(&1u8), 15);
        for _ in 0..40 {
            f.remove(&1u8);
        }
        assert!(f.contains(&1u8), "포화 카운터는 줄지 않는다");
    }

    fn fp_rate<F: Fn(&u64) -> bool>(q: F, set: &HashSet<u64>) -> f64 {
        let mut rng = XorShift(777);
        let mut fp = 0;
        let t = 100_000;
        for _ in 0..t {
            let y = rng.next_u64();
            if !set.contains(&y) && q(&y) {
                fp += 1;
            }
        }
        fp as f64 / t as f64
    }

    #[test]
    fn partitioned_and_blocked_behave() {
        let mut rng = XorShift(99);
        let n = 10_000;
        let mut p = PartitionedBloom::new(n * 10 / 7, 7, 5);
        let mut b = BlockedBloom::new(n * 10 / 512 + 1, 7, 5);
        let mut set = HashSet::new();
        for _ in 0..n {
            let x = rng.next_u64();
            p.insert(&x);
            b.insert(&x);
            set.insert(x);
        }
        assert!(set.iter().all(|x| p.contains(x) && b.contains(x)));
        let rp = fp_rate(|y| p.contains(y), &set);
        let rb = fp_rate(|y| b.contains(y), &set);
        // 10 비트/원소: 표준 이론 ≈ 0.82%
        assert!(rp < 0.012, "분할형 {rp}");
        assert!(rb < 0.020, "블록형 {rb}");
    }
}
