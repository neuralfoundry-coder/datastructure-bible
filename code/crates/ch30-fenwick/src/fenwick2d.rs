//! 2차원 펜윅 트리: 점 갱신·직사각형 합, 각 O(log h * log w).

use crate::lsb;

/// `h x w` 격자. 내부는 `(h+1) x (w+1)` 행 우선 배열.
pub struct Fenwick2D {
    h: usize,
    w: usize,
    t: Vec<i64>,
}

impl Fenwick2D {
    /// 모두 0인 격자.
    pub fn new(h: usize, w: usize) -> Self {
        Fenwick2D {
            h,
            w,
            t: vec![0; (h + 1) * (w + 1)],
        }
    }

    /// `g[r][c] += v`: 행과 열 방향으로 각각 최하위 비트를 더한다.
    pub fn add(&mut self, r: usize, c: usize, v: i64) {
        assert!(r < self.h && c < self.w);
        let mut i = r + 1;
        while i <= self.h {
            let mut j = c + 1;
            while j <= self.w {
                self.t[i * (self.w + 1) + j] += v;
                j += lsb(j);
            }
            i += lsb(i);
        }
    }

    /// 행 `[0, r)`, 열 `[0, c)` 직사각형의 합.
    pub fn prefix(&self, r: usize, c: usize) -> i64 {
        assert!(r <= self.h && c <= self.w);
        let (mut i, mut s) = (r, 0);
        while i > 0 {
            let mut j = c;
            while j > 0 {
                s += self.t[i * (self.w + 1) + j];
                j -= lsb(j);
            }
            i -= lsb(i);
        }
        s
    }

    /// 행 `[r0, r1)`, 열 `[c0, c1)`의 합: 포함-배제.
    pub fn sum(&self, r0: usize, c0: usize, r1: usize, c1: usize) -> i64 {
        self.prefix(r1, c1) - self.prefix(r0, c1) - self.prefix(r1, c0)
            + self.prefix(r0, c0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn random_vs_naive() {
        let mut rng = Rng::new(50);
        for _ in 0..50 {
            let (h, w) = (1 + rng.below(10), 1 + rng.below(10));
            let mut g = vec![vec![0i64; w]; h];
            let mut f = Fenwick2D::new(h, w);
            for _ in 0..300 {
                if rng.below(2) == 0 {
                    let (r, c, v) =
                        (rng.below(h), rng.below(w), rng.signed(20));
                    g[r][c] += v;
                    f.add(r, c, v);
                } else {
                    let r0 = rng.below(h + 1);
                    let r1 = r0 + rng.below(h + 1 - r0);
                    let c0 = rng.below(w + 1);
                    let c1 = c0 + rng.below(w + 1 - c0);
                    let naive: i64 = g[r0..r1]
                        .iter()
                        .map(|row| row[c0..c1].iter().sum::<i64>())
                        .sum();
                    assert_eq!(f.sum(r0, c0, r1, c1), naive);
                }
            }
        }
    }
}
