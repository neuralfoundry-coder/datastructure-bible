//! 정적 탐색 트리의 세 가지 메모리 배치.
//!
//! 키 `n`개를 높이 `h`인 완전 이진 탐색 트리(노드 `2^h - 1`개)에
//! 담는다. 남는 자리는 `None`(+무한대)으로 채운다. 노드는 BFS
//! 번호(뿌리 1, 왼쪽 자식 `2i`, 오른쪽 자식 `2i+1`)로 부르고,
//! 배치(layout)는 BFS 번호를 배열 위치로 바꾸는 함수다.

/// 배치 종류.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// BFS 순서 그대로(Eytzinger 배치).
    Bfs,
    /// 반 엠데 보아스(van Emde Boas) 재귀 배치.
    Veb,
}

/// 높이 `h` 트리의 노드를 vEB 순서로 `out`에 덧붙인다.
/// 위쪽 트리 높이는 `h/2`(내림), 아래쪽은 나머지다.
fn veb_order(root: usize, h: u32, out: &mut Vec<usize>) {
    if h == 1 {
        out.push(root);
        return;
    }
    let top = h / 2;
    let bottom = h - top;
    veb_order(root, top, out);
    // 위쪽 트리 잎의 자식들이 아래쪽 트리의 뿌리다.
    let first = root << top;
    for i in 0..(1usize << top) {
        veb_order(first + i, bottom, out);
    }
}

/// BFS 번호(1부터) -> vEB 배열 위치(0부터) 표.
///
/// O(2^h) 시간·공간. 실전에서는 표 없이 산술로 계산하기도 한다.
pub fn veb_positions(h: u32) -> Vec<usize> {
    let n = (1usize << h) - 1;
    let mut order = Vec::with_capacity(n);
    if h > 0 {
        veb_order(1, h, &mut order);
    }
    let mut pos = vec![0; n + 1];
    for (p, &bfs) in order.iter().enumerate() {
        pos[bfs] = p;
    }
    pos
}

/// 배치된 정적 탐색 트리.
#[derive(Debug, Clone)]
pub struct StaticTree<T> {
    h: u32,
    layout: Layout,
    /// 배열 위치 -> 키(`None`은 +무한대 채움)
    slots: Vec<Option<T>>,
    /// BFS 번호 -> 배열 위치(vEB일 때만 사용)
    pos: Vec<usize>,
}

impl<T: Ord + Clone> StaticTree<T> {
    /// 정렬된 `keys`로 트리를 만든다. O(n).
    pub fn build(keys: &[T], layout: Layout) -> Self {
        debug_assert!(keys.windows(2).all(|w| w[0] <= w[1]));
        let mut h = 0;
        while (1usize << h) - 1 < keys.len() {
            h += 1;
        }
        let n = (1usize << h) - 1;
        let pos = match layout {
            Layout::Veb => veb_positions(h),
            Layout::Bfs => Vec::new(),
        };
        let mut t = StaticTree {
            h,
            layout,
            slots: vec![None; n],
            pos,
        };
        let mut next = 0;
        if h > 0 {
            t.fill(1, keys, &mut next);
        }
        t
    }

    fn at(&self, bfs: usize) -> usize {
        match self.layout {
            Layout::Bfs => bfs - 1,
            Layout::Veb => self.pos[bfs],
        }
    }

    /// 중위 순회 순서로 키를 채운다.
    fn fill(&mut self, bfs: usize, keys: &[T], next: &mut usize) {
        if bfs > self.slots.len() {
            return;
        }
        self.fill(2 * bfs, keys, next);
        let p = self.at(bfs);
        self.slots[p] = keys.get(*next).cloned();
        *next += 1;
        self.fill(2 * bfs + 1, keys, next);
    }

    /// `x` 이상인 가장 작은 키. 방문한 배열 위치를 `touch`에 알린다.
    ///
    /// O(log n) 비교. 캐시 미스는 BFS 배치에서 약 log2(n/B),
    /// vEB 배치에서 약 log_B(n)의 4배 이하다.
    pub fn lower_bound_traced<F>(&self, x: &T, mut touch: F) -> Option<T>
    where
        F: FnMut(usize),
    {
        let mut bfs = 1;
        let mut best = None;
        for _ in 0..self.h {
            let p = self.at(bfs);
            touch(p);
            match &self.slots[p] {
                Some(k) if k < x => bfs = 2 * bfs + 1,
                other => {
                    if other.is_some() {
                        best = other.clone();
                    }
                    bfs *= 2;
                }
            }
        }
        best
    }

