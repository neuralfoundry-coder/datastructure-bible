//! 반복형(상향식) 세그먼트 트리. 잎은 `t[n..2n]`, 노드 `i`의 부모는 `i/2`.
//! 재귀가 없고 공간은 정확히 `2n`이다. `n`이 2의 거듭제곱이 아니어도
//! 질의는 맞지만, 그때 `t[1]`은 전체 합이 아닐 수 있다. 연산이
//! 교환 법칙을 만족하지 않으면 왼쪽·오른쪽 누적을 따로 둔다.

use crate::monoid::Monoid;
use std::ops::Range;

/// 상향식 세그먼트 트리.
pub struct BottomUp<M: Monoid> {
    n: usize,
    t: Vec<M::S>,
}

impl<M: Monoid> BottomUp<M> {
    /// 만들기: O(n).
    pub fn new(a: &[M::S]) -> Self {
        let n = a.len();
        let mut t = vec![M::id(); 2 * n];
        t[n..].clone_from_slice(a);
        for i in (1..n).rev() {
            t[i] = M::op(&t[2 * i], &t[2 * i + 1]);
        }
        BottomUp { n, t }
    }

    /// `a[i] = x`: 잎에서 뿌리까지 올라가며 고친다. O(log n).
    pub fn set(&mut self, i: usize, x: M::S) {
        assert!(i < self.n);
        let mut p = i + self.n;
        self.t[p] = x;
        while p > 1 {
            p /= 2;
            self.t[p] = M::op(&self.t[2 * p], &self.t[2 * p + 1]);
        }
    }

    /// `op(a[l..r])`: 양 끝에서 안쪽으로 좁히며 O(log n).
    pub fn query(&self, r: Range<usize>) -> M::S {
        assert!(r.start <= r.end && r.end <= self.n);
        let (mut l, mut r) = (r.start + self.n, r.end + self.n);
        let (mut left, mut right) = (M::id(), M::id());
        while l < r {
            if l & 1 == 1 {
                // l이 오른쪽 자식이면 부모가 구간을 벗어나므로 따로 먹는다
                left = M::op(&left, &self.t[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                right = M::op(&self.t[r], &right);
            }
            l /= 2;
            r /= 2;
        }
        M::op(&left, &right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monoid::{Monoid, Sum};
    use crate::recursive::SegTree;
    use crate::Rng;

    /// 교환 법칙이 없는 연산: 2x2 행렬 곱 (mod 1009).
    struct Mat;
    impl Monoid for Mat {
        type S = [u64; 4];
        fn id() -> [u64; 4] {
            [1, 0, 0, 1]
        }
        fn op(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4] {
            let m = 1009;
            [
                (a[0] * b[0] + a[1] * b[2]) % m,
                (a[0] * b[1] + a[1] * b[3]) % m,
                (a[2] * b[0] + a[3] * b[2]) % m,
                (a[2] * b[1] + a[3] * b[3]) % m,
            ]
        }
    }

    #[test]
    fn sum_vs_naive_all_sizes() {
        let mut rng = Rng::new(9);
        for n in 0..50 {
            let mut a: Vec<i64> = (0..n).map(|_| rng.signed(100)).collect();
            let mut st = BottomUp::<Sum>::new(&a);
            for _ in 0..100 {
                if n > 0 && rng.below(2) == 0 {
                    let (i, x) = (rng.below(n), rng.signed(100));
                    a[i] = x;
                    st.set(i, x);
                }
                let (l, r) = rng.range(n);
                assert_eq!(st.query(l..r), a[l..r].iter().sum::<i64>());
            }
        }
    }

    #[test]
    fn noncommutative_matches_recursive() {
        let mut rng = Rng::new(10);
        for _ in 0..50 {
            let n = 1 + rng.below(33);
            let a: Vec<[u64; 4]> = (0..n)
                .map(|_| [0; 4].map(|_: u64| rng.next() % 1009))
                .collect();
            let it = BottomUp::<Mat>::new(&a);
            let rc = SegTree::<Mat>::new(&a);
            for _ in 0..100 {
                let (l, r) = rng.range(n);
                let naive =
                    a[l..r].iter().fold(Mat::id(), |s, x| Mat::op(&s, x));
                assert_eq!(it.query(l..r), naive);
                assert_eq!(rc.query(l..r), naive);
            }
        }
    }
}
