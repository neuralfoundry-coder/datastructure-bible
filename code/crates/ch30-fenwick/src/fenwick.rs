//! 기본 펜윅 트리. 내부는 1부터 센다: `t[i]`는 `(i - lsb(i), i]`의 합.

use crate::lsb;
use std::ops::{AddAssign, Sub};

/// 펜윅 트리에 담을 값: 덧셈과 뺄셈(구간 합용)과 0.
pub trait Value:
    Copy + AddAssign + Sub<Output = Self> + Default + PartialOrd
{
}
impl<T: Copy + AddAssign + Sub<Output = T> + Default + PartialOrd> Value
    for T
{
}

/// 점 갱신·접두 합 펜윅 트리. 외부 인덱스는 0부터 센다.
#[derive(Debug, Clone)]
pub struct Fenwick<T> {
    t: Vec<T>, // t[0]은 쓰지 않는다
}

impl<T: Value> Fenwick<T> {
    /// 모두 0인 길이 `n`: O(n).
    pub fn new(n: usize) -> Self {
        Fenwick {
            t: vec![T::default(); n + 1],
        }
    }

    /// 배열에서 O(n)에 만든다: 각 칸을 자기 부모 칸에 한 번만 더한다.
    pub fn from_slice(a: &[T]) -> Self {
        let n = a.len();
        let mut t = vec![T::default(); n + 1];
        t[1..].copy_from_slice(a);
        for i in 1..=n {
            let p = i + lsb(i);
            if p <= n {
                let v = t[i];
                t[p] += v;
            }
        }
        Fenwick { t }
    }

    /// 길이.
    pub fn len(&self) -> usize {
        self.t.len() - 1
    }

    /// 비어 있는가.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `a[i] += v`: O(log n). 최하위 비트를 더하며 위로 올라간다.
    pub fn add(&mut self, i: usize, v: T) {
        assert!(i < self.len(), "인덱스 범위 밖");
        let mut i = i + 1;
        while i < self.t.len() {
            self.t[i] += v;
            i += lsb(i);
        }
    }

    /// `a[0] + ... + a[k-1]` (`k`개의 접두 합): O(log n).
    /// 최하위 비트를 빼며 내려간다.
    pub fn prefix(&self, k: usize) -> T {
        assert!(k <= self.len());
        let (mut i, mut s) = (k, T::default());
        while i > 0 {
            s += self.t[i];
            i -= lsb(i);
        }
        s
    }

    /// `[l, r)`의 합: O(log n).
    pub fn sum(&self, l: usize, r: usize) -> T {
        assert!(l <= r);
        self.prefix(r) - self.prefix(l)
    }

    /// 모든 원소가 0 이상일 때, `prefix(k) <= x`인 가장 큰 `k`.
    /// 2의 거듭제곱 보폭으로 내려가는 이진 하강: O(log n).
    pub fn max_prefix_le(&self, x: T) -> usize {
        let n = self.len();
        let mut step = if n == 0 {
            0
        } else {
            1 << (usize::BITS - 1 - n.leading_zeros())
        };
        let (mut pos, mut rem) = (0, x);
        while step > 0 {
            let nx = pos + step;
            if nx <= n && self.t[nx] <= rem {
                rem = rem - self.t[nx];
                pos = nx;
            }
            step >>= 1;
        }
        pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty() {
        let f = Fenwick::<i64>::new(0);
        assert!(f.is_empty());
        assert_eq!(f.prefix(0), 0);
        assert_eq!(f.max_prefix_le(10), 0);
    }

    #[test]
    #[should_panic]
    fn add_out_of_range() {
        Fenwick::<i64>::new(3).add(3, 1);
    }

    #[test]
    fn from_slice_equals_adds() {
        let mut rng = Rng::new(30);
        for n in 0..70 {
            let a: Vec<i64> = (0..n).map(|_| rng.signed(100)).collect();
            let f1 = Fenwick::from_slice(&a);
            let mut f2 = Fenwick::new(n);
            for (i, &x) in a.iter().enumerate() {
                f2.add(i, x);
            }
            assert_eq!(f1.t, f2.t);
        }
    }

    #[test]
    fn random_vs_naive() {
        let mut rng = Rng::new(31);
        for _ in 0..100 {
            let n = 1 + rng.below(60);
            let mut a = vec![0i64; n];
            let mut f = Fenwick::new(n);
            for _ in 0..300 {
                if rng.below(2) == 0 {
                    let (i, v) = (rng.below(n), rng.signed(100));
                    a[i] += v;
                    f.add(i, v);
                } else {
                    let l = rng.below(n + 1);
                    let r = l + rng.below(n + 1 - l);
                    assert_eq!(f.sum(l, r), a[l..r].iter().sum::<i64>());
                }
            }
        }
    }

    #[test]
    fn search_vs_linear() {
        let mut rng = Rng::new(32);
        for _ in 0..200 {
            let n = rng.below(50);
            let a: Vec<u64> = (0..n).map(|_| rng.below(5) as u64).collect();
            let f = Fenwick::from_slice(&a);
            let x = rng.below(120) as u64;
            let mut k = 0;
            let mut s = 0;
            while k < n && s + a[k] <= x {
                s += a[k];
                k += 1;
            }
            assert_eq!(f.max_prefix_le(x), k);
        }
    }
}
