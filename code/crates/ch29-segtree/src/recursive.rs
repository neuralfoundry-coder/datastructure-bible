//! 재귀형 세그먼트 트리. 노드 `v`의 자식은 `2v`, `2v+1` (뿌리는 1).

use crate::monoid::Monoid;
use std::ops::Range;

/// 점 갱신·구간 질의 세그먼트 트리. 공간 4n.
pub struct SegTree<M: Monoid> {
    n: usize,
    t: Vec<M::S>,
}

impl<M: Monoid> SegTree<M> {
    /// 배열에서 만든다: O(n).
    pub fn new(a: &[M::S]) -> Self {
        let n = a.len();
        let mut st = SegTree {
            n,
            t: vec![M::id(); 4 * n.max(1)],
        };
        if n > 0 {
            st.build(1, 0, n, a);
        }
        st
    }

    fn build(&mut self, v: usize, lo: usize, hi: usize, a: &[M::S]) {
        if hi - lo == 1 {
            self.t[v] = a[lo].clone();
            return;
        }
        let mid = (lo + hi) / 2;
        self.build(2 * v, lo, mid, a);
        self.build(2 * v + 1, mid, hi, a);
        self.t[v] = M::op(&self.t[2 * v], &self.t[2 * v + 1]);
    }

    /// `a[i] = x`: O(log n).
    pub fn set(&mut self, i: usize, x: M::S) {
        assert!(i < self.n);
        self.set_rec(1, 0, self.n, i, x);
    }

    fn set_rec(
        &mut self,
        v: usize,
        lo: usize,
        hi: usize,
        i: usize,
        x: M::S,
    ) {
        if hi - lo == 1 {
            self.t[v] = x;
            return;
        }
        let mid = (lo + hi) / 2;
        if i < mid {
            self.set_rec(2 * v, lo, mid, i, x);
        } else {
            self.set_rec(2 * v + 1, mid, hi, i, x);
        }
        self.t[v] = M::op(&self.t[2 * v], &self.t[2 * v + 1]);
    }

    /// `op(a[l..r])`: O(log n). 빈 구간이면 항등원.
    pub fn query(&self, r: Range<usize>) -> M::S {
        assert!(r.start <= r.end && r.end <= self.n);
        if r.start == r.end {
            return M::id();
        }
        self.query_rec(1, 0, self.n, r.start, r.end)
    }

    fn query_rec(
        &self,
        v: usize,
        lo: usize,
        hi: usize,
        l: usize,
        r: usize,
    ) -> M::S {
        if r <= lo || hi <= l {
            return M::id(); // 겹치지 않음
        }
        if l <= lo && hi <= r {
            return self.t[v].clone(); // 완전히 포함
        }
        let mid = (lo + hi) / 2;
        let a = self.query_rec(2 * v, lo, mid, l, r);
        let b = self.query_rec(2 * v + 1, mid, hi, l, r);
        M::op(&a, &b)
    }

    /// `pred(op(a[l..r]))`가 참인 가장 큰 `r`을 찾는다 (`pred`는 단조,
    /// `pred(id)`는 참). 트리 하강으로 O(log n).
    pub fn max_right<P: Fn(&M::S) -> bool>(
        &self,
        l: usize,
        pred: P,
    ) -> usize {
        assert!(l <= self.n && pred(&M::id()));
        if l == self.n {
            return self.n;
        }
        let mut acc = M::id();
        self.max_right_rec(1, 0, self.n, l, &pred, &mut acc)
    }

    fn max_right_rec<P: Fn(&M::S) -> bool>(
        &self,
        v: usize,
        lo: usize,
        hi: usize,
        l: usize,
        pred: &P,
        acc: &mut M::S,
    ) -> usize {
        if hi <= l {
            return hi; // 왼쪽 밖: 건너뛴다
        }
        if l <= lo {
            let cand = M::op(acc, &self.t[v]);
            if pred(&cand) {
                *acc = cand; // 이 노드 전체를 먹어도 된다
                return hi;
            }
            if hi - lo == 1 {
                return lo; // 이 잎에서 멈춘다
            }
        }
        let mid = (lo + hi) / 2;
        let r = self.max_right_rec(2 * v, lo, mid, l, pred, acc);
        if r < mid {
            return r;
        }
        self.max_right_rec(2 * v + 1, mid, hi, l, pred, acc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monoid::{Kadane, MaxSubarray, Min, Sum};
    use crate::Rng;

    #[test]
    fn empty_tree() {
        let st = SegTree::<Sum>::new(&[]);
        assert_eq!(st.query(0..0), 0);
        assert_eq!(st.max_right(0, |&s| s <= 5), 0);
    }

    #[test]
    fn sum_min_random_vs_naive() {
        let mut rng = Rng::new(29);
        for _ in 0..100 {
            let n = 1 + rng.below(40);
            let mut a: Vec<i64> = (0..n).map(|_| rng.signed(100)).collect();
            let mut s = SegTree::<Sum>::new(&a);
            let mut m = SegTree::<Min>::new(&a);
            for _ in 0..200 {
                if rng.below(2) == 0 {
                    let (i, x) = (rng.below(n), rng.signed(100));
                    a[i] = x;
                    s.set(i, x);
                    m.set(i, x);
                } else {
                    let (l, r) = rng.range(n);
                    let sl = &a[l..r];
                    assert_eq!(s.query(l..r), sl.iter().sum::<i64>());
                    let mn = sl.iter().copied().min().unwrap_or(i64::MAX);
                    assert_eq!(m.query(l..r), mn);
                }
            }
        }
    }

    #[test]
    fn max_subarray_vs_naive() {
        let mut rng = Rng::new(5);
        for _ in 0..100 {
            let n = 1 + rng.below(30);
            let a: Vec<i64> = (0..n).map(|_| rng.signed(10)).collect();
            let leaves: Vec<Kadane> =
                a.iter().map(|&x| Kadane::leaf(x)).collect();
            let st = SegTree::<MaxSubarray>::new(&leaves);
            let (l, r) = rng.range(n);
            let mut best = 0;
            for i in l..r {
                for j in i + 1..=r {
                    best = best.max(a[i..j].iter().sum::<i64>());
                }
            }
            assert_eq!(st.query(l..r).best, best);
        }
    }

    #[test]
    fn max_right_vs_naive() {
        let mut rng = Rng::new(17);
        for _ in 0..200 {
            let n = rng.below(30);
            let a: Vec<i64> =
                (0..n).map(|_| rng.below(10) as i64).collect();
            let st = SegTree::<Sum>::new(&a);
            let l = rng.below(n + 1);
            let cap = rng.below(40) as i64;
            let mut r = l;
            let mut acc = 0;
            while r < n && acc + a[r] <= cap {
                acc += a[r];
                r += 1;
            }
            assert_eq!(st.max_right(l, |&s| s <= cap), r);
        }
    }
}
