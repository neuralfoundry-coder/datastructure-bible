//! 우코넨(Ukkonen 1995) 온라인 접미사 트리.
//!
//! 간선 라벨은 (start, end) 텍스트 구간으로 저장하고, 잎의 끝은
//! "전역 끝"을 공유한다(한 번 잎이면 영원히 잎). 활성 지점
//! (active point)과 접미사 링크 덕분에 전체 O(n) 단계, 자식을
//! BTreeMap에 두므로 O(n log σ) 시간이다.

use std::collections::BTreeMap;

/// 텍스트 끝에 붙이는 고유 종결 문자(바이트 범위 밖).
pub const TERM: u16 = 256;

#[derive(Debug)]
struct Node {
    start: usize,
    /// None 이면 잎: 끝은 전역 끝을 따른다.
    end: Option<usize>,
    link: usize,
    next: BTreeMap<u16, usize>,
}

/// 접미사 트리. 노드 0이 루트다.
pub struct SuffixTree {
    text: Vec<u16>,
    nodes: Vec<Node>,
}

impl SuffixTree {
    /// `s` 뒤에 [`TERM`]을 붙여 트리를 만든다.
    pub fn new(s: &[u8]) -> Self {
        let mut text: Vec<u16> = s.iter().map(|&c| c as u16).collect();
        text.push(TERM);
        let mut t = SuffixTree {
            text,
            nodes: Vec::new(),
        };
        t.build();
        t
    }

    fn new_node(&mut self, start: usize, end: Option<usize>) -> usize {
        self.nodes.push(Node {
            start,
            end,
            link: 0,
            next: BTreeMap::new(),
        });
        self.nodes.len() - 1
    }

    /// 간선 길이. 잎은 현재 단계 `pos`까지(포함) 자란다.
    fn edge_len(&self, v: usize, pos: usize) -> usize {
        let nd = &self.nodes[v];
        nd.end.unwrap_or(pos + 1) - nd.start
    }

    fn build(&mut self) {
        let root = self.new_node(0, Some(0));
        let (mut an, mut ae, mut al) = (root, 0usize, 0usize);
        let mut remainder = 0usize;
        for pos in 0..self.text.len() {
            remainder += 1;
            let mut last: Option<usize> = None;
            // 직전에 만든 내부 노드의 접미사 링크를 v로 잇는다.
            let mut link_to = |nodes: &mut Vec<Node>, v: usize| {
                if let Some(l) = last {
                    nodes[l].link = v;
                }
                last = Some(v);
            };
            while remainder > 0 {
                if al == 0 {
                    ae = pos;
                }
                let c = self.text[ae];
                match self.nodes[an].next.get(&c).copied() {
                    None => {
                        // 규칙 2: 활성 노드에서 새 잎을 단다.
                        let leaf = self.new_node(pos, None);
                        self.nodes[an].next.insert(c, leaf);
                        link_to(&mut self.nodes, an);
                    }
                    Some(nx) => {
                        let el = self.edge_len(nx, pos);
                        if al >= el {
                            // 간선을 건너뛴다(skip/count 기법).
                            ae += el;
                            al -= el;
                            an = nx;
                            continue;
                        }
                        let s0 = self.nodes[nx].start;
                        if self.text[s0 + al] == self.text[pos] {
                            // 규칙 3: 이미 있다. 이번 단계 종료.
                            al += 1;
                            link_to(&mut self.nodes, an);
                            break;
                        }
                        // 간선 중간을 쪼개 내부 노드를 만든다.
                        let split = self.new_node(s0, Some(s0 + al));
                        self.nodes[an].next.insert(c, split);
                        let leaf = self.new_node(pos, None);
                        let cp = self.text[pos];
                        self.nodes[split].next.insert(cp, leaf);
                        self.nodes[nx].start += al;
                        let cn = self.text[self.nodes[nx].start];
                        self.nodes[split].next.insert(cn, nx);
                        link_to(&mut self.nodes, split);
                    }
                }
                remainder -= 1;
                if an == root && al > 0 {
                    al -= 1;
                    ae = pos + 1 - remainder;
                } else {
                    an = self.nodes[an].link;
                }
            }
        }
        // 잎의 끝을 확정한다.
        let n = self.text.len();
        for nd in &mut self.nodes {
            if nd.end.is_none() {
                nd.end = Some(n);
            }
        }
    }

