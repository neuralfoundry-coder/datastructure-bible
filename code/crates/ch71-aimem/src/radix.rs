//! 접두사 공유 캐시: 압축 간선 래딕스 트리(SGLang의 RadixAttention과
//! 같은 발상). 요청의 토큰 열에서 가장 긴 캐시된 접두사를 찾고,
//! 용량을 넘으면 가장 오래 안 쓴 잎부터 축출한다.
//! match/insert: $O(L)$ (L = 토큰 수, 자식 탐색은 해시),
//! 축출: 잎 수 m에 대해 $O(m)$ 선형 탐색(교육용).

use std::collections::HashMap;

struct Node {
    edge: Vec<u32>,
    children: HashMap<u32, usize>,
    parent: usize,
    last_used: u64,
}

pub struct RadixCache {
    nodes: Vec<Option<Node>>,
    free: Vec<usize>,
    clock: u64,
    tokens: usize,
    capacity: usize,
}

impl RadixCache {
    pub fn new(capacity: usize) -> Self {
        let root = Node {
            edge: vec![],
            children: HashMap::new(),
            parent: 0,
            last_used: u64::MAX,
        };
        RadixCache {
            nodes: vec![Some(root)],
            free: vec![],
            clock: 0,
            tokens: 0,
            capacity,
        }
    }

    pub fn cached_tokens(&self) -> usize {
        self.tokens
    }

    fn n(&self, i: usize) -> &Node {
        self.nodes[i].as_ref().unwrap()
    }

    fn nm(&mut self, i: usize) -> &mut Node {
        self.nodes[i].as_mut().unwrap()
    }

    fn new_node(&mut self, node: Node) -> usize {
        if let Some(i) = self.free.pop() {
            self.nodes[i] = Some(node);
            i
        } else {
            self.nodes.push(Some(node));
            self.nodes.len() - 1
        }
    }

    /// 가장 긴 캐시 접두사 길이. 지나간 노드의 사용 시각을 갱신한다.
    pub fn match_prefix(&mut self, toks: &[u32]) -> usize {
        self.clock += 1;
        let mut cur = 0;
        let mut i = 0;
        while i < toks.len() {
            let Some(&c) = self.n(cur).children.get(&toks[i]) else {
                break;
            };
            let e = &self.n(c).edge;
            let k = e.iter().zip(&toks[i..]).take_while(|(a, b)| a == b);
            let k = k.count();
            let full = k == e.len();
            let clock = self.clock;
            self.nm(c).last_used = clock;
            i += k;
            if !full {
                break;
            }
            cur = c;
        }
        i
    }

    /// 토큰 열을 캐시에 넣는다. 간선 중간에서 갈라지면 노드를 쪼갠다.
    pub fn insert(&mut self, toks: &[u32]) {
        self.clock += 1;
        let clock = self.clock;
        let mut cur = 0;
        let mut i = 0;
        while i < toks.len() {
            match self.n(cur).children.get(&toks[i]).copied() {
                None => {
                    let leaf = self.new_node(Node {
                        edge: toks[i..].to_vec(),
                        children: HashMap::new(),
                        parent: cur,
                        last_used: clock,
                    });
                    self.nm(cur).children.insert(toks[i], leaf);
                    self.tokens += toks.len() - i;
                    break;
                }
                Some(c) => {
                    let e = &self.n(c).edge;
                    let k = e
                        .iter()
                        .zip(&toks[i..])
                        .take_while(|(a, b)| a == b)
                        .count();
                    if k < e.len() {
                        // c를 [0, k) 중간 노드와 [k, ..) 아래로 쪼갠다.
                        let tail = self.nm(c).edge.split_off(k);
                        let head = std::mem::take(&mut self.nm(c).edge);
                        let mid = self.new_node(Node {
                            edge: head,
                            children: HashMap::from([(tail[0], c)]),
                            parent: cur,
                            last_used: clock,
                        });
                        self.nm(c).edge = tail;
                        self.nm(c).parent = mid;
                        self.nm(cur).children.insert(toks[i], mid);
                        cur = mid;
                    } else {
                        self.nm(c).last_used = clock;
                        cur = c;
                    }
                    i += k;
                }
            }
        }
        self.evict();
    }

    /// 용량 이하가 될 때까지 LRU 잎을 지운다.
    fn evict(&mut self) {
        while self.tokens > self.capacity {
            let leaf = (1..self.nodes.len())
                .filter(|&i| {
                    self.nodes[i]
                        .as_ref()
                        .is_some_and(|n| n.children.is_empty())
                })
                .min_by_key(|&i| self.n(i).last_used)
                .expect("잎이 있어야 한다");
            let node = self.nodes[leaf].take().unwrap();
            self.free.push(leaf);
            self.tokens -= node.edge.len();
            self.nm(node.parent).children.remove(&node.edge[0]);
        }
    }

    /// 불변식 검사: 토큰 수, 부모 링크, 자식 키 = 간선 첫 토큰.
    pub fn check(&self) {
        let mut total = 0;
        for (i, n) in self.nodes.iter().enumerate() {
            let Some(n) = n else { continue };
            if i != 0 {
                assert!(!n.edge.is_empty());
                total += n.edge.len();
                assert_eq!(self.n(n.parent).children[&n.edge[0]], i);
            }
            for (&k, &c) in &n.children {
                assert_eq!(self.n(c).edge[0], k);
            }
        }
        assert_eq!(total, self.tokens);
        assert!(self.tokens <= self.capacity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcp(a: &[u32], b: &[u32]) -> usize {
        a.iter().zip(b).take_while(|(x, y)| x == y).count()
    }

    #[test]
    fn matches_naive_without_eviction() {
        let mut rc = RadixCache::new(usize::MAX);
        let mut seen: Vec<Vec<u32>> = vec![];
        let mut x: u64 = 7;
        for _ in 0..3000 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let len = (x >> 40) as usize % 12;
            // 작은 알파벳으로 공통 접두사가 자주 생기게 한다.
            let q: Vec<u32> =
                (0..len).map(|j| ((x >> (j * 2)) & 3) as u32).collect();
            let want = seen.iter().map(|s| lcp(s, &q)).max().unwrap_or(0);
            assert_eq!(rc.match_prefix(&q), want);
            if x % 3 == 0 {
                rc.insert(&q);
                seen.push(q);
            }
            rc.check();
        }
    }

    #[test]
    fn eviction_keeps_capacity_and_soundness() {
        let mut rc = RadixCache::new(50);
        let mut seen: Vec<Vec<u32>> = vec![];
        let mut x: u64 = 99;
        for _ in 0..2000 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let len = 1 + (x >> 40) as usize % 10;
            let q: Vec<u32> =
                (0..len).map(|j| ((x >> (j * 2)) & 3) as u32).collect();
            let upper = seen.iter().map(|s| lcp(s, &q)).max().unwrap_or(0);
            assert!(rc.match_prefix(&q) <= upper);
            rc.insert(&q);
            seen.push(q.clone());
            rc.check();
            // 방금 넣은 열은 (용량 안이면) 전부 맞아야 한다.
            assert_eq!(rc.match_prefix(&q), q.len());
        }
    }
}
