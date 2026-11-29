//! 34장: 동적 트리. 링크–컷 트리와 오일러 투어 트리.

pub mod ett;
pub mod lct;

pub use ett::EulerTourForest;
pub use lct::LinkCut;

/// 테스트용 나이브 숲: 인접 집합 + 매번 BFS. 질의 O(n).
#[derive(Clone, Debug)]
pub struct NaiveForest {
    adj: Vec<Vec<usize>>,
}

impl NaiveForest {
    pub fn new(n: usize) -> Self {
        NaiveForest {
            adj: vec![Vec::new(); n],
        }
    }

    /// `u`에서 `v`까지의 경로(정점 목록). 없으면 `None`.
    pub fn path(&self, u: usize, v: usize) -> Option<Vec<usize>> {
        let n = self.adj.len();
        let mut prev = vec![usize::MAX; n];
        let mut q = std::collections::VecDeque::from([u]);
        prev[u] = u;
        while let Some(x) = q.pop_front() {
            for &y in &self.adj[x] {
                if prev[y] == usize::MAX {
                    prev[y] = x;
                    q.push_back(y);
                }
            }
        }
        if prev[v] == usize::MAX {
            return None;
        }
        let mut p = vec![v];
        let mut x = v;
        while x != u {
            x = prev[x];
            p.push(x);
        }
        Some(p)
    }

    pub fn connected(&self, u: usize, v: usize) -> bool {
        self.path(u, v).is_some()
    }

    pub fn has_edge(&self, u: usize, v: usize) -> bool {
        self.adj[u].contains(&v)
    }

    pub fn link(&mut self, u: usize, v: usize) -> bool {
        if u == v || self.connected(u, v) {
            return false;
        }
        self.adj[u].push(v);
        self.adj[v].push(u);
        true
    }

    pub fn cut(&mut self, u: usize, v: usize) -> bool {
        if !self.has_edge(u, v) {
            return false;
        }
        self.adj[u].retain(|&x| x != v);
        self.adj[v].retain(|&x| x != u);
        true
    }

    pub fn component_size(&self, v: usize) -> usize {
        (0..self.adj.len())
            .filter(|&x| self.connected(v, x))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
    }

    #[test]
    fn small_path() {
        let mut t = LinkCut::new(&[1i64, 2, 3, 4, 5]);
        assert!(t.link(0, 1));
        assert!(t.link(1, 2));
        assert!(t.link(2, 3));
        assert!(!t.link(3, 0)); // 사이클이 생기므로 거부
        assert_eq!(t.path_sum(0, 3), Some(10));
        assert_eq!(t.path_sum(0, 4), None);
        assert!(t.cut(1, 2));
        assert!(!t.cut(1, 2));
        assert!(!t.cut(0, 2)); // 없는 간선
        assert!(!t.connected(0, 3));
        assert_eq!(t.path_sum(2, 3), Some(7));
        t.set(3, 100);
        assert_eq!(t.path_sum(2, 3), Some(103));
    }

    #[test]
    fn lca_on_star() {
        let mut t = LinkCut::new(&[0i64; 6]);
        // 0이 뿌리, 0-1, 0-2, 1-3, 1-4, 2-5
        for (a, b) in [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5)] {
            t.link(a, b);
        }
        assert_eq!(t.lca(0, 3, 4), Some(1));
        assert_eq!(t.lca(0, 3, 5), Some(0));
        assert_eq!(t.lca(1, 5, 2), Some(2));
        assert_eq!(t.lca(0, 4, 4), Some(4));
    }

    #[test]
    fn ett_basic() {
        let mut f = EulerTourForest::new(4);
        assert!(f.link(0, 1));
        assert!(f.link(2, 3));
        assert_eq!(f.component_size(0), 2);
        assert!(f.link(1, 2));
        assert_eq!(f.component_size(3), 4);
        assert!(f.cut(1, 2));
        assert!(!f.connected(0, 3));
        assert!(!f.cut(1, 2));
        assert_eq!(f.component_size(2), 2);
    }

    /// 무작위 link/cut/질의를 나이브 숲과 비교한다.
    #[test]
    fn random_against_naive() {
        for seed in 1..=20u64 {
            let mut rng = Rng(seed * 7919);
            let n = 2 + rng.below(30);
            let vals: Vec<i64> =
                (0..n).map(|_| rng.below(100) as i64).collect();
            let mut vals2 = vals.clone();
            let mut lct = LinkCut::new(&vals);
            let mut ett = EulerTourForest::new(n);
            let mut nv = NaiveForest::new(n);
            let mut edges: Vec<(usize, usize)> = Vec::new();
            for _ in 0..600 {
                let (u, v) = (rng.below(n), rng.below(n));
                match rng.below(5) {
                    0 | 1 => {
                        let ok = nv.link(u, v);
                        assert_eq!(lct.link(u, v), ok);
                        assert_eq!(ett.link(u, v), ok);
                        if ok {
                            edges.push((u, v));
                        }
                    }
                    2 if !edges.is_empty() => {
                        let i = rng.below(edges.len());
                        let (a, b) = edges.swap_remove(i);
                        let (a, b) =
                            if rng.below(2) == 0 { (a, b) } else { (b, a) };
                        assert!(nv.cut(a, b));
                        assert!(lct.cut(a, b));
                        assert!(ett.cut(a, b));
                    }
                    3 => {
                        let x = rng.below(100) as i64;
                        vals2[u] = x;
                        lct.set(u, x);
                    }
                    _ => {
                        let want = nv
                            .path(u, v)
                            .map(|p| p.iter().map(|&x| vals2[x]).sum());
                        assert_eq!(lct.path_sum(u, v), want);
                        assert_eq!(ett.connected(u, v), want.is_some());
                        assert_eq!(
                            ett.component_size(u),
                            nv.component_size(u)
                        );
                    }
                }
            }
        }
    }

    /// 긴 경로(최악의 모양)에서도 빠르게 끝나는지 확인한다.
    #[test]
    fn long_path_stress() {
        let n = 100_000;
        let mut t = LinkCut::new(&vec![1u64; n]);
        let mut f = EulerTourForest::new(n);
        for i in 1..n {
            assert!(t.link(i - 1, i));
            assert!(f.link(i - 1, i));
        }
        assert_eq!(t.path_sum(0, n - 1), Some(n as u64));
        assert_eq!(f.component_size(n / 2), n);
        assert!(t.cut(n / 2 - 1, n / 2));
        assert!(f.cut(n / 2 - 1, n / 2));
        assert_eq!(t.path_sum(n / 2, n - 1), Some((n / 2) as u64));
        assert_eq!(f.component_size(0), n / 2);
    }
}
