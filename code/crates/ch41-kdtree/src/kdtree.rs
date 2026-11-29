//! k-d 트리(Bentley 1975). 배열 하나에 점을 재배치하는 암묵적 트리다.
//!
//! 구간 `[lo, hi)` 의 가운데 `m = (lo + hi) / 2` 가 분할 점이고,
//! 왼쪽 `[lo, m)` 은 분할 축 좌표가 `pts[m]` 이하, 오른쪽
//! `[m + 1, hi)` 는 이상이다. 길이가 `leaf` 이하인 구간은 버킷이다.

use crate::{dist2, KBest, Neighbor, Point, SpatialIndex};

/// 정적 k-d 트리.
pub struct KdTree<const D: usize> {
    /// (점, 원래 색인). 빌드가 이 배열을 재배치한다.
    pts: Vec<(Point<D>, usize)>,
    /// `axis[m]` = 가운데가 m 인 구간의 분할 축.
    axis: Vec<u8>,
    leaf: usize,
}

/// 빌드 오류.
#[derive(Debug, PartialEq)]
pub enum BuildError {
    /// 좌표에 NaN 또는 무한대가 있다(색인 번호).
    NonFinite(usize),
}

impl<const D: usize> KdTree<D> {
    /// 중앙값 분할로 만든다. 축은 좌표 범위가 가장 넓은 축.
    /// 시간 $O(n log n)$ (구간마다 선형 시간 선택), 공간 $O(n)$.
    pub fn build(
        points: &[Point<D>],
        leaf: usize,
    ) -> Result<Self, BuildError> {
        if let Some(i) =
            points.iter().position(|p| p.iter().any(|x| !x.is_finite()))
        {
            return Err(BuildError::NonFinite(i));
        }
        let leaf = leaf.max(1);
        let mut pts: Vec<_> = points.iter().copied().zip(0..).collect();
        let mut axis = vec![0u8; pts.len()];
        // 재귀 대신 명시적 스택: 깊이는 log n 이지만 습관을 들인다.
        let mut stack = vec![(0usize, pts.len())];
        while let Some((lo, hi)) = stack.pop() {
            if hi - lo <= leaf {
                continue;
            }
            let a = widest_axis(&pts[lo..hi]);
            let m = (lo + hi) / 2;
            pts[lo..hi].select_nth_unstable_by(m - lo, |x, y| {
                x.0[a].total_cmp(&y.0[a])
            });
            axis[m] = a as u8;
            stack.push((lo, m));
            stack.push((m + 1, hi));
        }
        Ok(KdTree { pts, axis, leaf })
    }

    /// 점 개수.
    pub fn len(&self) -> usize {
        self.pts.len()
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.pts.is_empty()
    }

    /// k-NN 과 함께 거리 계산 횟수를 돌려준다(차원의 저주 실험용).
    pub fn knn_counted(
        &self,
        q: &Point<D>,
        k: usize,
    ) -> (Vec<Neighbor>, usize) {
        let mut best = KBest::new(k);
        let mut visits = 0;
        self.knn_rec(0, self.pts.len(), q, &mut best, &mut visits);
        (best.into_sorted(), visits)
    }

    fn knn_rec(
        &self,
        lo: usize,
        hi: usize,
        q: &Point<D>,
        best: &mut KBest,
        visits: &mut usize,
    ) {
        if hi - lo <= self.leaf {
            for (p, idx) in &self.pts[lo..hi] {
                *visits += 1;
                best.push(Neighbor {
                    d2: dist2(p, q),
                    idx: *idx,
                });
            }
            return;
        }
        let m = (lo + hi) / 2;
        let a = self.axis[m] as usize;
        let (p, idx) = &self.pts[m];
        *visits += 1;
        best.push(Neighbor {
            d2: dist2(p, q),
            idx: *idx,
        });
        let diff = q[a] - p[a];
        // 질의가 있는 쪽을 먼저 본다. 그래야 bound 가 빨리 줄어든다.
        let (near, far) = if diff < 0.0 {
            ((lo, m), (m + 1, hi))
        } else {
            ((m + 1, hi), (lo, m))
        };
        self.knn_rec(near.0, near.1, q, best, visits);
        // 분할 평면까지의 거리가 현재 k 번째 거리 이하일 때만 건너간다.
        if diff * diff <= best.bound() {
            self.knn_rec(far.0, far.1, q, best, visits);
        }
    }

