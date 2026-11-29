//! 32장 그래프 표현: 인접 행렬, 인접 리스트, 간선 리스트, CSR,
//! 압축 CSR. 모든 표현이 같은 `Graph` 트레이트를 구현하므로
//! 탐색 알고리즘은 표현과 무관하게 한 번만 쓴다.

pub mod compress;
pub mod csr;
pub mod simple;

use std::collections::VecDeque;

/// 정점이 `0..n`인 방향 그래프의 읽기 인터페이스.
/// 무방향 그래프는 간선을 양방향으로 넣어 표현한다.
pub trait Graph {
    /// 정점 수 n.
    fn vertex_count(&self) -> usize;
    /// `u`의 나가는 이웃을 차례로 돌려준다.
    fn neighbors(&self, u: usize) -> impl Iterator<Item = usize> + '_;
    /// 간선 `u → v`가 있는가. 기본 구현은 이웃을 훑는다.
    fn has_edge(&self, u: usize, v: usize) -> bool {
        self.neighbors(u).any(|w| w == v)
    }
    /// `u`의 나가는 차수.
    fn out_degree(&self, u: usize) -> usize {
        self.neighbors(u).count()
    }
}

/// 너비 우선 탐색으로 `s`에서 각 정점까지의 간선 수를 구한다.
/// 시간은 "모든 정점의 이웃을 한 번씩 훑는 비용"과 같다:
/// 인접 리스트·CSR은 O(n + m), 인접 행렬은 O(n^2 / 64).
pub fn bfs<G: Graph>(g: &G, s: usize) -> Vec<Option<u32>> {
    let mut dist = vec![None; g.vertex_count()];
    let mut q = VecDeque::new();
    dist[s] = Some(0);
    q.push_back(s);
    while let Some(u) = q.pop_front() {
        let d = dist[u].unwrap();
        for v in g.neighbors(u) {
            if dist[v].is_none() {
                dist[v] = Some(d + 1);
                q.push_back(v);
            }
        }
    }
    dist
}

/// 테스트용 xorshift 난수.
#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub(crate) fn below(&mut self, n: usize) -> usize {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x % n as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use compress::CompressedCsr;
    use csr::Csr;
    use simple::{AdjList, AdjMatrix, EdgeList};
    use std::collections::BTreeSet;

    fn random_edges(
        r: &mut Rng,
        n: usize,
        m: usize,
    ) -> Vec<(usize, usize)> {
        (0..m).map(|_| (r.below(n), r.below(n))).collect()
    }

    fn sorted<G: Graph>(g: &G, u: usize) -> Vec<usize> {
        let mut v: Vec<usize> = g.neighbors(u).collect();
        v.sort();
        v.dedup();
        v
    }

    #[test]
    fn all_representations_agree() {
        let mut r = Rng(0x9e37_79b9);
        for (n, m) in [(1, 0), (5, 3), (40, 200), (130, 900), (300, 50)] {
            let mut edges = random_edges(&mut r, n, m);
            // 기준: 정렬된 집합의 배열(중복 간선 제거)
            let mut set = vec![BTreeSet::new(); n];
            for &(u, v) in &edges {
                set[u].insert(v);
            }
            edges.sort();
            edges.dedup();
            let am = AdjMatrix::from_edges(n, &edges);
            let al = AdjList::from_edges(n, &edges);
            let el = EdgeList::new(n, edges.clone());
            let cs = Csr::from_edges(n, &edges);
            let cc = CompressedCsr::from_csr(&cs);
            for u in 0..n {
                let want: Vec<usize> = set[u].iter().copied().collect();
                assert_eq!(sorted(&am, u), want);
                assert_eq!(sorted(&al, u), want);
                assert_eq!(sorted(&el, u), want);
                assert_eq!(cs.neighbors(u).collect::<Vec<_>>(), want);
                assert_eq!(cc.neighbors(u).collect::<Vec<_>>(), want);
                let v = r.below(n);
                let has = set[u].contains(&v);
                assert_eq!(am.has_edge(u, v), has);
                assert_eq!(cs.has_edge(u, v), has);
                assert_eq!(cc.has_edge(u, v), has);
            }
            let s = r.below(n);
            let d = bfs(&al, s);
            assert_eq!(bfs(&am, s), d);
            assert_eq!(bfs(&el, s), d);
            assert_eq!(bfs(&cs, s), d);
            assert_eq!(bfs(&cc, s), d);
        }
    }
}
