//! 최소 DAWG(directed acyclic word graph, 최소 비순환 결정 오토마톤).
//!
//! 사전순으로 정렬된 단어를 한 번 훑으며 최소 오토마톤을 만든다
//! (Daciuk·Mihov·Watson·Watson 2000). 공통 접미사를 공유하므로
//! 트라이보다 노드가 훨씬 적다.

use crate::Automaton;
use std::collections::HashMap;

/// 노드 하나. 간선은 바이트 순으로 정렬되어 있다.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Node {
    is_final: bool,
    edges: Vec<(u8, u32)>,
}

impl Node {
    fn new() -> Self {
        Node {
            is_final: false,
            edges: Vec::new(),
        }
    }
    /// 이진 탐색으로 간선을 찾는다. $O(log sigma)$.
    fn get(&self, b: u8) -> Option<u32> {
        self.edges
            .binary_search_by_key(&b, |e| e.0)
            .ok()
            .map(|i| self.edges[i].1)
    }
}

/// 빌드 오류.
#[derive(Debug, PartialEq, Eq)]
pub enum BuildError {
    /// 입력이 엄격한 사전순이 아니다(중복 포함).
    OutOfOrder,
}

/// 증분 빌더. `insert` 를 사전순으로 부르고 `finish` 한다.
pub struct DawgBuilder {
    nodes: Vec<Node>,
    /// 서명 → 등록된 노드 번호. 최소화의 핵심 표.
    register: HashMap<Node, u32>,
    /// 아직 등록하지 않은 경로: (부모, 바이트, 자식).
    unchecked: Vec<(u32, u8, u32)>,
    prev: Vec<u8>,
    started: bool,
}

impl Default for DawgBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl DawgBuilder {
    /// 빈 빌더. 노드 0 이 루트다.
    pub fn new() -> Self {
        DawgBuilder {
            nodes: vec![Node::new()],
            register: HashMap::new(),
            unchecked: Vec::new(),
            prev: Vec::new(),
            started: false,
        }
    }

    /// 단어 하나를 넣는다. 평균 $O(|w|)$ (해시 표 조회 포함).
    pub fn insert(&mut self, w: &[u8]) -> Result<(), BuildError> {
        if self.started && w <= self.prev.as_slice() {
            return Err(BuildError::OutOfOrder);
        }
        self.started = true;
        let common = w
            .iter()
            .zip(self.prev.iter())
            .take_while(|(a, b)| a == b)
            .count();
        // 공통 접두사 아래는 이제 바뀌지 않으므로 최소화한다.
        self.minimize(common);
        let mut cur = match self.unchecked.last() {
            Some(&(_, _, child)) => child,
            None => 0,
        };
        for &b in &w[common..] {
            let id = self.nodes.len() as u32;
            self.nodes.push(Node::new());
            self.nodes[cur as usize].edges.push((b, id));
            self.unchecked.push((cur, b, id));
            cur = id;
        }
        self.nodes[cur as usize].is_final = true;
        self.prev.clear();
        self.prev.extend_from_slice(w);
        Ok(())
    }

    /// `unchecked[down_to..]` 를 아래에서부터 등록하거나 합친다.
    fn minimize(&mut self, down_to: usize) {
        while self.unchecked.len() > down_to {
            let (parent, b, child) = self.unchecked.pop().unwrap();
            let sig = self.nodes[child as usize].clone();
            match self.register.get(&sig) {
                Some(&same) => {
                    // 똑같은 노드가 이미 있다: 간선을 그쪽으로 돌린다.
                    let p = &mut self.nodes[parent as usize];
                    let last = p.edges.last_mut().unwrap();
                    debug_assert_eq!(last.0, b);
                    last.1 = same;
                }
                None => {
                    self.register.insert(sig, child);
                }
            }
        }
    }

    /// 빌드를 끝내고 도달 가능한 노드만 남겨 번호를 다시 매긴다.
    pub fn finish(mut self) -> Dawg {
        self.minimize(0);
        let old = self.nodes;
        let mut map = vec![u32::MAX; old.len()];
        let mut order = Vec::new();
        let mut stack = vec![0u32];
        map[0] = 0;
        order.push(0u32);
        while let Some(n) = stack.pop() {
            for &(_, c) in &old[n as usize].edges {
                if map[c as usize] == u32::MAX {
                    map[c as usize] = order.len() as u32;
                    order.push(c);
                    stack.push(c);
                }
            }
        }
        let nodes: Vec<Node> = order
            .iter()
            .map(|&o| {
                let n = &old[o as usize];
                Node {
                    is_final: n.is_final,
                    edges: n
                        .edges
                        .iter()
                        .map(|&(b, c)| (b, map[c as usize]))
                        .collect(),
                }
            })
            .collect();
        let count = count_words(&nodes);
        Dawg { nodes, count }
    }
}

