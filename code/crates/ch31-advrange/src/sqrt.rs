//! 제곱근 분할: 배열을 크기 B인 블록으로 나눠 블록 요약을 둔다.

/// 구간 덧셈·구간 합 제곱근 분할.
///
/// 블록 크기 `B ≈ √n`일 때 두 연산 모두 O(√n)이다.
/// 블록마다 `sum`(실제 원소 합)과 `lazy`(블록 전체에 더할 값)를
/// 둔다. 블록 원소의 참값은 `a[i] + lazy[i / B]`다.
pub struct SqrtDecomp {
    b: usize,
    a: Vec<i64>,
    sum: Vec<i64>,
    lazy: Vec<i64>,
}

impl SqrtDecomp {
    /// 블록 크기를 `ceil(√n)`으로 정한다. O(n).
    pub fn new(a: &[i64]) -> Self {
        let mut b = 1;
        while b * b < a.len() {
            b += 1;
        }
        Self::with_block(a, b)
    }

    /// 블록 크기를 직접 정한다(실험용).
    pub fn with_block(a: &[i64], b: usize) -> Self {
        let b = b.max(1);
        let nb = a.len().div_ceil(b);
        let mut sum = vec![0; nb];
        for (i, &x) in a.iter().enumerate() {
            sum[i / b] += x;
        }
        Self {
            b,
            a: a.to_vec(),
            sum,
            lazy: vec![0; nb],
        }
    }

    /// 블록 `k`가 덮는 위치 범위.
    fn span(&self, k: usize) -> (usize, usize) {
        let s = k * self.b;
        (s, (s + self.b).min(self.a.len()))
    }

    /// `[l, r)`의 모든 원소에 `d`를 더한다. O(B + n/B).
    pub fn add(&mut self, l: usize, r: usize, d: i64) {
        let r = r.min(self.a.len());
        let mut i = l;
        while i < r {
            let k = i / self.b;
            let (s, e) = self.span(k);
            if i == s && e <= r {
                self.lazy[k] += d; // 블록 통째로: 꼬리표만 단다
                i = e;
            } else {
                self.a[i] += d; // 가장자리: 원소를 직접 고친다
                self.sum[k] += d;
                i += 1;
            }
        }
    }

    /// `[l, r)`의 합. O(B + n/B).
    pub fn sum(&self, l: usize, r: usize) -> i64 {
        let r = r.min(self.a.len());
        let (mut i, mut acc) = (l, 0);
        while i < r {
            let k = i / self.b;
            let (s, e) = self.span(k);
            if i == s && e <= r {
                acc += self.sum[k] + self.lazy[k] * (e - s) as i64;
                i = e;
            } else {
                acc += self.a[i] + self.lazy[k];
                i += 1;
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
    fn empty_and_single() {
        let mut s = SqrtDecomp::new(&[]);
        s.add(0, 0, 3);
        assert_eq!(s.sum(0, 0), 0);
        let mut s = SqrtDecomp::new(&[4]);
        s.add(0, 1, 3);
        assert_eq!(s.sum(0, 1), 7);
    }

    #[test]
    fn random_against_vec() {
        let mut rng = Rng::new(99);
        for (n, b) in
            [(1, 1), (10, 3), (50, 7), (64, 8), (100, 1), (100, 200)]
        {
            let init: Vec<i64> =
                (0..n).map(|_| rng.below(100) as i64).collect();
            let mut s = SqrtDecomp::with_block(&init, b);
            let mut v = init.clone();
            for _ in 0..500 {
                let l = rng.below(n + 1);
                let r = l + rng.below(n + 1 - l);
                if rng.below(2) == 0 {
                    let d = rng.below(11) as i64 - 5;
                    s.add(l, r, d);
                    v[l..r].iter_mut().for_each(|x| *x += d);
                } else {
                    assert_eq!(s.sum(l, r), v[l..r].iter().sum::<i64>());
                }
            }
        }
    }
}
