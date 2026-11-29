//! 2차원 누적 합(합 영역 테이블)과 2차원 차분 배열.

use crate::prefix::Group;

/// 2차원 누적 합. `s[i][j]`는 `(0,0)`부터 `(i-1,j-1)`까지 직사각형의 합.
/// 행 우선 1차원 `Vec`에 `(h+1) x (w+1)` 크기로 저장한다.
#[derive(Debug, Clone)]
pub struct PrefixSum2D<T> {
    h: usize,
    w: usize,
    s: Vec<T>,
}

impl<T: Group> PrefixSum2D<T> {
    /// 만들기: O(hw). `a`는 길이가 모두 같은 행들의 목록이다.
    pub fn new(a: &[Vec<T>]) -> Self {
        let h = a.len();
        let w = a.first().map_or(0, |r| r.len());
        let mut s = vec![T::zero(); (h + 1) * (w + 1)];
        let idx = |i: usize, j: usize| i * (w + 1) + j;
        for i in 0..h {
            assert_eq!(a[i].len(), w, "행 길이가 다르다");
            for j in 0..w {
                // 포함-배제: 위 + 왼쪽 - 왼쪽 위 + 자기
                s[idx(i + 1, j + 1)] = s[idx(i, j + 1)] + s[idx(i + 1, j)]
                    - s[idx(i, j)]
                    + a[i][j];
            }
        }
        PrefixSum2D { h, w, s }
    }

    fn at(&self, i: usize, j: usize) -> T {
        self.s[i * (self.w + 1) + j]
    }

    /// 행 `[r0, r1)`, 열 `[c0, c1)` 직사각형의 합: O(1).
    pub fn sum(&self, r0: usize, c0: usize, r1: usize, c1: usize) -> T {
        assert!(r0 <= r1 && r1 <= self.h && c0 <= c1 && c1 <= self.w);
        self.at(r1, c1) - self.at(r0, c1) - self.at(r1, c0)
            + self.at(r0, c0)
    }
}

/// 2차원 차분 배열: 직사각형 덧셈 O(1), 복원 O(hw).
#[derive(Debug, Clone)]
pub struct Difference2D<T> {
    h: usize,
    w: usize,
    d: Vec<T>,
}

impl<T: Group> Difference2D<T> {
    /// 모두 0인 `h x w` 격자.
    pub fn zeros(h: usize, w: usize) -> Self {
        Difference2D {
            h,
            w,
            d: vec![T::zero(); (h + 1) * (w + 1)],
        }
    }

    fn bump(&mut self, i: usize, j: usize, v: T) {
        let k = i * (self.w + 1) + j;
        self.d[k] = self.d[k] + v;
    }

    /// 행 `[r0, r1)`, 열 `[c0, c1)`에 `v`를 더한다: 네 모서리만 고친다.
    pub fn add(
        &mut self,
        r0: usize,
        c0: usize,
        r1: usize,
        c1: usize,
        v: T,
    ) {
        assert!(r0 <= r1 && r1 <= self.h && c0 <= c1 && c1 <= self.w);
        let z = T::zero();
        self.bump(r0, c0, v);
        self.bump(r0, c1, z - v);
        self.bump(r1, c0, z - v);
        self.bump(r1, c1, v);
    }

    /// 2차원 누적으로 격자를 복원한다: O(hw).
    pub fn build(&self) -> Vec<Vec<T>> {
        let (h, w) = (self.h, self.w);
        let mut g = vec![vec![T::zero(); w]; h];
        for i in 0..h {
            for j in 0..w {
                let mut x = self.d[i * (w + 1) + j];
                if i > 0 {
                    x = x + g[i - 1][j];
                }
                if j > 0 {
                    x = x + g[i][j - 1];
                }
                if i > 0 && j > 0 {
                    x = x - g[i - 1][j - 1];
                }
                g[i][j] = x;
            }
        }
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_grid() {
        let p = PrefixSum2D::<i64>::new(&[]);
        assert_eq!(p.sum(0, 0, 0, 0), 0);
    }

    #[test]
    fn rect_sum_vs_naive() {
        let mut rng = Rng::new(2);
        for _ in 0..60 {
            let (h, w) = (1 + rng.below(9), 1 + rng.below(9));
            let a: Vec<Vec<i64>> = (0..h)
                .map(|_| (0..w).map(|_| rng.signed(100)).collect())
                .collect();
            let p = PrefixSum2D::new(&a);
            for _ in 0..200 {
                let r0 = rng.below(h + 1);
                let r1 = r0 + rng.below(h + 1 - r0);
                let c0 = rng.below(w + 1);
                let c1 = c0 + rng.below(w + 1 - c0);
                let mut naive = 0;
                for row in &a[r0..r1] {
                    naive += row[c0..c1].iter().sum::<i64>();
                }
                assert_eq!(p.sum(r0, c0, r1, c1), naive);
            }
        }
    }

    #[test]
    fn diff2d_vs_naive() {
        let mut rng = Rng::new(3);
        for _ in 0..60 {
            let (h, w) = (1 + rng.below(8), 1 + rng.below(8));
            let mut g = vec![vec![0i64; w]; h];
            let mut d = Difference2D::zeros(h, w);
            for _ in 0..40 {
                let r0 = rng.below(h + 1);
                let r1 = r0 + rng.below(h + 1 - r0);
                let c0 = rng.below(w + 1);
                let c1 = c0 + rng.below(w + 1 - c0);
                let v = rng.signed(9);
                d.add(r0, c0, r1, c1, v);
                for row in &mut g[r0..r1] {
                    for x in &mut row[c0..c1] {
                        *x += v;
                    }
                }
            }
            assert_eq!(d.build(), g);
        }
    }
}
