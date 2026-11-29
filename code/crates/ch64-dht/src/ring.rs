//! 가상 노드를 둔 일관 해시 링. 정렬된 Vec 와 이진 탐색으로
//! 구현한다.

use crate::hash::{hash64, mix64};

/// 링 위의 한 점(토큰)과 그 점을 소유한 물리 노드.
#[derive(Clone, Debug)]
struct Token<N> {
    pos: u64,
    node: N,
}

/// 일관 해시 링. 노드마다 `vnodes`개의 토큰을 링에 뿌린다.
///
/// - `lookup`: O(log T) (T = 전체 토큰 수)
/// - `add`/`remove`: O(T) (정렬 Vec 의 삽입·삭제)
#[derive(Clone, Debug)]
pub struct HashRing<N> {
    tokens: Vec<Token<N>>,
    vnodes: usize,
}

impl<N: Clone + Eq + AsRef<[u8]>> HashRing<N> {
    /// 노드마다 가상 노드 `vnodes`개를 쓰는 빈 링.
    pub fn new(vnodes: usize) -> Self {
        assert!(vnodes > 0);
        HashRing {
            tokens: Vec::new(),
            vnodes,
        }
    }

    fn token_pos(node: &N, i: usize) -> u64 {
        mix64(hash64(node.as_ref()) ^ mix64(i as u64))
    }

    /// 노드를 추가한다. 이미 있으면 아무것도 하지 않는다.
    pub fn add(&mut self, node: N) {
        if self.tokens.iter().any(|t| t.node == node) {
            return;
        }
        for i in 0..self.vnodes {
            let pos = Self::token_pos(&node, i);
            let at = self.tokens.partition_point(|t| t.pos < pos);
            let tok = Token {
                pos,
                node: node.clone(),
            };
            self.tokens.insert(at, tok);
        }
    }

    /// 노드의 모든 토큰을 지운다. O(T).
    pub fn remove(&mut self, node: &N) {
        self.tokens.retain(|t| &t.node != node);
    }

    /// 물리 노드 수.
    pub fn len(&self) -> usize {
        self.tokens.len() / self.vnodes
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// 해시값 `h` 이상인 첫 토큰의 위치(없으면 0으로 감싼다).
    fn successor(&self, h: u64) -> usize {
        let i = self.tokens.partition_point(|t| t.pos < h);
        if i == self.tokens.len() {
            0
        } else {
            i
        }
    }

    /// 키를 맡을 노드. 시계 방향 첫 토큰의 주인. O(log T).
    pub fn lookup(&self, key: &[u8]) -> Option<&N> {
        if self.tokens.is_empty() {
            return None;
        }
        Some(&self.tokens[self.successor(hash64(key))].node)
    }

    /// 다이나모식 선호 목록: 시계 방향으로 걸으며 서로 다른
    /// 물리 노드 `n`개를 모은다. O(log T + T) 최악.
    pub fn preference_list(&self, key: &[u8], n: usize) -> Vec<N> {
        let mut out: Vec<N> = Vec::new();
        if self.tokens.is_empty() {
            return out;
        }
        let start = self.successor(hash64(key));
        for k in 0..self.tokens.len() {
            let t = &self.tokens[(start + k) % self.tokens.len()];
            if !out.contains(&t.node) {
                out.push(t.node.clone());
                if out.len() == n {
                    break;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, HashMap};

    fn naive(ring: &BTreeMap<u64, String>, key: &[u8]) -> String {
        let h = hash64(key);
        match ring.range(h..).next() {
            Some((_, n)) => n.clone(),
            None => ring.values().next().unwrap().clone(),
        }
    }

    #[test]
    fn empty_ring() {
        let r: HashRing<String> = HashRing::new(4);
        assert!(r.lookup(b"a").is_none());
        assert!(r.preference_list(b"a", 3).is_empty());
    }

    #[test]
    fn matches_btreemap_under_random_ops() {
        let mut ring = HashRing::new(8);
        let mut model: BTreeMap<u64, String> = BTreeMap::new();
        let mut live: Vec<String> = Vec::new();
        let mut s = 7u64;
        for step in 0..3_000u64 {
            s = mix64(s);
            let name = format!("n{}", s % 30);
            if s % 3 == 0 && !live.is_empty() {
                let v = live.remove((s as usize / 3) % live.len());
                ring.remove(&v);
                model.retain(|_, n| *n != v);
            } else if !live.contains(&name) {
                for i in 0..8 {
                    let p = HashRing::<String>::token_pos(&name, i);
                    model.insert(p, name.clone());
                }
                ring.add(name.clone());
                live.push(name);
            }
            if !live.is_empty() {
                let key = format!("k{step}");
                let got = ring.lookup(key.as_bytes()).unwrap();
                assert_eq!(*got, naive(&model, key.as_bytes()));
            }
        }
    }

    #[test]
    fn adding_node_moves_about_one_over_n() {
        let mut ring = HashRing::new(200);
        for i in 0..10 {
            ring.add(format!("node{i}"));
        }
        let keys: Vec<String> =
            (0..20_000).map(|i| format!("key{i}")).collect();
        let before: HashMap<&String, String> = keys
            .iter()
            .map(|k| (k, ring.lookup(k.as_bytes()).unwrap().clone()))
            .collect();
        ring.add("node10".to_string());
        let mut moved = 0;
        for k in &keys {
            let now = ring.lookup(k.as_bytes()).unwrap();
            if *now != before[k] {
                assert_eq!(now, "node10", "새 노드로만 옮겨야 한다");
                moved += 1;
            }
        }
        let frac = moved as f64 / keys.len() as f64;
        assert!((0.05..0.14).contains(&frac), "{frac}");
    }

    #[test]
    fn preference_list_distinct() {
        let mut ring = HashRing::new(16);
        for i in 0..5 {
            ring.add(format!("n{i}"));
        }
        let p = ring.preference_list(b"x", 3);
        assert_eq!(p.len(), 3);
        assert!(p[0] != p[1] && p[1] != p[2] && p[0] != p[2]);
        assert_eq!(p[0], *ring.lookup(b"x").unwrap());
        assert_eq!(ring.preference_list(b"x", 9).len(), 5);
    }
}
