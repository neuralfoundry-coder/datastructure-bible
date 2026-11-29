//! 33장 유니온–파인드(서로소 집합).
//!
//! - `dsu`: 경로 압축 + 크기 합치기. 연산당 O(α(n)) 분할 상환.
//! - `rollback`: 경로 압축 없이 크기 합치기만 쓰고 되돌리기를 지원.
//! - `weighted`: 원소 사이의 "차이"를 함께 관리하는 가중치 DSU.

pub mod dsu;
pub mod rollback;
pub mod weighted;

#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.0 >> 33) % n as u64) as usize
    }
}

/// 테스트용 나이브 연결 요소: 간선을 모두 보관하고 매번 BFS로
/// 라벨을 다시 매긴다. O(n + m) per query.
#[cfg(test)]
pub(crate) fn naive_labels(
    n: usize,
    edges: &[(usize, usize)],
) -> Vec<usize> {
    let mut adj = vec![Vec::new(); n];
    for &(a, b) in edges {
        adj[a].push(b);
        adj[b].push(a);
    }
    let mut label = vec![usize::MAX; n];
    for s in 0..n {
        if label[s] != usize::MAX {
            continue;
        }
        label[s] = s;
        let mut stack = vec![s];
        while let Some(u) = stack.pop() {
            for &v in &adj[u] {
                if label[v] == usize::MAX {
                    label[v] = s;
                    stack.push(v);
                }
            }
        }
    }
    label
}
