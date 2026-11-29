//! 퍼시스턴트 세그먼트 트리: 경로 복사로 모든 버전을 보존한다.

/// 아레나에 저장되는 노드. 자식은 인덱스로 가리킨다.
/// 0번 노드는 "빈 트리"를 뜻하는 공유 노드로, 자식도 0번이다.
#[derive(Clone, Copy, Debug)]
struct Node {
    left: u32,
    right: u32,
    sum: i64,
}

/// 점 갱신·구간 합 퍼시스턴트 세그먼트 트리.
///
/// - 버전 0은 길이 `n`의 0 배열이다. 생성은 O(1)이다.
/// - `add`는 기존 버전을 고치지 않고 새 버전을 만든다.
///   시간·추가 메모리 모두 O(log n)이다.
/// - `sum`은 임의의 과거 버전에 대해 O(log n)이다.
pub struct PersistentSegTree {
    n: usize,
    nodes: Vec<Node>,
    roots: Vec<u32>,
}

impl PersistentSegTree {
    /// 길이 `n`인 0 배열을 버전 0으로 갖는 트리를 만든다.
    pub fn new(n: usize) -> Self {
        let empty = Node {
            left: 0,
            right: 0,
            sum: 0,
        };
        Self {
            n,
            nodes: vec![empty],
            roots: vec![0],
        }
    }

    /// 지금까지 만든 버전 수.
    pub fn versions(&self) -> usize {
        self.roots.len()
    }

    /// 아레나의 노드 수(메모리 사용량 측정용).
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 버전 `v`에서 `a[i] += delta`를 적용한 새 버전을 만들고
    /// 그 번호를 돌려준다. O(log n).
    pub fn add(&mut self, v: usize, i: usize, delta: i64) -> usize {
        assert!(i < self.n, "index out of range");
        let root = self.add_rec(self.roots[v], 0, self.n, i, delta);
        self.roots.push(root);
        self.roots.len() - 1
    }

    fn add_rec(
        &mut self,
        t: u32,
        lo: usize,
        hi: usize,
        i: usize,
        d: i64,
    ) -> u32 {
        // 경로 위의 노드만 복사한다. 나머지 자식은 공유한다.
        let mut node = self.nodes[t as usize];
        node.sum += d;
        if hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if i < mid {
                node.left = self.add_rec(node.left, lo, mid, i, d);
            } else {
                node.right = self.add_rec(node.right, mid, hi, i, d);
            }
        }
        let id = u32::try_from(self.nodes.len()).expect("arena full");
        self.nodes.push(node);
        id
    }

    /// 버전 `v`에서 구간 `[l, r)`의 합. O(log n).
    pub fn sum(&self, v: usize, l: usize, r: usize) -> i64 {
        self.sum_rec(self.roots[v], 0, self.n, l, r.min(self.n))
    }

    fn sum_rec(
        &self,
        t: u32,
        lo: usize,
        hi: usize,
        l: usize,
        r: usize,
    ) -> i64 {
        if t == 0 || r <= lo || hi <= l {
            return 0;
        }
        let node = &self.nodes[t as usize];
        if l <= lo && hi <= r {
            return node.sum;
        }
        let mid = lo + (hi - lo) / 2;
        self.sum_rec(node.left, lo, mid, l, r)
            + self.sum_rec(node.right, mid, hi, l, r)
    }

    /// 두 버전의 차이 `vb - va`를 빈도 배열로 보고, 0부터 센
    /// `k`번째 원소가 있는 위치를 찾는다. O(log n).
    pub fn kth_between(
        &self,
        va: usize,
        vb: usize,
        k: i64,
    ) -> Option<usize> {
        let (mut ta, mut tb) = (self.roots[va], self.roots[vb]);
        let at = |t: u32| &self.nodes[t as usize];
        let total = at(tb).sum - at(ta).sum;
        if k < 0 || k >= total || self.n == 0 {
            return None;
        }
        let mut k = k;
        let (mut lo, mut hi) = (0, self.n);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            let (la, lb) = (at(ta).left, at(tb).left);
            let cnt = at(lb).sum - at(la).sum;
            if k < cnt {
                (ta, tb, hi) = (la, lb, mid);
            } else {
                k -= cnt;
                (ta, tb, lo) = (at(ta).right, at(tb).right, mid);
            }
        }
        Some(lo)
    }
}

