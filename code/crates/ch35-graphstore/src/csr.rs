//! 압축 희소 행(CSR, compressed sparse row) 그래프.
//! 정점 n, 간선 m일 때 메모리는 (n + 1) + m 개의 정수다.

/// 읽기 전용 정적 그래프. 이웃 순회는 O(deg), 간선 존재 질의는
/// 이웃이 정렬돼 있으므로 O(log deg)다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Csr {
    offsets: Vec<usize>,
    targets: Vec<u32>,
}

impl Csr {
    /// 간선 목록에서 계수 정렬 두 번으로 만든다. O(n + m).
    pub fn from_edges(n: usize, edges: &[(u32, u32)]) -> Self {
        let mut offsets = vec![0usize; n + 1];
        for &(u, _) in edges {
            offsets[u as usize + 1] += 1;
        }
        for i in 0..n {
            offsets[i + 1] += offsets[i];
        }
        let mut pos = offsets.clone();
        let mut targets = vec![0u32; edges.len()];
        for &(u, v) in edges {
            targets[pos[u as usize]] = v;
            pos[u as usize] += 1;
        }
        for i in 0..n {
            targets[offsets[i]..offsets[i + 1]].sort_unstable();
        }
        Csr { offsets, targets }
    }

    pub fn num_nodes(&self) -> usize {
        self.offsets.len() - 1
    }

    pub fn num_edges(&self) -> usize {
        self.targets.len()
    }

    /// 정점 `u`의 나가는 이웃(정렬됨). O(1)에 슬라이스를 준다.
    pub fn neighbors(&self, u: u32) -> &[u32] {
        let u = u as usize;
        &self.targets[self.offsets[u]..self.offsets[u + 1]]
    }

    pub fn has_edge(&self, u: u32, v: u32) -> bool {
        self.neighbors(u).binary_search(&v).is_ok()
    }

    /// 모든 간선을 뒤집은 그래프(CSC). O(n + m).
    pub fn transpose(&self) -> Csr {
        let mut e = Vec::with_capacity(self.num_edges());
        for u in 0..self.num_nodes() as u32 {
            for &v in self.neighbors(u) {
                e.push((v, u));
            }
        }
        Csr::from_edges(self.num_nodes(), &e)
    }

    /// 이웃 목록을 차분 + 가변 길이 정수(varint)로 압축한 바이트 수.
    /// 웹 그래프 압축(WebGraph)의 가장 단순한 형태다.
    pub fn compressed_bytes(&self) -> usize {
        let mut bytes = 0;
        for u in 0..self.num_nodes() as u32 {
            let mut prev = 0u32;
            for &v in self.neighbors(u) {
                let mut d = v - prev;
                prev = v;
                loop {
                    bytes += 1;
                    d >>= 7;
                    if d == 0 {
                        break;
                    }
                }
            }
        }
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_and_isolated() {
        let g = Csr::from_edges(3, &[]);
        assert_eq!(g.num_edges(), 0);
        assert!(g.neighbors(2).is_empty());
    }

    #[test]
    fn random_against_adjacency_list() {
        let mut r = Rng(42);
        for _ in 0..50 {
            let n = 1 + r.below(40);
            let m = r.below(200);
            let e: Vec<(u32, u32)> = (0..m)
                .map(|_| (r.below(n) as u32, r.below(n) as u32))
                .collect();
            let mut adj = vec![Vec::new(); n];
            for &(u, v) in &e {
                adj[u as usize].push(v);
            }
            let g = Csr::from_edges(n, &e);
            let t = g.transpose();
            for u in 0..n {
                adj[u].sort_unstable();
                assert_eq!(g.neighbors(u as u32), &adj[u][..]);
                for v in 0..n as u32 {
                    let want = adj[u].contains(&v);
                    assert_eq!(g.has_edge(u as u32, v), want);
                    assert_eq!(t.has_edge(v, u as u32), want);
                }
            }
            assert_eq!(t.transpose(), g);
        }
    }
}
