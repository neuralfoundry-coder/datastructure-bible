//! 점 영역(PR) 직교 트리. D=2 쿼드트리, D=3 옥트리.
//!
//! 공간(축 정렬 상자)을 늘 *가운데*에서 2^D 개로 나눈다. 분할 위치가
//! 데이터와 무관하므로 삽입 순서에 상관없이 모양이 같고, 갱신이 쉽다.
//! 잎 하나에 점을 `cap` 개까지 담고, 넘치면 나눈다.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// D 차원 점.
pub type Point<const D: usize> = [f64; D];

/// 축 정렬 상자 `[lo, hi)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb<const D: usize> {
    pub lo: Point<D>,
    pub hi: Point<D>,
}

impl<const D: usize> Aabb<D> {
    /// 점이 상자 안(반열린 구간)에 있는가.
    pub fn contains(&self, p: &Point<D>) -> bool {
        (0..D).all(|i| self.lo[i] <= p[i] && p[i] < self.hi[i])
    }
    /// 두 상자가 겹치는가(닫힌 질의 상자 `q` 와).
    fn meets_closed(&self, q: &Aabb<D>) -> bool {
        (0..D).all(|i| self.lo[i] <= q.hi[i] && q.lo[i] < self.hi[i])
    }
    /// 가운데 점.
    fn center(&self) -> Point<D> {
        let mut c = [0.0; D];
        for i in 0..D {
            c[i] = 0.5 * (self.lo[i] + self.hi[i]);
        }
        c
    }
    /// `k` 번째 자식 상자. 비트 i 가 1 이면 축 i 의 위쪽 절반.
    fn child(&self, k: usize) -> Aabb<D> {
        let c = self.center();
        let mut b = *self;
        for i in 0..D {
            if k >> i & 1 == 1 {
                b.lo[i] = c[i];
            } else {
                b.hi[i] = c[i];
            }
        }
        b
    }
    /// 점에서 상자까지 거리 제곱(안이면 0).
    fn dist2(&self, p: &Point<D>) -> f64 {
        let mut s = 0.0;
        for i in 0..D {
            let d = (self.lo[i] - p[i]).max(p[i] - self.hi[i]).max(0.0);
            s += d * d;
        }
        s
    }
}