/// 각 노드 아래 단어 수. 비순환이므로 메모이제이션 DFS 로 $O(V+E)$.
fn count_words(nodes: &[Node]) -> Vec<u64> {
    let mut count = vec![u64::MAX; nodes.len()];
    // 후위 순회를 명시적 스택으로 한다(깊은 단어에서 스택 넘침 방지).
    let mut stack = vec![(0u32, false)];
    while let Some((n, done)) = stack.pop() {
        if count[n as usize] != u64::MAX {
            continue;
        }
        let node = &nodes[n as usize];
        if done {
            let mut c = node.is_final as u64;
            for &(_, ch) in &node.edges {
                c += count[ch as usize];
            }
            count[n as usize] = c;
        } else {
            stack.push((n, true));
            for &(_, ch) in &node.edges {
                if count[ch as usize] == u64::MAX {
                    stack.push((ch, false));
                }
            }
        }
    }
    count
}

/// 완성된 최소 DAWG. 불변이며 여러 스레드가 함께 읽어도 된다.
pub struct Dawg {
    nodes: Vec<Node>,
    count: Vec<u64>,
}

impl Dawg {
    /// 정렬된 단어 목록에서 바로 만든다.
    pub fn from_sorted<I, W>(words: I) -> Result<Dawg, BuildError>
    where
        I: IntoIterator<Item = W>,
        W: AsRef<[u8]>,
    {
        let mut b = DawgBuilder::new();
        for w in words {
            b.insert(w.as_ref())?;
        }
        Ok(b.finish())
    }

    /// 노드 수.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 간선 수.
    pub fn edge_count(&self) -> usize {
        self.nodes.iter().map(|n| n.edges.len()).sum()
    }

    /// 단어 수.
    pub fn len(&self) -> usize {
        self.count[0] as usize
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 포함 여부. $O(|w| log sigma)$.
    pub fn contains(&self, w: &[u8]) -> bool {
        let mut n = 0u32;
        for &b in w {
            match self.nodes[n as usize].get(b) {
                Some(c) => n = c,
                None => return false,
            }
        }
        self.nodes[n as usize].is_final
    }

    /// 단어의 사전순 번호(0부터). 최소 완전 해시로 쓸 수 있다.
    /// 지나치는 형제 간선 아래의 단어 수를 더한다. $O(|w| sigma)$.
    pub fn rank(&self, w: &[u8]) -> Option<u64> {
        let mut n = 0u32;
        let mut r = 0u64;
        for &b in w {
            let node = &self.nodes[n as usize];
            r += node.is_final as u64;
            let mut next = None;
            for &(eb, c) in &node.edges {
                if eb < b {
                    r += self.count[c as usize];
                } else {
                    if eb == b {
                        next = Some(c);
                    }
                    break;
                }
            }
            n = next?;
        }
        self.nodes[n as usize].is_final.then_some(r)
    }

    /// `rank` 의 역함수: `i` 번째 단어.
    pub fn select(&self, mut i: u64) -> Option<Vec<u8>> {
        if i >= self.count[0] {
            return None;
        }
        let mut n = 0u32;
        let mut out = Vec::new();
        loop {
            let node = &self.nodes[n as usize];
            if node.is_final {
                if i == 0 {
                    return Some(out);
                }
                i -= 1;
            }
            let mut moved = false;
            for &(b, c) in &node.edges {
                let k = self.count[c as usize];
                if i < k {
                    out.push(b);
                    n = c;
                    moved = true;
                    break;
                }
                i -= k;
            }
            debug_assert!(moved);
        }
    }

    /// 오토마톤이 받아들이는 단어를 사전순으로 모은다.
    /// DAWG 와 오토마톤의 곱(product)을 DFS 로 걷는다.
    pub fn search<A: Automaton>(&self, aut: &A) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        let mut word = Vec::new();
        // (노드, 오토마톤 상태, 다음에 볼 간선 번호)
        let mut stack = vec![(0u32, aut.start(), 0usize)];
        let s0 = &stack[0].1;
        if !aut.can_match(s0) {
            return out;
        }
        if self.nodes[0].is_final && aut.is_match(s0) {
            out.push(Vec::new());
        }
        while let Some(top) = stack.last_mut() {
            let (n, i) = (top.0, top.2);
            let node = &self.nodes[n as usize];
            if i == node.edges.len() {
                stack.pop();
                word.pop();
                continue;
            }
            top.2 += 1;
            let (b, c) = node.edges[i];
            let ns = aut.step(&top.1, b);
            if !aut.can_match(&ns) {
                continue;
            }
            word.push(b);
            if self.nodes[c as usize].is_final && aut.is_match(&ns) {
                out.push(word.clone());
            }
            stack.push((c, ns, 0));
        }
        out
    }

