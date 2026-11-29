//! 배열 트라이: 노드마다 자식 26칸 배열. 소문자 a–z 전용.
//! 탐색·삽입은 O(L)(L = 키 길이)이고 알파벳 크기와 무관하지만,
//! 노드 하나가 26 × 4 바이트를 차지해 메모리가 크다.

const SIGMA: usize = 26;
const NONE: u32 = 0; // 0번 노드는 뿌리라 자식이 될 수 없다.

#[derive(Clone)]
struct Node<V> {
    next: [u32; SIGMA],
    val: Option<V>,
}

pub struct ArrayTrie<V> {
    nodes: Vec<Node<V>>,
    len: usize,
}

impl<V> Default for ArrayTrie<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> ArrayTrie<V> {
    pub fn new() -> Self {
        ArrayTrie {
            nodes: vec![Node {
                next: [NONE; SIGMA],
                val: None,
            }],
            len: 0,
        }
    }

    fn idx(c: u8) -> usize {
        assert!(c.is_ascii_lowercase(), "a–z만 허용");
        (c - b'a') as usize
    }

    /// 삽입. 이전 값을 돌려준다. O(L).
    pub fn insert(&mut self, key: &str, v: V) -> Option<V> {
        let mut x = 0usize;
        for &c in key.as_bytes() {
            let i = Self::idx(c);
            if self.nodes[x].next[i] == NONE {
                self.nodes.push(Node {
                    next: [NONE; SIGMA],
                    val: None,
                });
                let n = (self.nodes.len() - 1) as u32;
                self.nodes[x].next[i] = n;
            }
            x = self.nodes[x].next[i] as usize;
        }
        let old = self.nodes[x].val.replace(v);
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn walk(&self, key: &str) -> Option<usize> {
        let mut x = 0usize;
        for &c in key.as_bytes() {
            if !c.is_ascii_lowercase() {
                return None;
            }
            let n = self.nodes[x].next[Self::idx(c)];
            if n == NONE {
                return None;
            }
            x = n as usize;
        }
        Some(x)
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        self.walk(key).and_then(|x| self.nodes[x].val.as_ref())
    }

    /// 값만 지운다(노드는 남긴다: 게으른 삭제). O(L).
    pub fn remove(&mut self, key: &str) -> Option<V> {
        let x = self.walk(key)?;
        let old = self.nodes[x].val.take();
        if old.is_some() {
            self.len -= 1;
        }
        old
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 접두사 `p`로 시작하는 키를 사전순으로. O(L + 출력 노드 수).
    pub fn keys_with_prefix(&self, p: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(x) = self.walk(p) {
            let mut buf = p.as_bytes().to_vec();
            self.collect(x, &mut buf, &mut out);
        }
        out
    }

    fn collect(&self, x: usize, buf: &mut Vec<u8>, out: &mut Vec<String>) {
        if self.nodes[x].val.is_some() {
            out.push(String::from_utf8(buf.clone()).unwrap());
        }
        for i in 0..SIGMA {
            let n = self.nodes[x].next[i];
            if n != NONE {
                buf.push(b'a' + i as u8);
                self.collect(n as usize, buf, out);
                buf.pop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn basics() {
        let mut t = ArrayTrie::new();
        t.insert("tea", 1);
        t.insert("ten", 2);
        t.insert("to", 3);
        assert_eq!(t.get("te"), None);
        assert_eq!(t.get("TEA"), None);
        assert_eq!(t.keys_with_prefix("te"), ["tea", "ten"]);
        t.insert("", 0);
        assert_eq!(t.get(""), Some(&0));
        assert_eq!(t.remove("ten"), Some(2));
        assert_eq!(t.len(), 3);
    }

    #[test]
    fn random_against_btreemap() {
        let mut r = Rng(3);
        let mut t = ArrayTrie::new();
        let mut m = BTreeMap::new();
        for i in 0..5000 {
            let k = r.word(4, 6);
            match r.below(3) {
                0 => assert_eq!(t.remove(&k), m.remove(&k)),
                _ => assert_eq!(t.insert(&k, i), m.insert(k.clone(), i)),
            }
            let q = r.word(4, 3);
            let want: Vec<String> = m
                .range(q.clone()..)
                .take_while(|(k, _)| k.starts_with(&q))
                .map(|(k, _)| k.clone())
                .collect();
            assert_eq!(t.keys_with_prefix(&q), want);
            assert_eq!(t.len(), m.len());
        }
    }
}
