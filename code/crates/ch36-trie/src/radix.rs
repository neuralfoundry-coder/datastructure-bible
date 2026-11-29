//! 래딕스 트리(radix tree, 압축 트라이). 자식이 하나뿐인 노드 사슬을
//! 간선 레이블 하나로 합친다. 노드 수는 키 수 n에 대해 최대 2n이다.
//! 이진 알파벳에서 이 구조가 모리슨의 패트리샤(PATRICIA)다.

#[derive(Debug, Clone)]
struct Node<V> {
    /// 부모에서 이 노드로 오는 간선의 레이블.
    label: Vec<u8>,
    val: Option<V>,
    /// 첫 바이트 기준 정렬. 형제끼리 첫 바이트가 모두 다르다.
    kids: Vec<Node<V>>,
}

pub struct RadixTree<V> {
    root: Node<V>,
    len: usize,
}

impl<V> Default for RadixTree<V> {
    fn default() -> Self {
        Self::new()
    }
}

fn lcp(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

impl<V> Node<V> {
    fn new(label: Vec<u8>, val: Option<V>) -> Self {
        Node {
            label,
            val,
            kids: Vec::new(),
        }
    }

    fn find(&self, c: u8) -> Result<usize, usize> {
        self.kids.binary_search_by_key(&c, |k| k.label[0])
    }

    fn insert(&mut self, key: &[u8], v: V) -> Option<V> {
        if key.is_empty() {
            return self.val.replace(v);
        }
        match self.find(key[0]) {
            Err(i) => {
                self.kids.insert(i, Node::new(key.to_vec(), Some(v)));
                None
            }
            Ok(i) => {
                let kid = &mut self.kids[i];
                let l = lcp(&kid.label, key);
                if l < kid.label.len() {
                    // 간선을 l 지점에서 쪼갠다:
                    // kid(label) → mid(label[..l]) → kid(label[l..])
                    let rest = kid.label.split_off(l);
                    let mut mid =
                        Node::new(std::mem::take(&mut kid.label), None);
                    let mut old =
                        std::mem::replace(kid, Node::new(vec![], None));
                    old.label = rest;
                    mid.kids.push(old);
                    *kid = mid;
                }
                kid.insert(&key[l..], v)
            }
        }
    }

    fn get(&self, key: &[u8]) -> Option<&V> {
        if key.is_empty() {
            return self.val.as_ref();
        }
        let kid = &self.kids[self.find(key[0]).ok()?];
        key.strip_prefix(&kid.label[..]).and_then(|r| kid.get(r))
    }

    fn remove(&mut self, key: &[u8]) -> Option<V> {
        if key.is_empty() {
            return self.val.take();
        }
        let i = self.find(key[0]).ok()?;
        let kid = &mut self.kids[i];
        let rest = key.strip_prefix(&kid.label[..])?;
        let r = kid.remove(rest)?;
        // 정리: 빈 잎은 지우고, 값 없는 외자식 노드는 자식과 합친다.
        if kid.val.is_none() {
            match kid.kids.len() {
                0 => {
                    self.kids.remove(i);
                }
                1 => {
                    let mut only = kid.kids.pop().unwrap();
                    let mut lab = std::mem::take(&mut kid.label);
                    lab.extend_from_slice(&only.label);
                    only.label = lab;
                    *kid = only;
                }
                _ => {}
            }
        }
        Some(r)
    }

    fn count(&self) -> usize {
        1 + self.kids.iter().map(|k| k.count()).sum::<usize>()
    }

    fn collect(&self, buf: &mut Vec<u8>, out: &mut Vec<Vec<u8>>) {
        buf.extend_from_slice(&self.label);
        if self.val.is_some() {
            out.push(buf.clone());
        }
        for k in &self.kids {
            k.collect(buf, out);
        }
        buf.truncate(buf.len() - self.label.len());
    }
}

impl<V> RadixTree<V> {
    pub fn new() -> Self {
        RadixTree {
            root: Node::new(Vec::new(), None),
            len: 0,
        }
    }

    /// 삽입. O(L + 깊이 · log σ).
    pub fn insert(&mut self, key: &[u8], v: V) -> Option<V> {
        let r = self.root.insert(key, v);
        if r.is_none() {
            self.len += 1;
        }
        r
    }

    pub fn get(&self, key: &[u8]) -> Option<&V> {
        self.root.get(key)
    }

    pub fn remove(&mut self, key: &[u8]) -> Option<V> {
        let r = self.root.remove(key);
        if r.is_some() {
            self.len -= 1;
        }
        r
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 뿌리를 포함한 노드 수.
    pub fn node_count(&self) -> usize {
        self.root.count()
    }

    /// 사전순으로 모든 키.
    pub fn keys(&self) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        self.root.collect(&mut Vec::new(), &mut out);
        out
    }

    /// 가장 긴 접두사 일치(longest prefix match). 라우팅 표에서 쓴다.
    /// `key`의 접두사 중 저장된 가장 긴 키와 그 값. O(L).
    pub fn longest_prefix(&self, key: &[u8]) -> Option<(usize, &V)> {
        let mut node = &self.root;
        let mut depth = 0;
        let mut best = node.val.as_ref().map(|v| (0, v));
        loop {
            let rest = &key[depth..];
            if rest.is_empty() {
                return best;
            }
            let Ok(i) = node.find(rest[0]) else {
                return best;
            };
            let kid = &node.kids[i];
            if !rest.starts_with(&kid.label) {
                return best;
            }
            depth += kid.label.len();
            node = kid;
            if let Some(v) = &node.val {
                best = Some((depth, v));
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
    fn split_and_merge() {
        let mut t = RadixTree::new();
        t.insert(b"romane", 1);
        t.insert(b"romanus", 2);
        t.insert(b"romulus", 3);
        t.insert(b"rubens", 4);
        assert_eq!(t.get(b"roman"), None);
        assert_eq!(t.get(b"romulus"), Some(&3));
        // 뿌리, r, om, an, e, us, ulus, ubens
        assert_eq!(t.node_count(), 8);
        assert_eq!(t.remove(b"romanus"), Some(2));
        // an + e 가 ane 로 합쳐진다.
        assert_eq!(t.node_count(), 6);
        assert_eq!(t.longest_prefix(b"romanesque"), Some((6, &1)));
        assert_eq!(t.longest_prefix(b"ro"), None);
    }

    #[test]
    fn random_against_btreemap() {
        let mut r = Rng(17);
        let mut t = RadixTree::new();
        let mut m = BTreeMap::new();
        for i in 0..6000 {
            let k = r.word(3, 7).into_bytes();
            if r.below(3) == 0 {
                assert_eq!(t.remove(&k), m.remove(&k));
            } else {
                assert_eq!(t.insert(&k, i), m.insert(k.clone(), i));
            }
            assert_eq!(t.len(), m.len());
            // 압축 불변식: 노드 수 ≤ 2n + 1
            assert!(t.node_count() <= 2 * m.len() + 1);
        }
        let keys: Vec<Vec<u8>> = m.keys().cloned().collect();
        assert_eq!(t.keys(), keys);
        for _ in 0..500 {
            let q = r.word(3, 9).into_bytes();
            let want = (0..=q.len())
                .rev()
                .find_map(|l| m.get(&q[..l]).map(|v| (l, v)));
            assert_eq!(t.longest_prefix(&q), want);
        }
    }
}
