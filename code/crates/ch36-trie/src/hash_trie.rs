//! 해시 트라이 + 가중치 자동 완성. 자식을 해시 맵에 담아 알파벳이
//! 커도(바이트 256종, 유니코드) 노드가 작다. 노드마다 부분 트리
//! 최대 가중치 `best`를 두어 상위 k개를 최선 우선으로 찾는다.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

#[derive(Default, Clone)]
struct Node {
    children: HashMap<u8, usize>,
    weight: Option<u64>,
    /// 이 노드 아래 모든 단어의 최대 가중치(없으면 0).
    best: u64,
}

#[derive(Default)]
pub struct HashTrie {
    nodes: Vec<Node>,
    len: usize,
}

impl HashTrie {
    pub fn new() -> Self {
        HashTrie {
            nodes: vec![Node::default()],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn path(&self, key: &[u8]) -> Option<Vec<usize>> {
        let mut p = vec![0];
        for c in key {
            let x = *p.last().unwrap();
            p.push(*self.nodes[x].children.get(c)?);
        }
        Some(p)
    }

    fn fix_best(&mut self, path: &[usize]) {
        for &x in path.iter().rev() {
            let mut b = self.nodes[x].weight.unwrap_or(0);
            for &c in self.nodes[x].children.values() {
                b = b.max(self.nodes[c].best);
            }
            self.nodes[x].best = b;
        }
    }

    /// 단어와 가중치(검색 빈도 등)를 넣는다. 기대 O(L · 자식 수).
    pub fn insert(&mut self, key: &str, w: u64) {
        let mut path = vec![0usize];
        for &c in key.as_bytes() {
            let x = *path.last().unwrap();
            let n = match self.nodes[x].children.get(&c) {
                Some(&n) => n,
                None => {
                    self.nodes.push(Node::default());
                    let n = self.nodes.len() - 1;
                    self.nodes[x].children.insert(c, n);
                    n
                }
            };
            path.push(n);
        }
        let x = *path.last().unwrap();
        if self.nodes[x].weight.replace(w).is_none() {
            self.len += 1;
        }
        self.fix_best(&path);
    }

    pub fn get(&self, key: &str) -> Option<u64> {
        let p = self.path(key.as_bytes())?;
        self.nodes[*p.last().unwrap()].weight
    }

    /// 단어 삭제. 비게 된 노드는 부모에서 떼어 낸다.
    pub fn remove(&mut self, key: &str) -> Option<u64> {
        let kb = key.as_bytes();
        let p = self.path(kb)?;
        let x = *p.last().unwrap();
        let w = self.nodes[x].weight.take()?;
        self.len -= 1;
        for i in (1..p.len()).rev() {
            let n = p[i];
            let empty = self.nodes[n].weight.is_none()
                && self.nodes[n].children.is_empty();
            if !empty {
                break;
            }
            self.nodes[p[i - 1]].children.remove(&kb[i - 1]);
        }
        self.fix_best(&p);
        Some(w)
    }

    /// 접두사 `prefix`로 시작하는 단어 중 가중치 상위 `k`개.
    /// 같은 가중치는 사전순. 최선 우선 탐색이라 대략
    /// O(L + k · d · log(k · d)) (d = 거쳐 가는 깊이·분기)이다.
    pub fn top_k(&self, prefix: &str, k: usize) -> Vec<(String, u64)> {
        let mut out = Vec::new();
        let Some(p) = self.path(prefix.as_bytes()) else {
            return out;
        };
        let start = *p.last().unwrap();
        // (우선순위, 사전순 역, 단어인가, 노드)
        let mut h: BinaryHeap<(u64, Reverse<Vec<u8>>, bool, usize)> =
            BinaryHeap::new();
        if self.nodes[start].weight.is_some()
            || !self.nodes[start].children.is_empty()
        {
            let b = self.nodes[start].best;
            h.push((b, Reverse(prefix.as_bytes().to_vec()), false, start));
        }
        while let Some((pri, Reverse(s), is_word, x)) = h.pop() {
            if out.len() == k {
                break;
            }
            if is_word {
                out.push((String::from_utf8(s).unwrap(), pri));
                continue;
            }
            if let Some(w) = self.nodes[x].weight {
                h.push((w, Reverse(s.clone()), true, x));
            }
            for (&c, &y) in &self.nodes[x].children {
                let mut t = s.clone();
                t.push(c);
                h.push((self.nodes[y].best, Reverse(t), false, y));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn autocomplete_korean() {
        let mut t = HashTrie::new();
        t.insert("서울", 90);
        t.insert("서울역", 70);
        t.insert("서울대", 80);
        t.insert("서초", 60);
        let r = t.top_k("서울", 2);
        assert_eq!(r, [("서울".into(), 90), ("서울대".into(), 80)]);
        assert_eq!(t.top_k("부산", 3), []);
        assert_eq!(t.remove("서울"), Some(90));
        assert_eq!(t.top_k("서", 1), [("서울대".into(), 80)]);
        assert_eq!(t.len(), 3);
    }

    #[test]
    fn random_topk_against_sort() {
        let mut r = Rng(11);
        let mut t = HashTrie::new();
        let mut m: BTreeMap<String, u64> = BTreeMap::new();
        for _ in 0..3000 {
            let key = r.word(3, 5);
            if r.below(4) == 0 {
                assert_eq!(t.remove(&key), m.remove(&key));
            } else {
                let w = r.below(20) as u64;
                t.insert(&key, w);
                m.insert(key, w);
            }
            let q = r.word(3, 2);
            let k = 1 + r.below(5);
            let mut want: Vec<(String, u64)> = m
                .iter()
                .filter(|(s, _)| s.starts_with(&q))
                .map(|(s, &w)| (s.clone(), w))
                .collect();
            want.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            want.truncate(k);
            assert_eq!(t.top_k(&q, k), want);
        }
    }
}
