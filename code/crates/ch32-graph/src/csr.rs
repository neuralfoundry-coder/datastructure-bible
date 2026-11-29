//! CSR(compressed sparse row): 오프셋 배열과 이웃 배열 두 개로
//! 그래프 전체를 연속 메모리에 담는다.

use crate::Graph;

/// 정적 그래프의 CSR 표현.
///
/// - `offsets[u]..offsets[u + 1]`이 `u`의 이웃 구간이다.
/// - 각 구간은 정렬되어 있어 `has_edge`가 O(log 차수)다.
/// - 메모리: 8(n + 1) + 4m 바이트. 포인터가 없다.
#[derive(Clone, Debug)]
pub struct Csr {
    offsets: Vec<usize>,
    targets: Vec<u32>,
}

impl Csr {
    /// 간선 목록에서 계수 정렬 두 번으로 만든다. O(n + m).
    /// 같은 간선이 여러 번 있으면 하나만 남긴다.
    pub fn from_edges(n: usize, edges: &[(usize, usize)]) -> Self {
        // 1단계: 차수를 세어 누적 합으로 오프셋을 만든다.
        let mut offsets = vec![0usize; n + 1];
        for &(u, _) in edges {
            offsets[u + 1] += 1;
        }
        for i in 0..n {
            offsets[i + 1] += offsets[i];
        }
        // 2단계: 각 간선을 자기 구간의 다음 빈칸에 놓는다.
        let mut next = offsets.clone();
        let mut targets = vec![0u32; edges.len()];
        for &(u, v) in edges {
            targets[next[u]] = u32::try_from(v).expect("vertex id");
            next[u] += 1;
        }
        let mut g = Self { offsets, targets };
        g.sort_and_dedup();
        g
    }

    /// 각 이웃 구간을 정렬하고 중복을 없앤 뒤 배열을 다시 채운다.
    fn sort_and_dedup(&mut self) {
        let n = self.offsets.len() - 1;
        let mut write = 0;
        let mut start = 0;
        for u in 0..n {
            let end = self.offsets[u + 1];
            self.targets[start..end].sort_unstable();
            let row_begin = write;
            for i in start..end {
                let x = self.targets[i];
                if write == row_begin || self.targets[write - 1] != x {
                    self.targets[write] = x;
                    write += 1;
                }
            }
            start = end;
            self.offsets[u + 1] = write;
        }
        self.targets.truncate(write);
    }

    /// 간선 수 m.
    pub fn edge_count(&self) -> usize {
        self.targets.len()
    }

    /// `u`의 이웃 슬라이스. 복사 없이 연속 메모리를 그대로 준다.
    pub fn row(&self, u: usize) -> &[u32] {
        &self.targets[self.offsets[u]..self.offsets[u + 1]]
    }

    /// 모든 간선을 뒤집은 그래프(들어오는 간선 목록). O(n + m).
    pub fn transpose(&self) -> Self {
        let n = self.vertex_count();
        let mut rev = Vec::with_capacity(self.edge_count());
        for u in 0..n {
            for &v in self.row(u) {
                rev.push((v as usize, u));
            }
        }
        Self::from_edges(n, &rev)
    }

    /// CSR이 쓰는 바이트 수.
    pub fn bytes(&self) -> usize {
        self.offsets.len() * 8 + self.targets.len() * 4
    }
}

impl Graph for Csr {
    fn vertex_count(&self) -> usize {
        self.offsets.len() - 1
    }
    fn neighbors(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        self.row(u).iter().map(|&v| v as usize)
    }
    fn has_edge(&self, u: usize, v: usize) -> bool {
        u32::try_from(v)
            .is_ok_and(|v| self.row(u).binary_search(&v).is_ok())
    }
    fn out_degree(&self, u: usize) -> usize {
        self.offsets[u + 1] - self.offsets[u]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_of_small_graph() {
        let e = [(0, 1), (0, 2), (2, 0), (2, 3), (3, 3), (0, 1)];
        let g = Csr::from_edges(4, &e);
        assert_eq!(g.offsets, vec![0, 2, 2, 4, 5]);
        assert_eq!(g.targets, vec![1, 2, 0, 3, 3]);
        assert_eq!(g.out_degree(1), 0);
        let t = g.transpose();
        assert_eq!(t.row(0), &[2]);
        assert_eq!(t.row(3), &[2, 3]);
    }

    #[test]
    fn transpose_twice_is_identity() {
        let e: Vec<(usize, usize)> =
            (0..500).map(|i| (i * 7 % 61, i * 13 % 61)).collect();
        let g = Csr::from_edges(61, &e);
        let tt = g.transpose().transpose();
        assert_eq!(g.offsets, tt.offsets);
        assert_eq!(g.targets, tt.targets);
    }
}
