//! 희소 테이블(sparse table): 멱등 연산의 정적 구간 질의.

use std::ops::Range;

/// 결합적이고 멱등(`op(x, x) == x`)인 연산. min, max, gcd, and, or.
pub trait Idempotent<T> {
    /// 두 값을 합친다.
    fn op(a: &T, b: &T) -> T;
}

/// 최솟값 연산.
pub struct Min;
impl<T: Ord + Clone> Idempotent<T> for Min {
    fn op(a: &T, b: &T) -> T {
        a.min(b).clone()
    }
}

/// 최댓값 연산.
pub struct Max;
impl<T: Ord + Clone> Idempotent<T> for Max {
    fn op(a: &T, b: &T) -> T {
        a.max(b).clone()
    }
}

/// 최대공약수 연산.
pub struct Gcd;
impl Idempotent<u64> for Gcd {
    fn op(a: &u64, b: &u64) -> u64 {
        let (mut x, mut y) = (*a, *b);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        x
    }
}

/// `t[k][i] = op(a[i..i + 2^k])`. 만들기 O(n log n), 질의 O(1).
pub struct SparseTable<T, F> {
    t: Vec<Vec<T>>,
    _f: std::marker::PhantomData<F>,
}

/// `floor(log2(x))`, `x >= 1`.
fn ilog2(x: usize) -> usize {
    (usize::BITS - 1 - x.leading_zeros()) as usize
}

impl<T: Clone, F: Idempotent<T>> SparseTable<T, F> {
    /// 만들기: O(n log n) 시간과 공간.
    pub fn new(a: &[T]) -> Self {
        let n = a.len();
        let mut t = vec![a.to_vec()];
        let mut k = 1;
        while (1 << k) <= n {
            let half = 1 << (k - 1);
            let prev = &t[k - 1];
            let row: Vec<T> = (0..=n - (1 << k))
                .map(|i| F::op(&prev[i], &prev[i + half]))
                .collect();
            t.push(row);
            k += 1;
        }
        SparseTable {
            t,
            _f: std::marker::PhantomData,
        }
    }

    /// 비어 있지 않은 `[l, r)`의 결과: 겹치는 두 블록으로 O(1).
    pub fn query(&self, r: Range<usize>) -> T {
        assert!(r.start < r.end && r.end <= self.t[0].len());
        let k = ilog2(r.end - r.start);
        F::op(&self.t[k][r.start], &self.t[k][r.end - (1 << k)])
    }
}

/// 결합적이지만 멱등이 아닌 연산(합)을 위한 O(log n) 질의:
/// 겹치지 않는 2의 거듭제곱 블록들로 쪼갠다.
pub struct SparseSum {
    t: Vec<Vec<i64>>,
}

impl SparseSum {
    /// 만들기: O(n log n).
    pub fn new(a: &[i64]) -> Self {
        let n = a.len();
        let mut t = vec![a.to_vec()];
        let mut k = 1;
        while (1 << k) <= n {
            let h = 1 << (k - 1);
            let row = (0..=n - (1 << k))
                .map(|i| t[k - 1][i] + t[k - 1][i + h])
                .collect();
            t.push(row);
            k += 1;
        }
        SparseSum { t }
    }

    /// `[l, r)`의 합: O(log n).
    pub fn sum(&self, r: Range<usize>) -> i64 {
        let (mut l, mut acc) = (r.start, 0);
        for k in (0..self.t.len()).rev() {
            if l + (1 << k) <= r.end {
                acc += self.t[k][l];
                l += 1 << k;
            }
        }
        acc
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn single_element() {
        let st = SparseTable::<i32, Min>::new(&[5]);
        assert_eq!(st.query(0..1), 5);
    }

    #[test]
    #[should_panic]
    fn empty_range_panics() {
        SparseTable::<i32, Min>::new(&[1, 2]).query(1..1);
    }

    #[test]
    fn min_max_gcd_vs_naive() {
        let mut rng = Rng::new(11);
        for _ in 0..100 {
            let n = 1 + rng.below(50);
            let a: Vec<i64> = (0..n).map(|_| rng.signed(1000)).collect();
            let g: Vec<u64> =
                (0..n).map(|_| 1 + rng.below(60) as u64).collect();
            let mn = SparseTable::<i64, Min>::new(&a);
            let mx = SparseTable::<i64, Max>::new(&a);
            let gd = SparseTable::<u64, Gcd>::new(&g);
            let ss = SparseSum::new(&a);
            for l in 0..n {
                for r in l + 1..=n {
                    let s = &a[l..r];
                    assert_eq!(mn.query(l..r), *s.iter().min().unwrap());
                    assert_eq!(mx.query(l..r), *s.iter().max().unwrap());
                    assert_eq!(ss.sum(l..r), s.iter().sum::<i64>());
                    let naive =
                        g[l..r].iter().fold(0, |x, y| Gcd::op(&x, y));
                    assert_eq!(gd.query(l..r), naive);
                }
            }
        }
    }
}