    fn within_rec(
        &self,
        lo: usize,
        hi: usize,
        q: &Point<D>,
        r2: f64,
        out: &mut Vec<usize>,
    ) {
        if hi - lo <= self.leaf {
            for (p, idx) in &self.pts[lo..hi] {
                if dist2(p, q) <= r2 {
                    out.push(*idx);
                }
            }
            return;
        }
        let m = (lo + hi) / 2;
        let a = self.axis[m] as usize;
        let (p, idx) = &self.pts[m];
        if dist2(p, q) <= r2 {
            out.push(*idx);
        }
        let diff = q[a] - p[a];
        if diff <= 0.0 || diff * diff <= r2 {
            self.within_rec(lo, m, q, r2, out);
        }
        if diff >= 0.0 || diff * diff <= r2 {
            self.within_rec(m + 1, hi, q, r2, out);
        }
    }
}

/// 좌표 범위(최댓값 - 최솟값)가 가장 넓은 축.
fn widest_axis<const D: usize>(pts: &[(Point<D>, usize)]) -> usize {
    let mut best = (0, f64::NEG_INFINITY);
    for a in 0..D {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for (p, _) in pts {
            lo = lo.min(p[a]);
            hi = hi.max(p[a]);
        }
        if hi - lo > best.1 {
            best = (a, hi - lo);
        }
    }
    best.0
}

impl<const D: usize> SpatialIndex<D> for KdTree<D> {
    /// 평균 $O(log n)$ (저차원·고른 분포), 최악 $O(n)$.
    fn knn(&self, q: &Point<D>, k: usize) -> Vec<Neighbor> {
        self.knn_counted(q, k).0
    }

    /// 2차원 최악 $O(sqrt(n) + m)$, m = 결과 수.
    fn within(&self, q: &Point<D>, r: f64) -> Vec<usize> {
        let mut out = Vec::new();
        self.within_rec(0, self.pts.len(), q, r * r, &mut out);
        out.sort_unstable();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brute::Brute;
    use crate::Rng;

    fn check<const D: usize>(seed: u64, grid: bool) {
        let mut rng = Rng(seed);
        for _ in 0..40 {
            let n = rng.next() as usize % 300;
            let pts: Vec<Point<D>> =
                (0..n).map(|_| rng.point(grid)).collect();
            let leaf = 1 + rng.next() as usize % 8;
            let t = KdTree::build(&pts, leaf).unwrap();
            let b = Brute { pts: pts.clone() };
            for _ in 0..20 {
                let q: Point<D> = rng.point(grid);
                let k = rng.next() as usize % 12;
                assert_eq!(t.knn(&q, k), b.knn(&q, k));
                let r = rng.unit() * if grid { 3.0 } else { 0.5 };
                assert_eq!(t.within(&q, r), b.within(&q, r));
            }
        }
    }

    #[test]
    fn random_2d() {
        check::<2>(1, false);
    }

    #[test]
    fn random_grid_with_ties_and_duplicates() {
        check::<2>(2, true);
        check::<3>(3, true);
    }

    #[test]
    fn random_high_dim() {
        check::<8>(4, false);
        check::<16>(5, false);
    }

    #[test]
    fn edge_cases() {
        let t = KdTree::<2>::build(&[], 4).unwrap();
        assert!(t.knn(&[0.0, 0.0], 3).is_empty());
        let t = KdTree::build(&[[1.0, 1.0]; 50], 2).unwrap();
        assert_eq!(t.knn(&[1.0, 1.0], 3).len(), 3);
        assert_eq!(t.within(&[1.0, 1.0], 0.0).len(), 50);
        assert_eq!(
            KdTree::build(&[[0.0, f64::NAN]], 1).err(),
            Some(BuildError::NonFinite(0))
        );
    }

    #[test]
    fn low_dim_visits_few_points() {
        let mut rng = Rng(77);
        let pts: Vec<Point<2>> =
            (0..20_000).map(|_| rng.point(false)).collect();
        let t = KdTree::build(&pts, 8).unwrap();
        let mut total = 0;
        for _ in 0..100 {
            total += t.knn_counted(&rng.point(false), 1).1;
        }
        // 2차원에서는 질의당 수십 개만 본다(전수 탐색은 2만 개).
        assert!(total / 100 < 200, "{}", total / 100);
    }
}
