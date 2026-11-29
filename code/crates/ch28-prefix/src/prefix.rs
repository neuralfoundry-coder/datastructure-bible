//! 1차원 누적 합과 차분 배열.

use std::ops::{Add, Range, Sub};

/// 누적 합에 쓸 수 있는 값: 항등원(0)과 덧셈·뺄셈(역원)이 있다.
pub trait Group: Copy + Add<Output = Self> + Sub<Output = Self> {
    /// 항등원.
    fn zero() -> Self;
}

macro_rules! impl_group {
    ($($t:ty),*) => {
        $(impl Group for $t {
            fn zero() -> Self {
                0 as $t
            }
        })*
    };
}
impl_group!(i32, i64, i128, isize, f64);

/// 정적 배열의 누적 합. `p[i] = a[0] + ... + a[i-1]`, `p[0] = 0`.
#[derive(Debug, Clone)]
pub struct PrefixSum<T> {
    p: Vec<T>,
}

impl<T: Group> PrefixSum<T> {
    /// 만들기: O(n) 시간, O(n) 공간.
    pub fn new(a: &[T]) -> Self {
        let mut p = Vec::with_capacity(a.len() + 1);
        p.push(T::zero());
        for &x in a {
            let last = *p.last().unwrap();
            p.push(last + x);
        }
        PrefixSum { p }
    }

    /// 원래 배열의 길이.
    pub fn len(&self) -> usize {
        self.p.len() - 1
    }

    /// 비어 있는가.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 반열린 구간 `[l, r)`의 합: O(1).
    ///
    /// # Panics
    /// `l > r` 또는 `r > len()`이면 패닉한다.
    pub fn sum(&self, r: Range<usize>) -> T {
        assert!(r.start <= r.end && r.end <= self.len(), "구간 오류");
        self.p[r.end] - self.p[r.start]
    }

    /// 누적 합 배열 자체 (길이 n+1).
    pub fn raw(&self) -> &[T] {
        &self.p
    }
}

/// 차분 배열: 구간 덧셈을 O(1)에 기록하고, 마지막에 O(n)으로 복원한다.
#[derive(Debug, Clone)]
pub struct Difference<T> {
    d: Vec<T>,
}

impl<T: Group> Difference<T> {
    /// 초기 배열 `a`에서 시작한다: `d[i] = a[i] - a[i-1]`. O(n).
    pub fn from_slice(a: &[T]) -> Self {
        let mut d = vec![T::zero(); a.len() + 1];
        let mut prev = T::zero();
        for (i, &x) in a.iter().enumerate() {
            d[i] = x - prev;
            prev = x;
        }
        Difference { d }
    }

    /// 모두 0인 길이 `n` 배열에서 시작한다.
    pub fn zeros(n: usize) -> Self {
        Difference {
            d: vec![T::zero(); n + 1],
        }
    }

    /// `[l, r)`의 모든 원소에 `v`를 더한다: O(1).
    pub fn add(&mut self, r: Range<usize>, v: T) {
        assert!(r.start <= r.end && r.end + 1 <= self.d.len());
        self.d[r.start] = self.d[r.start] + v;
        self.d[r.end] = self.d[r.end] - v;
    }

    /// 차분을 누적해 현재 배열을 복원한다: O(n).
    pub fn build(&self) -> Vec<T> {
        let n = self.d.len() - 1;
        let mut out = Vec::with_capacity(n);
        let mut acc = T::zero();
        for &x in &self.d[..n] {
            acc = acc + x;
            out.push(acc);
        }
        out
    }
}

/// 합이 정확히 `k`인 연속 부분 배열의 개수: O(n) 기대 시간.
/// 누적 합 `p[j] - p[i] = k`를 해시 맵으로 센다.
pub fn count_subarrays_with_sum(a: &[i64], k: i64) -> u64 {
    use std::collections::HashMap;
    let mut seen: HashMap<i64, u64> = HashMap::new();
    seen.insert(0, 1);
    let (mut acc, mut cnt) = (0i64, 0u64);
    for &x in a {
        acc += x;
        if let Some(&c) = seen.get(&(acc - k)) {
            cnt += c;
        }
        *seen.entry(acc).or_insert(0) += 1;
    }
    cnt
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_and_single() {
        let p = PrefixSum::<i64>::new(&[]);
        assert!(p.is_empty());
        assert_eq!(p.sum(0..0), 0);
        let p = PrefixSum::new(&[7i64]);
        assert_eq!(p.sum(0..1), 7);
        assert_eq!(p.sum(1..1), 0);
    }

    #[test]
    #[should_panic]
    fn out_of_range_panics() {
        PrefixSum::new(&[1i64, 2]).sum(1..3);
    }

    #[test]
    fn random_vs_naive() {
        let mut rng = Rng::new(28);
        for _ in 0..200 {
            let n = rng.below(40);
            let a: Vec<i64> = (0..n).map(|_| rng.signed(1000)).collect();
            let p = PrefixSum::new(&a);
            for l in 0..=n {
                for r in l..=n {
                    let naive: i64 = a[l..r].iter().sum();
                    assert_eq!(p.sum(l..r), naive);
                }
            }
        }
    }

    #[test]
    fn difference_random_vs_naive() {
        let mut rng = Rng::new(7);
        for _ in 0..200 {
            let n = 1 + rng.below(30);
            let mut a: Vec<i64> = (0..n).map(|_| rng.signed(50)).collect();
            let mut d = Difference::from_slice(&a);
            for _ in 0..50 {
                let l = rng.below(n + 1);
                let r = l + rng.below(n + 1 - l);
                let v = rng.signed(100);
                d.add(l..r, v);
                for x in &mut a[l..r] {
                    *x += v;
                }
            }
            assert_eq!(d.build(), a);
        }
    }

    #[test]
    fn subarray_count_vs_naive() {
        let mut rng = Rng::new(99);
        for _ in 0..100 {
            let n = rng.below(25);
            let a: Vec<i64> = (0..n).map(|_| rng.signed(3)).collect();
            let k = rng.signed(4);
            let mut naive = 0;
            for l in 0..n {
                for r in l + 1..=n {
                    if a[l..r].iter().sum::<i64>() == k {
                        naive += 1;
                    }
                }
            }
            assert_eq!(count_subarrays_with_sum(&a, k), naive);
        }
    }
}
