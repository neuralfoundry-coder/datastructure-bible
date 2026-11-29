//! 볼 트리(Omohundro 1989, Uhlmann 1991). 노드마다 자기 점을 모두
//! 감싸는 공(중심, 반지름)을 저장한다. 축과 무관한 거리 하한을
//! 쓰므로 데이터가 저차원 다양체 위에 있을 때 k-d 트리보다 강하다.

use crate::{dist2, KBest, Neighbor, Point, SpatialIndex};

struct Ball<const D: usize> {
    center: Point<D>,
    radius: f64,
    lo: usize,
    hi: usize,
    /// 자식 노드 번호. 잎이면 None.
    kids: Option<(usize, usize)>,
}

/// 정적 볼 트리.
pub struct BallTree<const D: usize> {
    pts: Vec<(Point<D>, usize)>,
    nodes: Vec<Ball<D>>,
}

impl<const D: usize> BallTree<D> {
    /// 중심 = 무게중심, 분할 = 퍼짐이 가장 큰 축의 중앙값.
    /// 시간 $O(n log n)$, 공간 $O(n)$. NaN 좌표는 미리 걸러야 한다.
    pub fn build(points: &[Point<D>], leaf: usize) -> Self {
        let leaf = leaf.max(1);
        let mut pts: Vec<_> = points.iter().copied().zip(0..).collect();
        let mut nodes = Vec::new();
        if pts.is_empty() {
            return BallTree { pts, nodes };
        }
        // (구간, 부모 노드 번호와 왼쪽/오른쪽 여부)
        let mut stack = vec![(0usize, pts.len(), usize::MAX, false)];
        while let Some((lo, hi, parent, right)) = stack.pop() {
            let s = &pts[lo..hi];
            let mut c = [0.0; D];
            for (p, _) in s {
                for a in 0..D {
                    c[a] += p[a];
                }
            }
            for x in c.iter_mut() {
                *x /= s.len() as f64;
            }
            let r2 =
                s.iter().map(|(p, _)| dist2(p, &c)).fold(0.0, f64::max);
            let id = nodes.len();
            nodes.push(Ball {
                center: c,
                radius: r2.sqrt(),
                lo,
                hi,
                kids: None,
            });
            if parent != usize::MAX {
                let k = nodes[parent].kids.get_or_insert((0, 0));
                if right {
                    k.1 = id;
                } else {
                    k.0 = id;
                }
            }
            if hi - lo > leaf {
                let a = spread_axis(&pts[lo..hi]);
                let m = (lo + hi) / 2;
                pts[lo..hi].select_nth_unstable_by(m - lo, |x, y| {
                    x.0[a].total_cmp(&y.0[a])
                });
                stack.push((lo, m, id, false));
                stack.push((m, hi, id, true));
            }
        }
        BallTree { pts, nodes }
    }

    /// 노드 수.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 공 밖의 질의점에서 공 안 어떤 점까지의 거리 제곱의 하한.
    /// 부동소수 오차로 정답을 잘라 내지 않도록 아주 조금 낮춘다.
    fn lower2(&self, n: usize, q: &Point<D>) -> f64 {
        let b = &self.nodes[n];
        let d = (dist2(q, &b.center).sqrt() - b.radius).max(0.0);
        d * d * (1.0 - 1e-9)
    }

    fn knn_rec(&self, n: usize, q: &Point<D>, best: &mut KBest) {
        let b = &self.nodes[n];
        match b.kids {
            None => {
                for (p, idx) in &self.pts[b.lo..b.hi] {
                    best.push(Neighbor {
                        d2: dist2(p, q),
                        idx: *idx,
                    });
                }
            }
            Some((l, r)) => {
                let (dl, dr) = (self.lower2(l, q), self.lower2(r, q));
                let order = if dl <= dr {
                    [(l, dl), (r, dr)]
                } else {
                    [(r, dr), (l, dl)]
                };
                for (c, d) in order {
                    if d <= best.bound() {
                        self.knn_rec(c, q, best);
                    }
                }
            }
        }
    }

    fn within_rec(
        &self,
        n: usize,
        q: &Point<D>,
        r: f64,
        out: &mut Vec<usize>,
    ) {
        let b = &self.nodes[n];
        if self.lower2(n, q) > r * r {
            return;
        }
        match b.kids {
            None => {
                for (p, idx) in &self.pts[b.lo..b.hi] {
                    if dist2(p, q) <= r * r {
                        out.push(*idx);
                    }
                }
            }
            Some((l, rr)) => {
                self.within_rec(l, q, r, out);
                self.within_rec(rr, q, r, out);
            }
        }
    }
}

fn spread_axis<const D: usize>(pts: &[(Point<D>, usize)]) -> usize {
    (0..D)
        .map(|a| {
            let lo =
                pts.iter().map(|p| p.0[a]).fold(f64::INFINITY, f64::min);
            let hi = pts
                .iter()
                .map(|p| p.0[a])
                .fold(f64::NEG_INFINITY, f64::max);
            (a, hi - lo)
        })
        .max_by(|x, y| x.1.total_cmp(&y.1))
        .map_or(0, |x| x.0)
}

impl<const D: usize> SpatialIndex<D> for BallTree<D> {
    fn knn(&self, q: &Point<D>, k: usize) -> Vec<Neighbor> {
        let mut best = KBest::new(k);
        if !self.nodes.is_empty() {
            self.knn_rec(0, q, &mut best);
        }
        best.into_sorted()
    }

    fn within(&self, q: &Point<D>, r: f64) -> Vec<usize> {
        let mut out = Vec::new();
        if !self.nodes.is_empty() {
            self.within_rec(0, q, r, &mut out);
        }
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
            let t = BallTree::build(&pts, 1 + rng.next() as usize % 8);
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
    fn random_against_brute() {
        check::<2>(11, false);
        check::<3>(12, true);
        check::<10>(13, false);
    }

    #[test]
    fn every_point_inside_its_ball() {
        let mut rng = Rng(5);
        let pts: Vec<Point<3>> =
            (0..500).map(|_| rng.point(false)).collect();
        let t = BallTree::build(&pts, 4);
        for b in &t.nodes {
            for (p, _) in &t.pts[b.lo..b.hi] {
                assert!(dist2(p, &b.center).sqrt() <= b.radius + 1e-12);
            }
        }
    }

    #[test]
    fn empty() {
        let t = BallTree::<2>::build(&[], 4);
        assert!(t.knn(&[0.0, 0.0], 1).is_empty());
        assert_eq!(t.node_count(), 0);
    }
}