    pub fn lower_bound(&self, x: &T) -> Option<T> {
        self.lower_bound_traced(x, |_| {})
    }

    pub fn height(&self) -> u32 {
        self.h
    }
}

/// 정렬 배열 이진 탐색(비교 기준선). 방문 위치를 알린다.
pub fn sorted_lower_bound_traced<T: Ord, F: FnMut(usize)>(
    a: &[T],
    x: &T,
    mut touch: F,
) -> Option<usize> {
    let (mut lo, mut hi) = (0, a.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        touch(mid);
        if a[mid] < *x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    (lo < a.len()).then_some(lo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cachesim::CacheSim;
    use crate::Rng;

    #[test]
    fn veb_order_height4() {
        // 높이 4: 위 트리 {1,2,3}, 아래 트리 넷 {4,8,9} {5,10,11} ...
        let mut o = Vec::new();
        veb_order(1, 4, &mut o);
        assert_eq!(
            o,
            vec![1, 2, 3, 4, 8, 9, 5, 10, 11, 6, 12, 13, 7, 14, 15]
        );
    }

    #[test]
    fn positions_are_permutation() {
        for h in 0..12 {
            let pos = veb_positions(h);
            let mut seen: Vec<usize> = pos[1..].to_vec();
            seen.sort();
            let want: Vec<usize> = (0..(1usize << h) - 1).collect();
            assert_eq!(seen, want);
        }
    }

    #[test]
    fn empty_and_single() {
        for l in [Layout::Bfs, Layout::Veb] {
            let t: StaticTree<i32> = StaticTree::build(&[], l);
            assert_eq!(t.lower_bound(&5), None);
            let t = StaticTree::build(&[3], l);
            assert_eq!(t.lower_bound(&3), Some(3));
            assert_eq!(t.lower_bound(&4), None);
            assert_eq!(t.lower_bound(&i32::MIN), Some(3));
        }
    }

    #[test]
    fn random_against_partition_point() {
        let mut r = Rng::new(42);
        for round in 0..200 {
            let n = (r.below(300) + round % 3) as usize;
            let mut keys: Vec<i64> =
                (0..n).map(|_| r.below(1000) as i64).collect();
            keys.sort();
            let bfs = StaticTree::build(&keys, Layout::Bfs);
            let veb = StaticTree::build(&keys, Layout::Veb);
            for _ in 0..50 {
                let x = r.below(1100) as i64 - 50;
                let i = keys.partition_point(|k| *k < x);
                let want = keys.get(i).copied();
                assert_eq!(bfs.lower_bound(&x), want);
                assert_eq!(veb.lower_bound(&x), want);
                let j = sorted_lower_bound_traced(&keys, &x, |_| {});
                assert_eq!(j.map(|j| keys[j]), want);
            }
        }
    }

    /// 캐시 미스 비교: vEB가 정렬 배열·BFS보다 적어야 한다.
    #[test]
    fn veb_has_fewer_misses() {
        let h = 20;
        let n = (1usize << h) - 1;
        let keys: Vec<u64> = (0..n as u64).collect();
        let bfs = StaticTree::build(&keys, Layout::Bfs);
        let veb = StaticTree::build(&keys, Layout::Veb);
        let (cache, blk, sz) = (32 * 1024, 64, 8);
        let mut cs = [
            CacheSim::new(cache, blk),
            CacheSim::new(cache, blk),
            CacheSim::new(cache, blk),
        ];
        let mut r = Rng::new(1);
        for _ in 0..2000 {
            let x = r.below(n as u64);
            sorted_lower_bound_traced(&keys, &x, |p| {
                cs[0].access(p * sz);
            });
            bfs.lower_bound_traced(&x, |p| {
                cs[1].access(p * sz);
            });
            veb.lower_bound_traced(&x, |p| {
                cs[2].access(p * sz);
            });
        }
        let m: Vec<u64> = cs.iter().map(|c| c.misses).collect();
        println!("misses sorted={} bfs={} veb={}", m[0], m[1], m[2]);
        assert!(m[2] < m[0] && m[2] < m[1]);
    }
}
