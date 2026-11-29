//! 세 가지 고전 표현: 인접 행렬(비트 압축), 인접 리스트, 간선 리스트.

use crate::Graph;

/// 비트로 압축한 인접 행렬. 행 하나가 `ceil(n / 64)`개 단어다.
/// 메모리 n^2 / 8 바이트, `has_edge`는 O(1), 이웃 나열은 O(n / 64 + 차수).
pub struct AdjMatrix {
    n: usize,
    words: usize,
    bits: Vec<u64>,
}

impl AdjMatrix {
    pub fn new(n: usize) -> Self {
        let words = n.div_ceil(64);
        Self {
            n,
            words,
            bits: vec![0; n * words],
        }
    }

    pub fn from_edges(n: usize, edges: &[(usize, usize)]) -> Self {
        let mut g = Self::new(n);
        for &(u, v) in edges {
            g.add_edge(u, v);
        }
        g
    }

    /// 간선 `u → v`를 넣는다. O(1).
    pub fn add_edge(&mut self, u: usize, v: usize) {
        self.bits[u * self.words + v / 64] |= 1 << (v % 64);
    }

    /// 간선을 지운다. O(1). 리스트 표현이라면 O(차수)다.
    pub fn remove_edge(&mut self, u: usize, v: usize) {
        self.bits[u * self.words + v / 64] &= !(1 << (v % 64));
    }

    /// 행렬이 쓰는 바이트 수.
    pub fn bytes(&self) -> usize {
        self.bits.len() * 8
    }
}

impl Graph for AdjMatrix {
    fn vertex_count(&self) -> usize {
        self.n
    }

    fn neighbors(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        let row = &self.bits[u * self.words..(u + 1) * self.words];
        row.iter().enumerate().flat_map(|(w, &word)| {
            // 켜진 비트를 가장 낮은 것부터 하나씩 떼어 낸다.
            let mut x = word;
            std::iter::from_fn(move || {
                if x == 0 {
                    return None;
                }
                let b = x.trailing_zeros() as usize;
                x &= x - 1;
                Some(w * 64 + b)
            })
        })
    }

    fn has_edge(&self, u: usize, v: usize) -> bool {
        self.bits[u * self.words + v / 64] >> (v % 64) & 1 == 1
    }
}

/// 정점마다 이웃 `Vec`을 갖는 인접 리스트.
/// 메모리 O(n + m), 간선 추가 분할 상환 O(1).
#[derive(Clone, Default)]
pub struct AdjList {
    adj: Vec<Vec<usize>>,
}

impl AdjList {
    pub fn new(n: usize) -> Self {
        Self {
            adj: vec![Vec::new(); n],
        }
    }

    pub fn from_edges(n: usize, edges: &[(usize, usize)]) -> Self {
        let mut g = Self::new(n);
        for &(u, v) in edges {
            g.add_edge(u, v);
        }
        g
    }

    pub fn add_edge(&mut self, u: usize, v: usize) {
        self.adj[u].push(v);
    }

    /// 새 정점을 추가하고 번호를 돌려준다.
    pub fn add_vertex(&mut self) -> usize {
        self.adj.push(Vec::new());
        self.adj.len() - 1
    }
}

impl Graph for AdjList {
    fn vertex_count(&self) -> usize {
        self.adj.len()
    }
    fn neighbors(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        self.adj[u].iter().copied()
    }
    fn out_degree(&self, u: usize) -> usize {
        self.adj[u].len()
    }
}

/// 간선 `(u, v)` 쌍의 목록. 크루스칼·벨만–포드처럼 간선을 통째로
/// 훑는 알고리즘과 파일 교환 형식에 맞다. 이웃 질의는 O(m)이다.
pub struct EdgeList {
    n: usize,
    pub edges: Vec<(usize, usize)>,
}

impl EdgeList {
    pub fn new(n: usize, edges: Vec<(usize, usize)>) -> Self {
        Self { n, edges }
    }
}

impl Graph for EdgeList {
    fn vertex_count(&self) -> usize {
        self.n
    }
    fn neighbors(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        self.edges.iter().filter(move |e| e.0 == u).map(|e| e.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_bits_cross_word_boundary() {
        let mut g = AdjMatrix::new(130);
        for v in [0, 63, 64, 127, 128, 129] {
            g.add_edge(5, v);
        }
        let got: Vec<usize> = g.neighbors(5).collect();
        assert_eq!(got, vec![0, 63, 64, 127, 128, 129]);
        g.remove_edge(5, 64);
        assert!(!g.has_edge(5, 64));
        assert_eq!(g.out_degree(5), 5);
        assert_eq!(g.bytes(), 130 * 3 * 8);
    }

    #[test]
    fn list_grows() {
        let mut g = AdjList::new(1);
        let v = g.add_vertex();
        g.add_edge(0, v);
        assert!(g.has_edge(0, 1));
        assert!(!g.has_edge(1, 0));
    }
}
