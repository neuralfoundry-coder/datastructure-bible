//! 41장: k-d 트리와 볼 트리.
//!
//! - [`kdtree`]: 축 정렬 분할 트리. 중앙값 분할로 균형 있게 만든다.
//! - [`balltree`]: 공(중심 + 반지름)으로 감싸는 계층 트리.
//! - [`brute`]: 테스트 기준이 되는 전수 탐색.
//!
//! 점은 `[f64; D]` 이고 거리는 유클리드 거리의 제곱으로 비교한다.

pub mod balltree;
pub mod brute;
pub mod kdtree;

/// D 차원 점.
pub type Point<const D: usize> = [f64; D];

/// 유클리드 거리의 제곱. 제곱근을 피하면 비교가 빠르고 정확하다.
pub fn dist2<const D: usize>(a: &Point<D>, b: &Point<D>) -> f64 {
    let mut s = 0.0;
    for i in 0..D {
        let d = a[i] - b[i];
        s += d * d;
    }
    s
}

/// 최근접 이웃 후보: (거리 제곱, 원래 색인). 거리가 같으면 색인이
/// 작은 쪽이 앞선다. NaN 은 넣지 않는다고 가정한다(빌드 때 거른다).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neighbor {
    pub d2: f64,
    pub idx: usize,
}

impl Eq for Neighbor {}

impl Ord for Neighbor {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.d2.total_cmp(&o.d2).then(self.idx.cmp(&o.idx))
    }
}

impl PartialOrd for Neighbor {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

/// 크기 k 의 최대 힙으로 "지금까지 가장 가까운 k 개"를 유지한다.
pub struct KBest {
    k: usize,
    heap: std::collections::BinaryHeap<Neighbor>,
}

impl KBest {
    /// 빈 후보 목록.
    pub fn new(k: usize) -> Self {
        KBest {
            k,
            heap: std::collections::BinaryHeap::with_capacity(k + 1),
        }
    }
    /// 가지치기 반지름의 제곱: 후보가 k 개 미만이면 무한대.
    pub fn bound(&self) -> f64 {
        if self.heap.len() < self.k {
            f64::INFINITY
        } else {
            self.heap.peek().map_or(f64::INFINITY, |n| n.d2)
        }
    }
    /// 후보를 넣는다. $O(log k)$.
    pub fn push(&mut self, n: Neighbor) {
        if self.k == 0 {
            return;
        }
        if self.heap.len() < self.k {
            self.heap.push(n);
        } else if n < *self.heap.peek().unwrap() {
            self.heap.pop();
            self.heap.push(n);
        }
    }
    /// 가까운 순으로 정렬해 돌려준다.
    pub fn into_sorted(self) -> Vec<Neighbor> {
        self.heap.into_sorted_vec()
    }
}

/// 공간 색인의 공통 인터페이스.
pub trait SpatialIndex<const D: usize> {
    /// 가장 가까운 k 개(가까운 순).
    fn knn(&self, q: &Point<D>, k: usize) -> Vec<Neighbor>;
    /// 거리 r 이내의 모든 점 색인(정렬).
    fn within(&self, q: &Point<D>, r: f64) -> Vec<usize>;
}

/// 테스트용 의사 난수 생성기.
#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    /// [0, 1) 균등 실수.
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn point<const D: usize>(&mut self, grid: bool) -> Point<D> {
        let mut p = [0.0; D];
        for x in p.iter_mut() {
            // grid=true 면 정수 좌표로 같은 거리·같은 점을 많이 만든다.
            *x = if grid {
                (self.next() % 5) as f64
            } else {
                self.unit()
            };
        }
        p
    }
}
