//! 랑데부 해싱(HRW, highest random weight). 테이블 없이
//! 노드 목록만으로 키의 주인을 정한다.

use crate::hash::{hash64, mix64};

/// 가중치를 지원하는 랑데부 해셔.
#[derive(Clone, Debug, Default)]
pub struct Rendezvous {
    nodes: Vec<(String, f64)>,
}

impl Rendezvous {
    /// 빈 해셔.
    pub fn new() -> Self {
        Self::default()
    }

    /// 가중치 `w`(>0)인 노드를 추가한다. O(1).
    pub fn add(&mut self, name: &str, w: f64) {
        assert!(w > 0.0);
        self.nodes.retain(|(n, _)| n != name);
        self.nodes.push((name.to_string(), w));
    }

    /// 노드를 지운다. O(n).
    pub fn remove(&mut self, name: &str) {
        self.nodes.retain(|(n, _)| n != name);
    }

    /// (키, 노드) 점수. 가중치 w 일 때 -w / ln(u) 를 쓰면
    /// 노드가 이길 확률이 w 에 비례한다(Schindelhauer 2005).
    fn score(key: &[u8], node: &str, w: f64) -> f64 {
        let h = mix64(hash64(key) ^ hash64(node.as_bytes()));
        // (0,1) 구간의 균등 난수. 0 과 1 을 피한다.
        let u = ((h >> 11) as f64 + 0.5) / (1u64 << 53) as f64;
        -w / u.ln()
    }

    /// 점수가 가장 높은 노드. O(n).
    pub fn lookup(&self, key: &[u8]) -> Option<&str> {
        self.top_k(key, 1).into_iter().next()
    }

    /// 점수 상위 k 개(복제본 배치). O(n log n).
    pub fn top_k(&self, key: &[u8], k: usize) -> Vec<&str> {
        let mut v: Vec<(f64, &str)> = self
            .nodes
            .iter()
            .map(|(n, w)| (Self::score(key, n, *w), n.as_str()))
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
        v.into_iter().take(k).map(|(_, n)| n).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        assert!(Rendezvous::new().lookup(b"k").is_none());
    }

    #[test]
    fn removal_moves_only_owned_keys() {
        let mut r = Rendezvous::new();
        for i in 0..8 {
            r.add(&format!("n{i}"), 1.0);
        }
        let keys: Vec<String> =
            (0..5_000).map(|i| format!("k{i}")).collect();
        let before: Vec<String> = keys
            .iter()
            .map(|k| r.lookup(k.as_bytes()).unwrap().to_string())
            .collect();
        r.remove("n3");
        for (k, b) in keys.iter().zip(&before) {
            let now = r.lookup(k.as_bytes()).unwrap();
            if b != "n3" {
                assert_eq!(now, b, "n3 의 키만 움직여야 한다");
            }
        }
    }

    #[test]
    fn weights_are_proportional() {
        let mut r = Rendezvous::new();
        r.add("big", 3.0);
        r.add("small", 1.0);
        let mut big = 0;
        for i in 0..40_000 {
            if r.lookup(format!("k{i}").as_bytes()) == Some("big") {
                big += 1;
            }
        }
        let f = big as f64 / 40_000.0;
        assert!((0.72..0.78).contains(&f), "{f}");
    }

    #[test]
    fn top_k_head_is_lookup() {
        let mut r = Rendezvous::new();
        for i in 0..6 {
            r.add(&format!("n{i}"), 1.0);
        }
        let t = r.top_k(b"abc", 3);
        assert_eq!(t.len(), 3);
        assert_eq!(Some(t[0]), r.lookup(b"abc"));
    }
}
