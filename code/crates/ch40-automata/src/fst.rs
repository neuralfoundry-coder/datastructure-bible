//! 최소 비순환 유한 상태 변환기(FST): 정렬된 키 → `u64` 맵.
//!
//! 출력은 간선 위에 놓이고 경로를 따라 더한다. 공통 접두사의 출력을
//! 가능한 한 앞(루트 쪽)으로 밀어 두어야 접미사가 최대한 공유된다
//! (Mihov·Maurel 2001). Lucene 과 `fst` crate 의 핵심 아이디어다.

use crate::Automaton;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Node {
    is_final: bool,
    final_out: u64,
    /// (바이트, 출력, 도착 노드). 바이트 순 정렬.
    edges: Vec<(u8, u64, u32)>,
}

impl Node {
    fn new() -> Self {
        Node {
            is_final: false,
            final_out: 0,
            edges: Vec::new(),
        }
    }
}

/// 빌드 오류.
#[derive(Debug, PartialEq, Eq)]
pub enum BuildError {
    /// 키가 엄격한 사전순이 아니다.
    OutOfOrder,
}

/// FST 증분 빌더.
pub struct FstBuilder {
    nodes: Vec<Node>,
    register: HashMap<Node, u32>,
    unchecked: Vec<(u32, u32)>, // (부모, 자식); 간선은 부모의 마지막 간선
    prev: Vec<u8>,
    started: bool,
}

impl Default for FstBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl FstBuilder {
    /// 빈 빌더.
    pub fn new() -> Self {
        FstBuilder {
            nodes: vec![Node::new()],
            register: HashMap::new(),
            unchecked: Vec::new(),
            prev: Vec::new(),
            started: false,
        }
    }

    /// 키와 값을 넣는다. 평균 $O(|k| + sigma |k|)$.
    pub fn insert(
        &mut self,
        key: &[u8],
        value: u64,
    ) -> Result<(), BuildError> {
        if self.started && key <= self.prev.as_slice() {
            return Err(BuildError::OutOfOrder);
        }
        self.started = true;
        let common = key
            .iter()
            .zip(self.prev.iter())
            .take_while(|(a, b)| a == b)
            .count();
        self.minimize(common);
        // 공통 접두사 위의 출력을 나눈다: 간선에는 min 만 남기고
        // 나머지는 자식의 모든 출구(간선·종료 출력)로 밀어 낸다.
        let mut out = value;
        for i in 0..common {
            let (parent, child) = self.unchecked[i];
            let e = self.nodes[parent as usize].edges.last_mut().unwrap();
            let keep = e.1.min(out);
            let push = e.1 - keep;
            e.1 = keep;
            out -= keep;
            if push > 0 {
                let c = &mut self.nodes[child as usize];
                for edge in &mut c.edges {
                    edge.1 += push;
                }
                if c.is_final {
                    c.final_out += push;
                }
            }
        }
        let mut cur = if common == 0 {
            0
        } else {
            self.unchecked[common - 1].1
        };
        if common == key.len() {
            // 빈 키(첫 키)만 여기에 온다.
            let n = &mut self.nodes[cur as usize];
            n.is_final = true;
            n.final_out = out;
        } else {
            for (j, &b) in key[common..].iter().enumerate() {
                let id = self.nodes.len() as u32;
                self.nodes.push(Node::new());
                let o = if j == 0 { out } else { 0 };
                self.nodes[cur as usize].edges.push((b, o, id));
                self.unchecked.push((cur, id));
                cur = id;
            }
            self.nodes[cur as usize].is_final = true;
        }
        self.prev.clear();
        self.prev.extend_from_slice(key);
        Ok(())
    }

    fn minimize(&mut self, down_to: usize) {
        while self.unchecked.len() > down_to {
            let (parent, child) = self.unchecked.pop().unwrap();
            let sig = self.nodes[child as usize].clone();
            match self.register.get(&sig) {
                Some(&same) => {
                    let p = &mut self.nodes[parent as usize];
                    p.edges.last_mut().unwrap().2 = same;
                }
                None => {
                    self.register.insert(sig, child);
                }
            }
        }
    }

    /// 빌드를 끝낸다. 도달 가능한 노드만 남긴다.
    pub fn finish(mut self) -> Fst {
        self.minimize(0);
        let old = self.nodes;
        let mut map = vec![u32::MAX; old.len()];
        let mut order = vec![0u32];
        map[0] = 0;
        let mut stack = vec![0u32];
        while let Some(n) = stack.pop() {
            for &(_, _, c) in &old[n as usize].edges {
                if map[c as usize] == u32::MAX {
                    map[c as usize] = order.len() as u32;
                    order.push(c);
                    stack.push(c);
                }
            }
        }
        let nodes = order
            .iter()
            .map(|&o| {
                let mut n = old[o as usize].clone();
                for e in &mut n.edges {
                    e.2 = map[e.2 as usize];
                }
                n
            })
            .collect();
        Fst { nodes }
    }
}

/// 완성된 FST.
pub struct Fst {
    nodes: Vec<Node>,
}

