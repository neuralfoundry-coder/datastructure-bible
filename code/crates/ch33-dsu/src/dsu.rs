//! 경로 압축과 크기 합치기를 쓰는 표준 유니온–파인드.

/// 서로소 집합 자료구조.
///
/// `parent[x] == x`이면 `x`는 대표(루트)다. 루트의 `size`만 의미가
/// 있다. `find`·`union`은 분할 상환 O(α(n))이고, α는 아커만 함수의
/// 역함수라 현실의 모든 n에서 4 이하다.
#[derive(Clone, Debug)]
pub struct Dsu {
    parent: Vec<u32>,
    size: Vec<u32>,
    sets: usize,
}

impl Dsu {
    /// 원소 `0..n`이 각자 집합 하나씩인 상태. O(n).
    pub fn new(n: usize) -> Self {
        assert!(n <= u32::MAX as usize, "too many elements");
        Self {
            parent: (0..n as u32).collect(),
            size: vec![1; n],
            sets: n,
        }
    }

    /// 원소 수.
    pub fn len(&self) -> usize {
        self.parent.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }

    /// 집합 수.
    pub fn sets(&self) -> usize {
        self.sets
    }

    /// `x`의 대표. 두 번 훑는 반복형 경로 압축:
    /// 먼저 루트를 찾고, 다시 올라가며 모두 루트를 가리키게 한다.
    /// 재귀가 없어 사슬이 길어도 스택이 넘치지 않는다.
    pub fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] as usize != root {
            root = self.parent[root] as usize;
        }
        let mut cur = x;
        while cur != root {
            let next = self.parent[cur] as usize;
            self.parent[cur] = root as u32;
            cur = next;
        }
        root
    }

    /// 경로 반감(path halving): 한 번 훑으며 할아버지를 가리키게
    /// 한다. 같은 O(α(n)) 한계를 갖고 쓰기가 절반이다.
    pub fn find_halving(&mut self, mut x: usize) -> usize {
        while self.parent[x] as usize != x {
            let gp = self.parent[self.parent[x] as usize];
            self.parent[x] = gp;
            x = gp as usize;
        }
        x
    }

    /// 압축 없이 대표만 찾는다(읽기 전용, O(log n)).
    pub fn find_const(&self, mut x: usize) -> usize {
        while self.parent[x] as usize != x {
            x = self.parent[x] as usize;
        }
        x
    }

    /// 두 집합을 합친다. 이미 같으면 `false`.
    /// 작은 트리를 큰 트리 밑에 붙여 높이를 O(log n)으로 묶는다.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra as u32;
        self.size[ra] += self.size[rb];
        self.sets -= 1;
        true
    }

    pub fn same(&mut self, a: usize, b: usize) -> bool {
        self.find(a) == self.find(b)
    }

    /// `x`가 속한 집합의 크기.
    pub fn size_of(&mut self, x: usize) -> usize {
        let r = self.find(x);
        self.size[r] as usize
    }

    /// 압축 없이 잰 가장 깊은 노드의 깊이(실험용).
    pub fn max_depth(&self) -> usize {
        (0..self.len())
            .map(|mut x| {
                let mut d = 0;
                while self.parent[x] as usize != x {
                    x = self.parent[x] as usize;
                    d += 1;
                }
                d
            })
            .max()
            .unwrap_or(0)
    }
}

/// 크루스칼 최소 신장 트리. 간선 `(w, u, v)`를 가중치 순으로 보며
/// 서로 다른 집합을 잇는 간선만 고른다. O(m log m).
pub fn kruskal<W: Ord + Copy>(
    n: usize,
    edges: &[(W, usize, usize)],
) -> Vec<(W, usize, usize)> {
    let mut sorted = edges.to_vec();
    sorted.sort_by_key(|e| e.0);
    let mut d = Dsu::new(n);
    let mut tree = Vec::with_capacity(n.saturating_sub(1));
    for e in sorted {
        if d.union(e.1, e.2) {
            tree.push(e);
        }
    }
    tree
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{naive_labels, Rng};

    #[test]
    fn basic() {
        let mut d = Dsu::new(6);
        assert!(d.union(0, 1));
        assert!(d.union(2, 3));
        assert!(!d.union(1, 0));
        assert!(d.union(1, 3));
        assert!(d.same(0, 2));
        assert!(!d.same(0, 4));
        assert_eq!(d.size_of(3), 4);
        assert_eq!(d.sets(), 3);
    }

    #[test]
    fn random_against_bfs_labels() {
        let mut r = Rng(33);
        for n in [1usize, 2, 10, 100, 500] {
            let mut d = Dsu::new(n);
            let mut edges = Vec::new();
            for step in 0..3 * n {
                let (a, b) = (r.below(n), r.below(n));
                let merged = d.union(a, b);
                let before = naive_labels(n, &edges);
                assert_eq!(merged, before[a] != before[b]);
                edges.push((a, b));
                if step % 7 == 0 {
                    let lab = naive_labels(n, &edges);
                    for _ in 0..20 {
                        let (x, y) = (r.below(n), r.below(n));
                        let f = if r.below(2) == 0 {
                            d.find(x) == d.find(y)
                        } else {
                            d.find_halving(x) == d.find_halving(y)
                        };
                        assert_eq!(f, lab[x] == lab[y]);
                    }
                }
            }
            let lab = naive_labels(n, &edges);
            let mut k: Vec<usize> = lab.clone();
            k.sort();
            k.dedup();
            assert_eq!(d.sets(), k.len());
        }
    }

    #[test]
    fn union_by_size_keeps_height_logarithmic() {
        // 압축을 쓰지 않는 find_const만 쓰도록 union 대신 직접 합친다.
        let n = 1 << 12;
        let mut d = Dsu::new(n);
        // 같은 크기끼리 합치는 최악의 패턴: 높이가 정확히 log2 n
        let mut step = 1;
        while step < n {
            for i in (0..n).step_by(2 * step) {
                let (ra, rb) = (d.find_const(i), d.find_const(i + step));
                d.parent[rb] = ra as u32;
                d.size[ra] += d.size[rb];
            }
            step *= 2;
        }
        assert_eq!(d.max_depth(), 12);
    }

    #[test]
    fn long_chain_does_not_overflow_stack() {
        let n = 1_000_000;
        let mut d = Dsu::new(n);
        for i in 1..n {
            d.parent[i] = (i - 1) as u32; // 일부러 만든 사슬
        }
        assert_eq!(d.find(n - 1), 0);
        assert_eq!(d.max_depth(), 1);
    }

    #[test]
    fn kruskal_small() {
        let e = [(4, 0, 1), (1, 1, 2), (3, 0, 2), (2, 2, 3), (5, 1, 3)];
        let t = kruskal(4, &e);
        let w: i32 = t.iter().map(|x| x.0).sum();
        assert_eq!(t.len(), 3);
        assert_eq!(w, 6);
    }
}
