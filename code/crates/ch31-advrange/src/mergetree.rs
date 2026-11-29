//! 머지 소트 트리: 세그먼트 트리의 각 노드가 구간을 정렬해 둔다.

/// 정적 배열에 대한 머지 소트 트리(반복형 배치).
///
/// - 노드 `i`는 자식 `2i`, `2i+1`의 정렬 목록을 병합해 갖는다.
/// - 메모리 O(n log n), 전처리 O(n log n).
/// - `count_le`는 O(log^2 n), `kth`는 값 이분 탐색으로 O(log^3 n).
pub struct MergeSortTree<T> {
    n: usize,
    node: Vec<Vec<T>>,
    values: Vec<T>,
}

fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            out.push(a[i].clone());
            i += 1;
        } else {
            out.push(b[j].clone());
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

impl<T: Ord + Clone> MergeSortTree<T> {
    /// 잎 `n + i`에 `a[i]`를 두고 위로 병합한다.
    pub fn new(a: &[T]) -> Self {
        let n = a.len();
        let mut node = vec![Vec::new(); 2 * n.max(1)];
        for (i, x) in a.iter().enumerate() {
            node[n + i] = vec![x.clone()];
        }
        for i in (1..n).rev() {
            node[i] = merge(&node[2 * i], &node[2 * i + 1]);
        }
        let mut values = a.to_vec();
        values.sort();
        values.dedup();
        Self { n, node, values }
    }

    /// `a[l..r]`에서 `x` 이하인 원소 수. O(log^2 n).
    pub fn count_le(&self, l: usize, r: usize, x: &T) -> usize {
        let (mut l, mut r) = (l + self.n, r.min(self.n) + self.n);
        let mut c = 0;
        let cnt = |v: &Vec<T>| v.partition_point(|y| y <= x);
        while l < r {
            if l & 1 == 1 {
                c += cnt(&self.node[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                c += cnt(&self.node[r]);
            }
            l >>= 1;
            r >>= 1;
        }
        c
    }

    /// `a[l..r]`의 `k`번째(0부터) 작은 값. 값 후보를 이분 탐색한다.
    pub fn kth(&self, l: usize, r: usize, k: usize) -> Option<&T> {
        if l >= r || k >= r.min(self.n).saturating_sub(l) {
            return None;
        }
        // count_le(v) > k 를 만족하는 가장 작은 값 v
        let (mut lo, mut hi) = (0, self.values.len() - 1);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.count_le(l, r, &self.values[mid]) > k {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        Some(&self.values[lo])
    }

    /// 모든 노드에 저장된 원소의 총수(메모리 측정용).
    pub fn stored(&self) -> usize {
        self.node.iter().map(Vec::len).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn small_example() {
        let a = [5, 1, 4, 2, 3, 9, 7];
        let t = MergeSortTree::new(&a);
        assert_eq!(t.count_le(1, 5, &3), 3);
        assert_eq!(t.kth(0, 7, 0), Some(&1));
        assert_eq!(t.kth(2, 6, 2), Some(&4));
        assert_eq!(t.kth(2, 6, 4), None);
    }

    #[test]
    fn random_against_naive() {
        let mut rng = Rng::new(2024);
        for n in [1usize, 3, 10, 33, 128] {
            let a: Vec<u32> =
                (0..n).map(|_| rng.below(50) as u32).collect();
            let t = MergeSortTree::new(&a);
            for _ in 0..300 {
                let l = rng.below(n + 1);
                let r = l + rng.below(n + 1 - l);
                let mut s = a[l..r].to_vec();
                s.sort();
                let x = rng.below(55) as u32;
                let want = s.iter().filter(|&&y| y <= x).count();
                assert_eq!(t.count_le(l, r, &x), want);
                let k = rng.below(s.len() + 1);
                assert_eq!(t.kth(l, r, k), s.get(k));
            }
        }
    }

    #[test]
    fn memory_is_n_log_n() {
        let a: Vec<u32> = (0..1024).collect();
        let t = MergeSortTree::new(&a);
        // 높이 11개 층(잎 포함)마다 1024개씩
        assert_eq!(t.stored(), 1024 * 11);
    }
}