fn dist2<const D: usize>(a: &Point<D>, b: &Point<D>) -> f64 {
    (0..D).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

enum Node<const D: usize> {
    Leaf(Vec<(Point<D>, u64)>),
    /// 자식 2^D 개.
    Inner(Box<[Node<D>]>),
}

/// 삽입 오류.
#[derive(Debug, PartialEq)]
pub enum InsertError {
    /// 점이 경계 상자 밖이거나 NaN 이다.
    OutOfBounds,
}

/// PR 직교 트리.
pub struct Orthtree<const D: usize> {
    root: Node<D>,
    bounds: Aabb<D>,
    cap: usize,
    max_depth: usize,
    len: usize,
}

/// 2차원 쿼드트리.
pub type Quadtree = Orthtree<2>;
/// 3차원 옥트리.
pub type Octree = Orthtree<3>;

impl<const D: usize> Orthtree<D> {
    /// 경계 상자, 잎 용량, 최대 깊이. 최대 깊이는 같은 점이 잔뜩
    /// 들어왔을 때 끝없이 나누는 것을 막는 안전장치다.
    pub fn new(bounds: Aabb<D>, cap: usize, max_depth: usize) -> Self {
        Orthtree {
            root: Node::Leaf(Vec::new()),
            bounds,
            cap: cap.max(1),
            max_depth,
            len: 0,
        }
    }

    /// 점 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 삽입. 깊이 $O(min(h, "max_depth"))$, h 는 점 사이 최소 거리에
    /// 대한 상자 크기의 로그 비율.
    pub fn insert(
        &mut self,
        p: Point<D>,
        id: u64,
    ) -> Result<(), InsertError> {
        if !self.bounds.contains(&p) {
            return Err(InsertError::OutOfBounds);
        }
        let (cap, md) = (self.cap, self.max_depth);
        let mut node = &mut self.root;
        let mut b = self.bounds;
        let mut depth = 0;
        loop {
            match node {
                Node::Leaf(v) if v.len() < cap || depth >= md => {
                    v.push((p, id));
                    self.len += 1;
                    return Ok(());
                }
                Node::Leaf(v) => {
                    // 넘쳤다: 2^D 개로 나누고 점을 다시 나눠 담는다.
                    let old = std::mem::take(v);
                    let mut kids: Vec<Node<D>> = (0..1 << D)
                        .map(|_| Node::Leaf(Vec::new()))
                        .collect();
                    let c = b.center();
                    for (q, qid) in old {
                        if let Node::Leaf(cv) = &mut kids[slot(&c, &q)] {
                            cv.push((q, qid));
                        }
                    }
                    *node = Node::Inner(kids.into_boxed_slice());
                }
                Node::Inner(kids) => {
                    let k = slot(&b.center(), &p);
                    b = b.child(k);
                    node = &mut kids[k];
                    depth += 1;
                }
            }
        }
    }

    /// (점, id) 하나를 지운다. 형제가 모두 잎이고 합쳐 `cap` 이하면
    /// 부모로 합친다(병합). 지웠으면 true.
    pub fn remove(&mut self, p: &Point<D>, id: u64) -> bool {
        if !self.bounds.contains(p) {
            return false;
        }
        let cap = self.cap;
        let removed = remove_rec(&mut self.root, self.bounds, p, id, cap);
        if removed {
            self.len -= 1;
        }
        removed
    }

    /// 닫힌 상자 `q` 안의 점 id(정렬).
    pub fn query_box(&self, q: &Aabb<D>) -> Vec<u64> {
        let mut out = Vec::new();
        let mut stack = vec![(&self.root, self.bounds)];
        while let Some((n, b)) = stack.pop() {
            if !b.meets_closed(q) {
                continue;
            }
            match n {
                Node::Leaf(v) => {
                    for (p, id) in v {
                        if (0..D)
                            .all(|i| q.lo[i] <= p[i] && p[i] <= q.hi[i])
                        {
                            out.push(*id);
                        }
                    }
                }
                Node::Inner(kids) => {
                    for (k, c) in kids.iter().enumerate() {
                        stack.push((c, b.child(k)));
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// 가장 가까운 k 개: (거리 제곱, id), 가까운 순(동점은 id 순).
    /// 최선 우선 탐색: 노드를 "상자까지 거리" 순으로 꺼낸다.
    pub fn knn(&self, q: &Point<D>, k: usize) -> Vec<(f64, u64)> {
        // 후보 최대 힙과 노드 최소 힙. f64 는 비트로 바꿔 순서를 쓴다
        // (음이 아닌 유한 f64 는 비트 순서 = 값 순서).
        let key = |d: f64| d.to_bits();
        let mut best: BinaryHeap<(u64, u64)> = BinaryHeap::new();
        let mut frontier = BinaryHeap::new();
        let mut nodes = vec![(&self.root, self.bounds)];
        frontier.push(Reverse((key(self.bounds.dist2(q)), 0usize)));
        while let Some(Reverse((d, i))) = frontier.pop() {
            if k == 0 || (best.len() == k && d > best.peek().unwrap().0) {
                break;
            }
            let (n, b) = nodes[i];
            match n {
                Node::Leaf(v) => {
                    for (p, id) in v {
                        let c = (key(dist2(p, q)), *id);
                        if best.len() < k {
                            best.push(c);
                        } else if c < *best.peek().unwrap() {
                            best.pop();
                            best.push(c);
                        }
                    }
                }
                Node::Inner(kids) => {
                    for (j, c) in kids.iter().enumerate() {
                        let cb = b.child(j);
                        nodes.push((c, cb));
                        frontier.push(Reverse((
                            key(cb.dist2(q)),
                            nodes.len() - 1,
                        )));
                    }
                }
            }
        }
        let mut v: Vec<_> = best.into_iter().collect();
        v.sort_unstable();
        v.into_iter()
            .map(|(d, id)| (f64::from_bits(d), id))
            .collect()
    }

    /// (내부 노드 수, 잎 수, 최대 깊이).
    pub fn shape(&self) -> (usize, usize, usize) {
        let (mut inner, mut leaves, mut depth) = (0, 0, 0);
        let mut stack = vec![(&self.root, 0)];
        while let Some((n, d)) = stack.pop() {
            depth = depth.max(d);
            match n {
                Node::Leaf(_) => leaves += 1,
                Node::Inner(k) => {
                    inner += 1;
                    stack.extend(k.iter().map(|c| (c, d + 1)));
                }
            }
        }
        (inner, leaves, depth)
    }
}

/// 점이 들어갈 자식 번호. 가운데와 같은 좌표는 위쪽 절반으로.
fn slot<const D: usize>(c: &Point<D>, p: &Point<D>) -> usize {
    (0..D).filter(|&i| p[i] >= c[i]).map(|i| 1 << i).sum()
}

fn remove_rec<const D: usize>(
    n: &mut Node<D>,
    b: Aabb<D>,
    p: &Point<D>,
    id: u64,
    cap: usize,
) -> bool {
    match n {
        Node::Leaf(v) => {
            match v.iter().position(|(q, i)| q == p && *i == id) {
                Some(k) => {
                    v.swap_remove(k);
                    true
                }
                None => false,
            }
        }
        Node::Inner(kids) => {
            let k = slot(&b.center(), p);
            if !remove_rec(&mut kids[k], b.child(k), p, id, cap) {
                return false;
            }
            // 자식이 모두 잎이고 합계가 cap 이하면 하나로 합친다.
            let mut total = 0;
            for c in kids.iter() {
                match c {
                    Node::Leaf(v) => total += v.len(),
                    Node::Inner(_) => return true,
                }
            }
            if total <= cap {
                let mut all = Vec::with_capacity(total);
                for c in kids.iter_mut() {
                    if let Node::Leaf(v) = c {
                        all.append(v);
                    }
                }
                *n = Node::Leaf(all);
            }
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    fn unit<const D: usize>() -> Aabb<D> {
        Aabb {
            lo: [0.0; D],
            hi: [1.0; D],
        }
    }

    fn rand_pt<const D: usize>(r: &mut Rng, grid: bool) -> Point<D> {
        let mut p = [0.0; D];
        for x in p.iter_mut() {
            *x = if grid {
                r.below(8) as f64 / 8.0
            } else {
                r.unit()
            };
        }
        p
    }

    /// 무작위 삽입·삭제·질의를 Vec 전수 탐색과 비교한다.
    fn check<const D: usize>(seed: u64, grid: bool) {
        let mut r = Rng(seed);
        for _ in 0..30 {
            let cap = 1 + r.below(6) as usize;
            let mut t = Orthtree::<D>::new(unit(), cap, 12);
            let mut naive: Vec<(Point<D>, u64)> = Vec::new();
            let mut next_id = 0u64;
            for _ in 0..400 {
                match r.below(10) {
                    0..=5 => {
                        let p = rand_pt(&mut r, grid);
                        t.insert(p, next_id).unwrap();
                        naive.push((p, next_id));
                        next_id += 1;
                    }
                    6..=7 if !naive.is_empty() => {
                        let i = r.below(naive.len() as u64) as usize;
                        let (p, id) = naive.swap_remove(i);
                        assert!(t.remove(&p, id));
                        assert!(!t.remove(&p, id));
                    }
                    _ => {
                        let a = rand_pt::<D>(&mut r, grid);
                        let c = rand_pt::<D>(&mut r, grid);
                        let mut q = Aabb { lo: a, hi: c };
                        for i in 0..D {
                            if q.lo[i] > q.hi[i] {
                                std::mem::swap(&mut q.lo[i], &mut q.hi[i]);
                            }
                        }
                        let mut want: Vec<u64> = naive
                            .iter()
                            .filter(|(p, _)| {
                                (0..D).all(|i| {
                                    q.lo[i] <= p[i] && p[i] <= q.hi[i]
                                })
                            })
                            .map(|x| x.1)
                            .collect();
                        want.sort_unstable();
                        assert_eq!(t.query_box(&q), want);
                        let k = r.below(6) as usize;
                        let mut all: Vec<(u64, u64)> = naive
                            .iter()
                            .map(|(p, id)| (dist2(p, &a).to_bits(), *id))
                            .collect();
                        all.sort_unstable();
                        let want: Vec<_> = all
                            .into_iter()
                            .take(k)
                            .map(|(d, id)| (f64::from_bits(d), id))
                            .collect();
                        assert_eq!(t.knn(&a, k), want);
                    }
                }
                assert_eq!(t.len(), naive.len());
            }
        }
    }

    #[test]
    fn quadtree_random() {
        check::<2>(1, false);
        check::<2>(2, true);
    }

    #[test]
    fn octree_random() {
        check::<3>(3, false);
        check::<3>(4, true);
    }

    #[test]
    fn duplicates_stop_at_max_depth() {
        let mut t = Quadtree::new(unit(), 2, 10);
        for i in 0..1000 {
            t.insert([0.3, 0.3], i).unwrap();
        }
        let (_, _, depth) = t.shape();
        assert_eq!(depth, 10);
        assert_eq!(
            t.query_box(&Aabb {
                lo: [0.3; 2],
                hi: [0.3; 2]
            })
            .len(),
            1000
        );
    }

    #[test]
    fn rejects_out_of_bounds_and_nan() {
        let mut t = Quadtree::new(unit(), 4, 8);
        assert_eq!(t.insert([1.0, 0.5], 0), Err(InsertError::OutOfBounds));
        assert_eq!(
            t.insert([f64::NAN, 0.5], 0),
            Err(InsertError::OutOfBounds)
        );
        assert!(t.is_empty());
    }

    #[test]
    fn remove_merges_back_to_single_leaf() {
        let mut t = Quadtree::new(unit(), 2, 10);
        let pts = [[0.1, 0.1], [0.9, 0.9], [0.1, 0.9], [0.9, 0.1]];
        for (i, p) in pts.iter().enumerate() {
            t.insert(*p, i as u64).unwrap();
        }
        assert!(t.shape().0 >= 1);
        for (i, p) in pts.iter().enumerate().skip(2) {
            assert!(t.remove(p, i as u64));
        }
        assert_eq!(t.shape(), (0, 1, 0));
    }
}
