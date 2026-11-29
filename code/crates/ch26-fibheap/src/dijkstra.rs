//! 다익스트라 최단 경로를 세 가지 우선순위 큐로 구현해 비교한다.

use crate::fibonacci::{FibHeap, Handle};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// 인접 리스트 그래프. `adj[u]`는 (v, 가중치) 목록.
pub type Graph = Vec<Vec<(usize, u64)>>;

/// 연산 횟수 통계.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// 큐에 넣은 횟수.
    pub pushes: usize,
    /// 큐에서 꺼낸 횟수(낡은 항목 포함).
    pub pops: usize,
    /// 감소 키 횟수.
    pub decreases: usize,
}

/// 배열만 쓰는 O(V^2) 판. 조밀한 그래프에서는 이것이 가장 빠르다.
pub fn dijkstra_array(g: &Graph, s: usize) -> Vec<Option<u64>> {
    let n = g.len();
    let mut dist: Vec<Option<u64>> = vec![None; n];
    let mut done = vec![false; n];
    dist[s] = Some(0);
    for _ in 0..n {
        let u = (0..n)
            .filter(|&v| !done[v] && dist[v].is_some())
            .min_by_key(|&v| dist[v].unwrap());
        let Some(u) = u else { break };
        done[u] = true;
        let du = dist[u].unwrap();
        for &(v, w) in &g[u] {
            let nd = du + w;
            if dist[v].map_or(true, |d| nd < d) {
                dist[v] = Some(nd);
            }
        }
    }
    dist
}

/// 이진 힙 + 지연 삭제(lazy deletion). 감소 키 대신 새 항목을
/// 넣고, 꺼낼 때 낡은 항목을 버린다. O((V + E) log V).
pub fn dijkstra_binary(g: &Graph, s: usize) -> (Vec<Option<u64>>, Stats) {
    let n = g.len();
    let mut st = Stats::default();
    let mut dist: Vec<Option<u64>> = vec![None; n];
    let mut pq = BinaryHeap::new();
    dist[s] = Some(0);
    pq.push(Reverse((0u64, s)));
    st.pushes += 1;
    while let Some(Reverse((d, u))) = pq.pop() {
        st.pops += 1;
        if dist[u] != Some(d) {
            continue; // 낡은 항목
        }
        for &(v, w) in &g[u] {
            let nd = d + w;
            if dist[v].map_or(true, |x| nd < x) {
                dist[v] = Some(nd);
                pq.push(Reverse((nd, v)));
                st.pushes += 1;
            }
        }
    }
    (dist, st)
}

/// 피보나치 힙 + 감소 키. O(E + V log V) (상각).
pub fn dijkstra_fib(g: &Graph, s: usize) -> (Vec<Option<u64>>, Stats) {
    let n = g.len();
    let mut st = Stats::default();
    let mut dist: Vec<Option<u64>> = vec![None; n];
    let mut handle: Vec<Option<Handle>> = vec![None; n];
    let mut owner: Vec<usize> = Vec::new(); // 손잡이 -> 정점
    let mut pq = FibHeap::new();
    dist[s] = Some(0);
    handle[s] = Some(pq.push(0u64));
    owner.push(s);
    st.pushes += 1;
    while let Some((h, d)) = pq.pop() {
        st.pops += 1;
        let u = owner[h.index()];
        for &(v, w) in &g[u] {
            let nd = d + w;
            match (dist[v], handle[v]) {
                (None, _) => {
                    dist[v] = Some(nd);
                    let hv = pq.push(nd);
                    debug_assert_eq!(hv.index(), owner.len());
                    owner.push(v);
                    handle[v] = Some(hv);
                    st.pushes += 1;
                }
                (Some(old), Some(hv)) if nd < old => {
                    dist[v] = Some(nd);
                    // 이미 확정된 정점은 nd < old가 될 수 없다
                    // (가중치가 음이 아니므로).
                    pq.decrease_key(hv, nd).expect("살아 있는 정점");
                    st.decreases += 1;
                }
                _ => {}
            }
        }
    }
    (dist, st)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    fn random_graph(rng: &mut Rng, n: usize, m: usize) -> Graph {
        let mut g = vec![Vec::new(); n];
        for _ in 0..m {
            let u = (rng.next() as usize) % n;
            let v = (rng.next() as usize) % n;
            let w = rng.next() % 100;
            g[u].push((v, w));
        }
        g
    }

    #[test]
    fn three_versions_agree() {
        let mut rng = Rng(2026);
        for t in 0..60 {
            let n = 1 + t * 5;
            let m = n * (1 + t % 7);
            let g = random_graph(&mut rng, n, m);
            let a = dijkstra_array(&g, 0);
            let (b, _) = dijkstra_binary(&g, 0);
            let (c, _) = dijkstra_fib(&g, 0);
            assert_eq!(a, b);
            assert_eq!(a, c);
        }
    }

    #[test]
    fn fib_never_pops_more_than_v() {
        let mut rng = Rng(5);
        let g = random_graph(&mut rng, 2000, 20_000);
        let (_, sb) = dijkstra_binary(&g, 0);
        let (_, sf) = dijkstra_fib(&g, 0);
        assert!(sf.pops <= g.len());
        assert_eq!(sf.pushes, sf.pops);
        assert_eq!(sb.pushes, sb.pops);
        assert!(sb.pops > sf.pops);
    }
}