    /// 모든 단어(사전순).
    pub fn words(&self) -> Vec<Vec<u8>> {
        self.search(&All)
    }
}

/// 모든 문자열을 받아들이는 오토마톤.
pub struct All;

impl Automaton for All {
    type State = ();
    fn start(&self) {}
    fn step(&self, _: &(), _: u8) {}
    fn is_match(&self, _: &()) -> bool {
        true
    }
    fn can_match(&self, _: &()) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Prefix, Rng};
    use std::collections::BTreeSet;

    #[test]
    fn classic_example() {
        let w = ["tap", "taps", "top", "tops"];
        let d = Dawg::from_sorted(w).unwrap();
        // t → a|o → p → (final) → s → (final): 노드 5개.
        assert_eq!(d.node_count(), 5);
        assert!(d.contains(b"tops"));
        assert!(!d.contains(b"to"));
        assert_eq!(d.rank(b"top"), Some(2));
        assert_eq!(d.select(3).unwrap(), b"tops");
    }

    #[test]
    fn empty_and_epsilon() {
        let d = Dawg::from_sorted(Vec::<&[u8]>::new()).unwrap();
        assert!(d.is_empty());
        assert!(!d.contains(b""));
        let d = Dawg::from_sorted([&b""[..], b"a"]).unwrap();
        assert!(d.contains(b""));
        assert_eq!(d.rank(b""), Some(0));
        assert_eq!(d.rank(b"a"), Some(1));
    }

    #[test]
    fn rejects_unsorted() {
        let mut b = DawgBuilder::new();
        b.insert(b"b").unwrap();
        assert_eq!(b.insert(b"a"), Err(BuildError::OutOfOrder));
        assert_eq!(b.insert(b"b"), Err(BuildError::OutOfOrder));
    }

    #[test]
    fn random_against_btreeset() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        for round in 0..200 {
            let mut set = BTreeSet::new();
            let n = rng.below(60);
            for _ in 0..n {
                set.insert(rng.word(3, 7));
            }
            let d = Dawg::from_sorted(&set).unwrap();
            assert_eq!(d.len(), set.len(), "round {round}");
            let all: Vec<_> = set.iter().cloned().collect();
            assert_eq!(d.words(), all);
            for (i, w) in all.iter().enumerate() {
                assert_eq!(d.rank(w), Some(i as u64));
                assert_eq!(d.select(i as u64).as_ref(), Some(w));
            }
            for _ in 0..50 {
                let q = rng.word(4, 8);
                assert_eq!(d.contains(&q), set.contains(&q));
            }
            let p = rng.word(3, 2);
            let want: Vec<_> =
                all.iter().filter(|w| w.starts_with(&p)).cloned().collect();
            assert_eq!(d.search(&Prefix(&p)), want);
        }
    }

    /// 최소성: 언어가 같은 두 노드가 없어야 한다(우측 언어 비교).
    #[test]
    fn is_minimal() {
        let mut rng = Rng(42);
        for _ in 0..50 {
            let mut set = BTreeSet::new();
            for _ in 0..40 {
                set.insert(rng.word(2, 6));
            }
            let d = Dawg::from_sorted(&set).unwrap();
            let mut langs = BTreeSet::new();
            for n in 0..d.node_count() {
                let mut l = Vec::new();
                collect(&d.nodes, n as u32, &mut Vec::new(), &mut l);
                assert!(langs.insert(l), "중복 우측 언어");
            }
        }
    }

    fn collect(
        ns: &[Node],
        n: u32,
        w: &mut Vec<u8>,
        out: &mut Vec<Vec<u8>>,
    ) {
        if ns[n as usize].is_final {
            out.push(w.clone());
        }
        for &(b, c) in &ns[n as usize].edges {
            w.push(b);
            collect(ns, c, w, out);
            w.pop();
        }
    }
}
