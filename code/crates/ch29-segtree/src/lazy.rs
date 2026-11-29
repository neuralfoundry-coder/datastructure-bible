//! 게으른 전파(lazy propagation) 세그먼트 트리.

use crate::monoid::{Action, Monoid};
use std::ops::Range;

type S<A> = <<A as Action>::M as Monoid>::S;

/// 구간 갱신·구간 질의. 노드마다 요약값 `t`와 미뤄 둔 갱신 `lz`.
/// 불변식: `t[v]`는 `v` 자신의 `lz[v]`까지 반영된 값이고,
/// `lz[v]`는 아직 자식에게 내려가지 않은 갱신이다.
pub struct LazySegTree<A: Action> {
    n: usize,
    t: Vec<S<A>>,
    lz: Vec<A::F>,
}

impl<A: Action> LazySegTree<A> {
    /// 배열에서 만든다: O(n).
    pub fn new(a: &[S<A>]) -> Self {
        let n = a.len();
        let size = 4 * n.max(1);
        let mut st = LazySegTree {
            n,
            t: vec![A::M::id(); size],
            lz: vec![A::id_f(); size],
        };
        if n > 0 {
            st.build(1, 0, n, a);
        }
        st
    }

    fn build(&mut self, v: usize, lo: usize, hi: usize, a: &[S<A>]) {
        if hi - lo == 1 {
            self.t[v] = a[lo].clone();
            return;
        }
        let mid = (lo + hi) / 2;
        self.build(2 * v, lo, mid, a);
        self.build(2 * v + 1, mid, hi, a);
        self.pull(v);
    }

    fn pull(&mut self, v: usize) {
        self.t[v] = A::M::op(&self.t[2 * v], &self.t[2 * v + 1]);
    }

    /// 노드 `v` 전체에 `f`를 적용하고, 자식 몫은 `lz`에 쌓아 둔다.
    fn apply_node(&mut self, v: usize, f: &A::F) {
        self.t[v] = A::apply(f, &self.t[v]);
        self.lz[v] = A::compose(f, &self.lz[v]);
    }

    /// 미뤄 둔 갱신을 두 자식에게 내려보낸다.
    fn push(&mut self, v: usize) {
        let f = std::mem::replace(&mut self.lz[v], A::id_f());
        self.apply_node(2 * v, &f);
        self.apply_node(2 * v + 1, &f);
    }

    /// `[l, r)`의 모든 원소에 `f`를 적용한다: O(log n).
    pub fn update(&mut self, r: Range<usize>, f: A::F) {
        assert!(r.start <= r.end && r.end <= self.n);
        if r.start < r.end {
            self.update_rec(1, 0, self.n, r.start, r.end, &f);
        }
    }

    fn update_rec(
        &mut self,
        v: usize,
        lo: usize,
        hi: usize,
        l: usize,
        r: usize,
        f: &A::F,
    ) {
        if r <= lo || hi <= l {
            return;
        }
        if l <= lo && hi <= r {
            self.apply_node(v, f); // 여기서 멈추고 미룬다
            return;
        }
        self.push(v);
        let mid = (lo + hi) / 2;
        self.update_rec(2 * v, lo, mid, l, r, f);
        self.update_rec(2 * v + 1, mid, hi, l, r, f);
        self.pull(v);
    }

    /// `op(a[l..r])`: O(log n).
    pub fn query(&mut self, r: Range<usize>) -> S<A> {
        assert!(r.start <= r.end && r.end <= self.n);
        if r.start == r.end {
            return A::M::id();
        }
        self.query_rec(1, 0, self.n, r.start, r.end)
    }

    fn query_rec(
        &mut self,
        v: usize,
        lo: usize,
        hi: usize,
        l: usize,
        r: usize,
    ) -> S<A> {
        if r <= lo || hi <= l {
            return A::M::id();
        }
        if l <= lo && hi <= r {
            return self.t[v].clone();
        }
        self.push(v);
        let mid = (lo + hi) / 2;
        let a = self.query_rec(2 * v, lo, mid, l, r);
        let b = self.query_rec(2 * v + 1, mid, hi, l, r);
        A::M::op(&a, &b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monoid::{AddSum, Affine, AssignMin, ModSum, SumLen, P};
    use crate::Rng;

    #[test]
    fn add_sum_vs_naive() {
        let mut rng = Rng::new(1);
        for _ in 0..100 {
            let n = 1 + rng.below(40);
            let mut a: Vec<i64> = (0..n).map(|_| rng.signed(50)).collect();
            let init: Vec<SumLen> =
                a.iter().map(|&x| SumLen { sum: x, len: 1 }).collect();
            let mut st = LazySegTree::<AddSum>::new(&init);
            for _ in 0..200 {
                let (l, r) = rng.range(n);
                if rng.below(2) == 0 {
                    let v = rng.signed(50);
                    st.update(l..r, v);
                    a[l..r].iter_mut().for_each(|x| *x += v);
                } else {
                    let s: i64 = a[l..r].iter().sum();
                    assert_eq!(st.query(l..r).sum, s);
                }
            }
        }
    }

    #[test]
    fn assign_min_vs_naive() {
        let mut rng = Rng::new(2);
        for _ in 0..100 {
            let n = 1 + rng.below(40);
            let mut a: Vec<i64> = (0..n).map(|_| rng.signed(50)).collect();
            let mut st = LazySegTree::<AssignMin>::new(&a);
            for _ in 0..200 {
                let (l, r) = rng.range(n);
                if rng.below(2) == 0 {
                    let v = rng.signed(50);
                    st.update(l..r, Some(v));
                    a[l..r].iter_mut().for_each(|x| *x = v);
                } else {
                    let m =
                        a[l..r].iter().copied().min().unwrap_or(i64::MAX);
                    assert_eq!(st.query(l..r), m);
                }
            }
        }
    }

    #[test]
    fn affine_vs_naive() {
        let mut rng = Rng::new(3);
        for _ in 0..60 {
            let n = 1 + rng.below(30);
            let mut a: Vec<u64> = (0..n).map(|_| rng.next() % P).collect();
            let init: Vec<ModSum> =
                a.iter().map(|&x| ModSum { sum: x, len: 1 }).collect();
            let mut st = LazySegTree::<Affine>::new(&init);
            for _ in 0..200 {
                let (l, r) = rng.range(n);
                if rng.below(2) == 0 {
                    let (m, c) = (rng.next() % P, rng.next() % P);
                    st.update(l..r, (m, c));
                    a[l..r].iter_mut().for_each(|x| *x = (m * *x + c) % P);
                } else {
                    let s = a[l..r].iter().fold(0, |s, x| (s + x) % P);
                    assert_eq!(st.query(l..r).sum, s);
                }
            }
        }
    }
}
