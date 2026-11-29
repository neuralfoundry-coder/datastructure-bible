//! 전수 탐색: 모든 점과 거리를 잰다. 테스트의 기준값이다.

use crate::{dist2, KBest, Neighbor, Point, SpatialIndex};

/// 점 목록을 그대로 들고 있는 "색인". 질의 $O(n log k)$.
pub struct Brute<const D: usize> {
    pub pts: Vec<Point<D>>,
}

impl<const D: usize> SpatialIndex<D> for Brute<D> {
    fn knn(&self, q: &Point<D>, k: usize) -> Vec<Neighbor> {
        let mut best = KBest::new(k);
        for (idx, p) in self.pts.iter().enumerate() {
            best.push(Neighbor {
                d2: dist2(p, q),
                idx,
            });
        }
        best.into_sorted()
    }

    fn within(&self, q: &Point<D>, r: f64) -> Vec<usize> {
        let r2 = r * r;
        (0..self.pts.len())
            .filter(|&i| dist2(&self.pts[i], q) <= r2)
            .collect()
    }
}
