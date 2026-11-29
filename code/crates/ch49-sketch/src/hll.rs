//! 하이퍼로그로그(HyperLogLog). 레지스터 m = 2^p 개, 각 1바이트.

use crate::hash_with_seed;
use std::hash::Hash;

/// 서로 다른 원소 수를 추정하는 스케치.
///
/// 상대 표준 오차는 약 1.04 / sqrt(m) 이다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HyperLogLog {
    p: u32,
    seed: u64,
    regs: Vec<u8>,
}

impl HyperLogLog {
    /// 정밀도 `p`(4..=16)로 만든다. 메모리 2^p 바이트.
    pub fn new(p: u32, seed: u64) -> Self {
        assert!((4..=16).contains(&p), "p는 4..=16");
        HyperLogLog {
            p,
            seed,
            regs: vec![0; 1 << p],
        }
    }

    /// 레지스터 수 m.
    pub fn m(&self) -> usize {
        self.regs.len()
    }

    /// 원소 하나를 넣는다. O(1).
    pub fn add<T: Hash + ?Sized>(&mut self, x: &T) {
        self.add_hash(hash_with_seed(x, self.seed));
    }

    /// 이미 계산된 64비트 해시를 넣는다. O(1).
    pub fn add_hash(&mut self, h: u64) {
        let idx = (h >> (64 - self.p)) as usize;
        let w = h << self.p;
        let cap = 64 - self.p + 1;
        let rho = if w == 0 {
            cap
        } else {
            (w.leading_zeros() + 1).min(cap)
        };
        let r = &mut self.regs[idx];
        if rho as u8 > *r {
            *r = rho as u8;
        }
    }

    fn alpha(m: f64) -> f64 {
        match m as usize {
            16 => 0.673,
            32 => 0.697,
            64 => 0.709,
            _ => 0.7213 / (1.0 + 1.079 / m),
        }
    }

    /// 카디널리티 추정값. O(m).
    pub fn estimate(&self) -> f64 {
        let m = self.m() as f64;
        let mut sum = 0.0;
        let mut zeros = 0usize;
        for &r in &self.regs {
            sum += 2f64.powi(-(r as i32));
            if r == 0 {
                zeros += 1;
            }
        }
        let e = Self::alpha(m) * m * m / sum;
        if e <= 2.5 * m && zeros > 0 {
            // 작은 범위: 선형 계수(linear counting)
            m * (m / zeros as f64).ln()
        } else {
            e
        }
    }

    /// 합집합 스케치로 합친다(레지스터별 최댓값). O(m).
    pub fn merge(&mut self, other: &Self) {
        assert_eq!(self.p, other.p, "정밀도가 같아야 한다");
        assert_eq!(self.seed, other.seed, "seed가 같아야 한다");
        for (a, &b) in self.regs.iter_mut().zip(&other.regs) {
            *a = (*a).max(b);
        }
    }

    /// 레지스터 읽기(직렬화·시각화용).
    pub fn registers(&self) -> &[u8] {
        &self.regs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn empty_is_zero() {
        let h = HyperLogLog::new(10, 1);
        assert_eq!(h.estimate(), 0.0);
    }

    #[test]
    fn duplicates_do_not_count() {
        let mut h = HyperLogLog::new(12, 7);
        for _ in 0..1000 {
            for i in 0..100u32 {
                h.add(&i);
            }
        }
        let e = h.estimate();
        assert!((e - 100.0).abs() < 5.0, "e = {e}");
    }

    #[test]
    fn error_within_three_sigma() {
        for &n in &[1_000u64, 50_000, 300_000] {
            let mut h = HyperLogLog::new(12, 42);
            let mut exact = HashSet::new();
            let mut s = 1u64;
            for _ in 0..n {
                s = crate::mix64(s);
                let v = s % (n * 4);
                h.add(&v);
                exact.insert(v);
            }
            let truth = exact.len() as f64;
            let rel = (h.estimate() - truth).abs() / truth;
            let sigma = 1.04 / (h.m() as f64).sqrt();
            assert!(rel < 3.0 * sigma, "n={n} rel={rel}");
        }
    }

    #[test]
    fn merge_equals_union() {
        let mut a = HyperLogLog::new(11, 3);
        let mut b = HyperLogLog::new(11, 3);
        let mut u = HyperLogLog::new(11, 3);
        for i in 0..20_000u32 {
            if i % 3 != 0 {
                a.add(&i);
            }
            if i % 2 == 0 {
                b.add(&i);
            }
            if i % 3 != 0 || i % 2 == 0 {
                u.add(&i);
            }
        }
        a.merge(&b);
        assert_eq!(a, u);
    }
}
