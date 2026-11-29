//! 구간 갱신을 지원하는 펜윅 트리들.

use crate::fenwick::Fenwick;

/// 구간 갱신·점 질의: 차분 배열을 펜윅 트리에 담는다.
pub struct RangeAddPoint {
    d: Fenwick<i64>, // 길이 n+1: r == n인 갱신도 받는다
}

impl RangeAddPoint {
    /// 모두 0인 길이 `n`.
    pub fn new(n: usize) -> Self {
        RangeAddPoint {
            d: Fenwick::new(n + 1),
        }
    }

    /// `[l, r)`에 `v`를 더한다: O(log n).
    pub fn add(&mut self, l: usize, r: usize, v: i64) {
        assert!(l <= r && r < self.d.len());
        self.d.add(l, v);
        self.d.add(r, -v);
    }

    /// `a[i]`: 차분의 접두 합. O(log n).
    pub fn get(&self, i: usize) -> i64 {
        self.d.prefix(i + 1)
    }
}

/// 구간 갱신·구간 질의: 두 개의 펜윅 트리 `b1`, `b2`.
/// 접두 합 `S(k) = k * P1(k) - P2(k)`, 여기서 `P1`은 차분 `d`의,
/// `P2`는 `i * d[i]`의 접두 합이다.
pub struct RangeAddSum {
    b1: Fenwick<i64>,
    b2: Fenwick<i64>,
}

impl RangeAddSum {
    /// 모두 0인 길이 `n`.
    pub fn new(n: usize) -> Self {
        RangeAddSum {
            b1: Fenwick::new(n + 1),
            b2: Fenwick::new(n + 1),
        }
    }

    fn raw_add(&mut self, i: usize, v: i64) {
        self.b1.add(i, v);
        self.b2.add(i, v * i as i64);
    }

    /// `[l, r)`에 `v`를 더한다: O(log n).
    pub fn add(&mut self, l: usize, r: usize, v: i64) {
        assert!(l <= r && r < self.b1.len());
        self.raw_add(l, v);
        self.raw_add(r, -v);
    }

    /// `a[0] + ... + a[k-1]`: O(log n).
    pub fn prefix(&self, k: usize) -> i64 {
        k as i64 * self.b1.prefix(k) - self.b2.prefix(k)
    }

    /// `[l, r)`의 합.
    pub fn sum(&self, l: usize, r: usize) -> i64 {
        self.prefix(r) - self.prefix(l)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn range_add_point_vs_naive() {
        let mut rng = Rng::new(40);
        for _ in 0..100 {
            let n = 1 + rng.below(40);
            let mut a = vec![0i64; n];
            let mut f = RangeAddPoint::new(n);
            for _ in 0..200 {
                let l = rng.below(n + 1);
                let r = l + rng.below(n + 1 - l);
                let v = rng.signed(50);
                f.add(l, r, v);
                a[l..r].iter_mut().for_each(|x| *x += v);
                let i = rng.below(n);
                assert_eq!(f.get(i), a[i]);
            }
        }
    }

    #[test]
    fn range_add_sum_vs_naive() {
        let mut rng = Rng::new(41);
        for _ in 0..100 {
            let n = 1 + rng.below(40);
            let mut a = vec![0i64; n];
            let mut f = RangeAddSum::new(n);
            for _ in 0..200 {
                let l = rng.below(n + 1);
                let r = l + rng.below(n + 1 - l);
                if rng.below(2) == 0 {
                    let v = rng.signed(50);
                    f.add(l, r, v);
                    a[l..r].iter_mut().for_each(|x| *x += v);
                } else {
                    assert_eq!(f.sum(l, r), a[l..r].iter().sum::<i64>());
                }
            }
        }
    }
}