    /// 노드 수(루트 포함).
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 잎 수. 종결 문자 덕분에 항상 |s|+1 이다.
    pub fn leaf_count(&self) -> usize {
        self.nodes
            .iter()
            .skip(1)
            .filter(|v| v.next.is_empty())
            .count()
    }

    /// 패턴을 따라 내려가 도착한 노드(간선 중간이면 그 아래 노드).
    /// O(m log σ).
    fn walk(&self, pat: &[u8]) -> Option<usize> {
        let (mut v, mut i) = (0usize, 0usize);
        while i < pat.len() {
            let c = pat[i] as u16;
            let nx = *self.nodes[v].next.get(&c)?;
            let nd = &self.nodes[nx];
            let e = nd.end.unwrap();
            for k in nd.start..e {
                if i == pat.len() {
                    break;
                }
                if self.text[k] != pat[i] as u16 {
                    return None;
                }
                i += 1;
            }
            v = nx;
        }
        Some(v)
    }

    /// 부분 문자열 여부. O(m log σ).
    pub fn contains(&self, pat: &[u8]) -> bool {
        self.walk(pat).is_some()
    }

    /// 출현 횟수 = 도착 노드 아래 잎 수. O(m log σ + occ).
    pub fn count(&self, pat: &[u8]) -> usize {
        let Some(v) = self.walk(pat) else { return 0 };
        let (mut cnt, mut st) = (0, vec![v]);
        while let Some(u) = st.pop() {
            if self.nodes[u].next.is_empty() {
                cnt += 1;
            }
            st.extend(self.nodes[u].next.values());
        }
        cnt
    }

    /// 서로 다른 (비어 있지 않은) 부분 문자열 수.
    /// 간선 길이 합에서 종결 문자를 포함하는 것을 뺀다.
    pub fn distinct_substrings(&self) -> usize {
        let n = self.text.len();
        self.nodes
            .iter()
            .skip(1)
            .map(|v| {
                let e = v.end.unwrap();
                // 잎 간선의 마지막 글자는 종결 문자다.
                if e == n {
                    e - v.start - 1
                } else {
                    e - v.start
                }
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;
    use std::collections::HashSet;

    fn naive_count(t: &[u8], p: &[u8]) -> usize {
        if p.len() > t.len() {
            return 0;
        }
        (0..=t.len() - p.len())
            .filter(|&i| &t[i..i + p.len()] == p)
            .count()
    }

    #[test]
    fn banana() {
        let st = SuffixTree::new(b"banana");
        assert_eq!(st.leaf_count(), 7);
        assert_eq!(st.count(b"ana"), 2);
        assert_eq!(st.count(b"nan"), 1);
        assert!(!st.contains(b"nab"));
        assert_eq!(st.distinct_substrings(), 15);
        // 내부 노드 ≤ 잎 - 1
        assert!(st.node_count() <= 2 * st.leaf_count());
    }

    #[test]
    fn random_vs_naive() {
        let rng = Rng::new(31337);
        for _ in 0..400 {
            let n = rng.below(60) as usize;
            let t = rng.text(n, 1 + rng.below(4) as u8);
            let st = SuffixTree::new(&t);
            assert_eq!(st.leaf_count(), n + 1);
            let mut set = HashSet::new();
            for i in 0..n {
                for j in i + 1..=n {
                    set.insert(&t[i..j]);
                }
            }
            assert_eq!(st.distinct_substrings(), set.len());
            for _ in 0..10 {
                let p = rng.text(1 + rng.below(4) as usize, 4);
                assert_eq!(st.count(&p), naive_count(&t, &p));
            }
        }
    }
}