impl Fst {
    /// 정렬된 (키, 값) 쌍에서 만든다.
    pub fn from_sorted<I, K>(items: I) -> Result<Fst, BuildError>
    where
        I: IntoIterator<Item = (K, u64)>,
        K: AsRef<[u8]>,
    {
        let mut b = FstBuilder::new();
        for (k, v) in items {
            b.insert(k.as_ref(), v)?;
        }
        Ok(b.finish())
    }

    /// 노드 수.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 값 조회: 경로 위 출력의 합 + 종료 출력. $O(|k| log sigma)$.
    pub fn get(&self, key: &[u8]) -> Option<u64> {
        let mut n = 0usize;
        let mut sum = 0u64;
        for &b in key {
            let es = &self.nodes[n].edges;
            let i = es.binary_search_by_key(&b, |e| e.0).ok()?;
            sum += es[i].1;
            n = es[i].2 as usize;
        }
        let node = &self.nodes[n];
        node.is_final.then_some(sum + node.final_out)
    }

    /// 오토마톤이 받아들이는 (키, 값) 을 사전순으로.
    pub fn search<A: Automaton>(&self, aut: &A) -> Vec<(Vec<u8>, u64)> {
        let mut out = Vec::new();
        let mut key = Vec::new();
        let s0 = aut.start();
        if !aut.can_match(&s0) {
            return out;
        }
        if self.nodes[0].is_final && aut.is_match(&s0) {
            out.push((Vec::new(), self.nodes[0].final_out));
        }
        // (노드, 상태, 다음 간선, 지금까지 출력 합)
        let mut stack = vec![(0u32, s0, 0usize, 0u64)];
        while let Some(top) = stack.last_mut() {
            let (n, i, acc) = (top.0, top.2, top.3);
            let node = &self.nodes[n as usize];
            if i == node.edges.len() {
                stack.pop();
                key.pop();
                continue;
            }
            top.2 += 1;
            let (b, o, c) = node.edges[i];
            let ns = aut.step(&top.1, b);
            if !aut.can_match(&ns) {
                continue;
            }
            key.push(b);
            let child = &self.nodes[c as usize];
            if child.is_final && aut.is_match(&ns) {
                out.push((key.clone(), acc + o + child.final_out));
            }
            stack.push((c, ns, 0, acc + o));
        }
        out
    }

    /// 전체 (키, 값).
    pub fn entries(&self) -> Vec<(Vec<u8>, u64)> {
        self.search(&crate::dawg::All)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Prefix, Rng};
    use std::collections::BTreeMap;

    #[test]
    fn months() {
        let items = [
            ("jan", 31u64),
            ("jun", 30),
            ("jul", 31),
            ("mar", 31),
            ("may", 31),
        ];
        let mut v = items.to_vec();
        v.sort();
        let f = Fst::from_sorted(v.iter().map(|&(k, x)| (k, x))).unwrap();
        for (k, x) in items {
            assert_eq!(f.get(k.as_bytes()), Some(x));
        }
        assert_eq!(f.get(b"ju"), None);
        assert_eq!(f.get(b"june"), None);
    }

    #[test]
    fn prefix_key_and_empty() {
        let f =
            Fst::from_sorted([("", 7u64), ("a", 1), ("ab", 9)]).unwrap();
        assert_eq!(f.get(b""), Some(7));
        assert_eq!(f.get(b"a"), Some(1));
        assert_eq!(f.get(b"ab"), Some(9));
    }

    #[test]
    fn korean_utf8_order() {
        let mut v =
            vec![("서울", 9_386_034u64), ("부산", 3_293_362), ("대구", 1)];
        v.sort();
        let f = Fst::from_sorted(v.clone()).unwrap();
        for (k, x) in v {
            assert_eq!(f.get(k.as_bytes()), Some(x));
        }
    }

    #[test]
    fn random_against_btreemap() {
        let mut rng = Rng(0xdead_beef_1234_5678);
        for _ in 0..300 {
            let mut m = BTreeMap::new();
            for _ in 0..rng.below(50) {
                let k = rng.word(3, 6);
                let v = rng.below(4) * 10;
                m.insert(k, v);
            }
            let f =
                Fst::from_sorted(m.iter().map(|(k, &v)| (k, v))).unwrap();
            let want: Vec<_> =
                m.iter().map(|(k, &v)| (k.clone(), v)).collect();
            assert_eq!(f.entries(), want);
            for _ in 0..40 {
                let q = rng.word(4, 7);
                assert_eq!(f.get(&q), m.get(&q).copied());
            }
            let p = rng.word(3, 2);
            let pw: Vec<_> = want
                .iter()
                .filter(|(k, _)| k.starts_with(&p))
                .cloned()
                .collect();
            assert_eq!(f.search(&Prefix(&p)), pw);
        }
    }

    /// 값이 모두 같으면 FST 는 DAWG 와 노드 수가 같아야 한다.
    #[test]
    fn same_shape_as_dawg_when_values_equal() {
        let mut rng = Rng(7);
        for _ in 0..50 {
            let mut keys = std::collections::BTreeSet::new();
            for _ in 0..40 {
                keys.insert(rng.word(3, 6));
            }
            let d = crate::dawg::Dawg::from_sorted(&keys).unwrap();
            let f = Fst::from_sorted(keys.iter().map(|k| (k, 0))).unwrap();
            assert_eq!(d.node_count(), f.node_count());
        }
    }
}
