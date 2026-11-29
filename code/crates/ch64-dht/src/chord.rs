//! 코드(Chord) 링의 핑거 테이블과 O(log n) 홉 탐색을 한 프로세스
//! 안에서 흉내 낸다. 식별자 공간은 2^M.

/// 식별자 비트 수.
pub const M: u32 = 32;

fn space() -> u64 {
    1u64 << M
}

/// x 가 열린-닫힌 구간 (a, b] 에 있는가(링을 감싸는 경우 포함).
pub fn in_half_open(x: u64, a: u64, b: u64) -> bool {
    if a < b {
        a < x && x <= b
    } else {
        // 감싸는 구간. a == b 면 링 전체.
        x > a || x <= b
    }
}

/// 열린 구간 (a, b).
fn in_open(x: u64, a: u64, b: u64) -> bool {
    if a < b {
        a < x && x < b
    } else {
        x > a || x < b
    }
}

/// 한 노드의 상태: 자기 id, 후임자, 핑거 테이블.
#[derive(Clone, Debug)]
pub struct Node {
    pub id: u64,
    /// finger[i] = successor(id + 2^i), i = 0..M
    pub finger: Vec<u64>,
}

/// 안정화가 끝난(모든 핑거가 정확한) 코드 링.
#[derive(Clone, Debug)]
pub struct ChordRing {
    ids: Vec<u64>, // 정렬된 노드 id
    nodes: Vec<Node>,
}

impl ChordRing {
    /// 노드 id 들로 링을 만들고 핑거를 채운다. O(n M log n).
    pub fn new(mut ids: Vec<u64>) -> Self {
        ids.iter_mut().for_each(|x| *x %= space());
        ids.sort_unstable();
        ids.dedup();
        assert!(!ids.is_empty());
        let mut ring = ChordRing {
            ids,
            nodes: Vec::new(),
        };
        let nodes = ring
            .ids
            .iter()
            .map(|&id| Node {
                id,
                finger: (0..M)
                    .map(|i| ring.true_successor((id + (1 << i)) % space()))
                    .collect(),
            })
            .collect();
        ring.nodes = nodes;
        ring
    }

    /// 정답: k 이상인 첫 노드(감싸기). O(log n).
    pub fn true_successor(&self, k: u64) -> u64 {
        let i = self.ids.partition_point(|&x| x < k);
        self.ids[if i == self.ids.len() { 0 } else { i }]
    }

    fn node(&self, id: u64) -> &Node {
        let i = self.ids.binary_search(&id).expect("존재하는 노드");
        &self.nodes[i]
    }

    /// 노드 `from` 에서 키 `k` 를 찾는다. (주인, 홉 수) 반환.
    /// 핑거 덕분에 홉 수는 높은 확률로 O(log n).
    pub fn lookup(&self, from: u64, k: u64) -> (u64, usize) {
        let k = k % space();
        let mut cur = self.node(from);
        let mut hops = 0;
        loop {
            let succ = cur.finger[0];
            if cur.id == succ || in_half_open(k, cur.id, succ) {
                return (succ, hops);
            }
            // closest_preceding_finger: 위에서부터 (cur, k) 안의 핑거
            let next = cur
                .finger
                .iter()
                .rev()
                .copied()
                .find(|&f| in_open(f, cur.id, k))
                .unwrap_or(succ);
            cur = self.node(next);
            hops += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::mix64;

    #[test]
    fn single_node_owns_all() {
        let r = ChordRing::new(vec![42]);
        assert_eq!(r.lookup(42, 7), (42, 0));
        assert_eq!(r.lookup(42, 42), (42, 0));
    }

    #[test]
    fn lookup_is_correct_and_logarithmic() {
        let ids: Vec<u64> = (0..1024).map(mix64).collect();
        let r = ChordRing::new(ids);
        let mut max_hops = 0;
        let mut total = 0;
        for q in 0..5_000u64 {
            let from = r.ids[(mix64(q) % r.ids.len() as u64) as usize];
            let k = mix64(q + 1_000_000) % space();
            let (owner, hops) = r.lookup(from, k);
            assert_eq!(owner, r.true_successor(k));
            max_hops = max_hops.max(hops);
            total += hops;
        }
        let avg = total as f64 / 5_000.0;
        // 이론 평균 ≈ (1/2) log2 n = 5
        assert!(avg < 7.0, "{avg}");
        assert!(max_hops <= 20, "{max_hops}");
    }

    #[test]
    fn interval_wraps() {
        assert!(in_half_open(1, 10, 3));
        assert!(in_half_open(3, 10, 3));
        assert!(!in_half_open(10, 10, 3));
        assert!(in_half_open(5, 5, 5));
    }
}