/// 정적 배열의 구간 k번째 작은 값 질의.
/// 전처리 O(n log n), 질의 O(log n), 메모리 O(n log n).
pub struct RangeKth<T> {
    sorted: Vec<T>,
    tree: PersistentSegTree,
}

impl<T: Ord + Clone> RangeKth<T> {
    /// 접두사마다 버전을 하나씩 만든다. 버전 `i`는 `a[..i]`의
    /// 값 빈도를 담는다.
    pub fn new(a: &[T]) -> Self {
        let mut sorted = a.to_vec();
        sorted.sort();
        sorted.dedup();
        let mut tree = PersistentSegTree::new(sorted.len());
        for (i, x) in a.iter().enumerate() {
            let rank = sorted.binary_search(x).unwrap();
            let v = tree.add(i, rank, 1);
            debug_assert_eq!(v, i + 1);
        }
        Self { sorted, tree }
    }

    /// `a[l..r]`을 정렬했을 때 `k`번째(0부터) 값.
    pub fn kth(&self, l: usize, r: usize, k: usize) -> Option<&T> {
        if l >= r {
            return None;
        }
        let pos = self.tree.kth_between(l, r, k as i64)?;
        Some(&self.sorted[pos])
    }

    /// `a[l..r]`에서 `x` 이하인 원소 수.
    pub fn count_le(&self, l: usize, r: usize, x: &T) -> usize {
        let m = self.sorted.partition_point(|y| y <= x);
        let c = self.tree.sum(r, 0, m) - self.tree.sum(l, 0, m);
        c as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn old_versions_are_unchanged() {
        let mut t = PersistentSegTree::new(8);
        let v1 = t.add(0, 3, 5);
        let v2 = t.add(v1, 6, 2);
        let v3 = t.add(v1, 3, -5);
        assert_eq!(t.sum(0, 0, 8), 0);
        assert_eq!(t.sum(v1, 0, 8), 5);
        assert_eq!(t.sum(v2, 0, 8), 7);
        assert_eq!(t.sum(v3, 0, 8), 0);
        assert_eq!(t.sum(v2, 4, 8), 2);
    }

    #[test]
    fn random_versions_match_copies() {
        let mut rng = Rng::new(31);
        let n = 37;
        let mut t = PersistentSegTree::new(n);
        let mut copies = vec![vec![0i64; n]];
        for _ in 0..400 {
            let v = rng.below(copies.len());
            let i = rng.below(n);
            let d = rng.below(21) as i64 - 10;
            let nv = t.add(v, i, d);
            let mut c = copies[v].clone();
            c[i] += d;
            copies.push(c);
            assert_eq!(nv, copies.len() - 1);
            let q = rng.below(copies.len());
            let l = rng.below(n + 1);
            let r = l + rng.below(n + 1 - l);
            let want: i64 = copies[q][l..r].iter().sum();
            assert_eq!(t.sum(q, l, r), want);
        }
        // 갱신 한 번에 노드는 높이+1 개만 늘어난다.
        assert!(t.node_count() <= 1 + 400 * 7);
    }

    #[test]
    fn range_kth_matches_sorting() {
        let mut rng = Rng::new(7);
        for n in [0usize, 1, 2, 5, 64, 100] {
            let a: Vec<i32> =
                (0..n).map(|_| rng.below(20) as i32 - 10).collect();
            let rk = RangeKth::new(&a);
            for _ in 0..200 {
                let l = rng.below(n + 1);
                let r = l + rng.below(n + 1 - l);
                let mut s = a[l..r].to_vec();
                s.sort();
                let k = rng.below(s.len() + 2);
                assert_eq!(rk.kth(l, r, k), s.get(k));
                let x = rng.below(24) as i32 - 12;
                let c = s.iter().filter(|&&y| y <= x).count();
                assert_eq!(rk.count_le(l, r, &x), c);
            }
        }
    }
}
