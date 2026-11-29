//! 속성 그래프(property graph). 노드·간선이 레이블과 키–값 속성을
//! 갖는다. 각 노드가 자기 간선 목록을 직접 쥐는 "색인 없는 인접"
//! (index-free adjacency) 방식에, 레이블·속성 보조 색인을 더했다.

use std::collections::{BTreeMap, HashMap, HashSet};

pub type NodeId = usize;
pub type EdgeId = usize;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Value {
    Int(i64),
    Str(String),
}

#[derive(Clone, Debug)]
pub struct Node {
    pub label: String,
    pub props: BTreeMap<String, Value>,
    out: Vec<EdgeId>,
    inn: Vec<EdgeId>,
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub src: NodeId,
    pub dst: NodeId,
    pub rel: String,
    pub props: BTreeMap<String, Value>,
}

#[derive(Default)]
pub struct PropertyGraph {
    nodes: Vec<Node>,
    /// 삭제된 간선은 `None`(묘비)로 남긴다.
    edges: Vec<Option<Edge>>,
    by_label: HashMap<String, Vec<NodeId>>,
    /// (레이블, 속성 키, 값) → 노드 집합. 동등 조건 질의용.
    by_prop: HashMap<(String, String, Value), HashSet<NodeId>>,
}

impl PropertyGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// 노드 추가. 속성 색인까지 기대 O(속성 수).
    pub fn add_node(
        &mut self,
        label: &str,
        props: &[(&str, Value)],
    ) -> NodeId {
        let id = self.nodes.len();
        let props: BTreeMap<String, Value> = props
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect();
        for (k, v) in &props {
            self.by_prop
                .entry((label.into(), k.clone(), v.clone()))
                .or_default()
                .insert(id);
        }
        self.by_label.entry(label.into()).or_default().push(id);
        self.nodes.push(Node {
            label: label.into(),
            props,
            out: Vec::new(),
            inn: Vec::new(),
        });
        id
    }

    /// 방향 간선 추가. O(1) 분할 상환.
    pub fn add_edge(
        &mut self,
        src: NodeId,
        dst: NodeId,
        rel: &str,
    ) -> EdgeId {
        let id = self.edges.len();
        self.edges.push(Some(Edge {
            src,
            dst,
            rel: rel.into(),
            props: BTreeMap::new(),
        }));
        self.nodes[src].out.push(id);
        self.nodes[dst].inn.push(id);
        id
    }

    /// 간선 삭제. 양 끝의 목록에서 지우므로 O(deg).
    pub fn remove_edge(&mut self, e: EdgeId) -> bool {
        let Some(edge) = self.edges.get_mut(e).and_then(|x| x.take())
        else {
            return false;
        };
        self.nodes[edge.src].out.retain(|&x| x != e);
        self.nodes[edge.dst].inn.retain(|&x| x != e);
        true
    }

    pub fn node(&self, n: NodeId) -> &Node {
        &self.nodes[n]
    }

    /// 관계 이름이 `rel`인 나가는 이웃. O(deg). 다른 노드 수와 무관.
    pub fn out(&self, n: NodeId, rel: &str) -> Vec<NodeId> {
        self.nodes[n]
            .out
            .iter()
            .filter_map(|&e| self.edges[e].as_ref())
            .filter(|e| e.rel == rel)
            .map(|e| e.dst)
            .collect()
    }

    pub fn inn(&self, n: NodeId, rel: &str) -> Vec<NodeId> {
        self.nodes[n]
            .inn
            .iter()
            .filter_map(|&e| self.edges[e].as_ref())
            .filter(|e| e.rel == rel)
            .map(|e| e.src)
            .collect()
    }

    /// `MATCH (n:label {key: v})` 형태의 시작점 찾기. 기대 O(k).
    pub fn find(&self, label: &str, key: &str, v: &Value) -> Vec<NodeId> {
        let k = (label.to_string(), key.to_string(), v.clone());
        let mut r: Vec<NodeId> = self
            .by_prop
            .get(&k)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        r.sort_unstable();
        r
    }

    pub fn with_label(&self, label: &str) -> &[NodeId] {
        self.by_label.get(label).map_or(&[], |v| &v[..])
    }

    /// 시작점에서 `rel` 간선을 정확히 `hops`번 따라가 닿는 노드 집합.
    /// 친구의 친구 같은 다중 홉 질의. 방문 상한 `budget`을 넘으면
    /// `None`을 돌려 폭주 질의를 막는다.
    pub fn k_hop(
        &self,
        start: NodeId,
        rel: &str,
        hops: usize,
        budget: usize,
    ) -> Option<Vec<NodeId>> {
        let mut frontier = vec![start];
        let mut work = 0usize;
        for _ in 0..hops {
            let mut next = HashSet::new();
            for &u in &frontier {
                for v in self.out(u, rel) {
                    work += 1;
                    if work > budget {
                        return None;
                    }
                    next.insert(v);
                }
            }
            frontier = next.into_iter().collect();
        }
        frontier.sort_unstable();
        Some(frontier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn small_social() {
        let mut g = PropertyGraph::new();
        let kim =
            g.add_node("Person", &[("name", Value::Str("김".into()))]);
        let lee =
            g.add_node("Person", &[("name", Value::Str("이".into()))]);
        let park = g.add_node("Person", &[("age", Value::Int(30))]);
        let e = g.add_edge(kim, lee, "FOLLOWS");
        g.add_edge(lee, park, "FOLLOWS");
        assert_eq!(
            g.find("Person", "name", &Value::Str("이".into())),
            [lee]
        );
        assert_eq!(g.k_hop(kim, "FOLLOWS", 2, 100), Some(vec![park]));
        assert_eq!(g.k_hop(kim, "FOLLOWS", 2, 1), None);
        assert!(g.remove_edge(e));
        assert!(!g.remove_edge(e));
        assert!(g.inn(lee, "FOLLOWS").is_empty());
        assert_eq!(g.with_label("Person").len(), 3);
    }

    #[test]
    fn random_against_edge_list() {
        let mut r = Rng(99);
        let mut g = PropertyGraph::new();
        let n = 30;
        for i in 0..n {
            g.add_node("N", &[("m", Value::Int((i % 4) as i64))]);
        }
        let rels = ["A", "B"];
        let mut live: Vec<(EdgeId, usize, usize, &str)> = Vec::new();
        for _ in 0..3000 {
            if r.below(3) == 0 && !live.is_empty() {
                let i = r.below(live.len());
                let (e, ..) = live.swap_remove(i);
                assert!(g.remove_edge(e));
            } else {
                let (u, v) = (r.below(n), r.below(n));
                let rel = rels[r.below(2)];
                live.push((g.add_edge(u, v, rel), u, v, rel));
            }
            let u = r.below(n);
            let rel = rels[r.below(2)];
            let mut got = g.out(u, rel);
            let mut want: Vec<usize> = live
                .iter()
                .filter(|x| x.1 == u && x.3 == rel)
                .map(|x| x.2)
                .collect();
            got.sort_unstable();
            want.sort_unstable();
            assert_eq!(got, want);
        }
        let want: Vec<usize> = (0..n).filter(|i| i % 4 == 1).collect();
        assert_eq!(g.find("N", "m", &Value::Int(1)), want);
    }
}
