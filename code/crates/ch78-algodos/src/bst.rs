//! 퇴화하는 BST 와 트립. 둘 다 아레나(Vec) 위에 인덱스로 만든다.
//! 재귀 없이 반복으로 내려가므로, 깊이가 n 이 되어도 스택이 넘치지
//! 않는다(77장의 교훈). 대신 시간은 깊이에 비례한다.

const NIL: usize = usize::MAX;

struct Node {
    key: u64,
    pri: u64,
    l: usize,
    r: usize,
}

/// 균형을 잡지 않는 이진 탐색 트리(우선순위 무시) 또는
/// 무작위 우선순위로 힙 순서를 지키는 트립.
/// BST: 기대 O(log n)(무작위 입력), 최악 O(n)(정렬 입력).
/// 트립: 우선순위가 공격자에게 비밀이면 어떤 입력에도 기대 O(log n).
pub struct Tree {
    nodes: Vec<Node>,
    root: usize,
    treap: bool,
    seed: u64,
}

fn mix(mut z: u64) -> u64 {
    // splitmix64 마무리 함수: 시드+키를 우선순위로 섞는다.
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Tree {
    pub fn bst() -> Self {
        Tree {
            nodes: Vec::new(),
            root: NIL,
            treap: false,
            seed: 0,
        }
    }
    pub fn treap(seed: u64) -> Self {
        Tree {
            nodes: Vec::new(),
            root: NIL,
            treap: true,
            seed,
        }
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// 탐색 경로 길이(방문 노드 수). 없으면 None.
    pub fn depth_of(&self, key: u64) -> Option<usize> {
        let (mut cur, mut d) = (self.root, 0);
        while cur != NIL {
            d += 1;
            let n = &self.nodes[cur];
            if key == n.key {
                return Some(d);
            }
            cur = if key < n.key { n.l } else { n.r };
        }
        None
    }

    /// 트리 높이(반복 BFS). O(n).
    pub fn height(&self) -> usize {
        let mut h = 0;
        let mut level = if self.root == NIL {
            vec![]
        } else {
            vec![self.root]
        };
        while !level.is_empty() {
            h += 1;
            level = level
                .iter()
                .flat_map(|&i| [self.nodes[i].l, self.nodes[i].r])
                .filter(|&c| c != NIL)
                .collect();
        }
        h
    }

    /// 새로 넣었으면 true. 내려간 경로를 기록해 두었다가
    /// 트립이면 아래에서 위로 회전해 힙 순서를 맞춘다.
    pub fn insert(&mut self, key: u64) -> bool {
        let mut path: Vec<usize> = Vec::new();
        let mut cur = self.root;
        while cur != NIL {
            let n = &self.nodes[cur];
            if key == n.key {
                return false;
            }
            path.push(cur);
            cur = if key < n.key { n.l } else { n.r };
        }
        let id = self.nodes.len();
        let pri = if self.treap { mix(key ^ self.seed) } else { 0 };
        self.nodes.push(Node {
            key,
            pri,
            l: NIL,
            r: NIL,
        });
        self.attach(path.last().copied(), id);
        // 트립: 부모보다 우선순위가 크면 위로 회전
        while self.treap {
            let Some(p) = path.pop() else { break };
            if self.nodes[id].pri <= self.nodes[p].pri {
                break;
            }
            if self.nodes[p].l == id {
                self.nodes[p].l = self.nodes[id].r;
                self.nodes[id].r = p;
            } else {
                self.nodes[p].r = self.nodes[id].l;
                self.nodes[id].l = p;
            }
            self.attach(path.last().copied(), id);
        }
        true
    }

    /// 부모 p 의 알맞은 쪽(없으면 루트)에 child 를 단다.
    fn attach(&mut self, p: Option<usize>, child: usize) {
        match p {
            None => self.root = child,
            Some(p) => {
                if self.nodes[child].key < self.nodes[p].key {
                    self.nodes[p].l = child;
                } else {
                    self.nodes[p].r = child;
                }
            }
        }
    }

    /// 중위 순회(반복, 명시적 스택).
    pub fn keys(&self) -> Vec<u64> {
        let (mut out, mut st, mut cur) =
            (Vec::new(), Vec::new(), self.root);
        while cur != NIL || !st.is_empty() {
            while cur != NIL {
                st.push(cur);
                cur = self.nodes[cur].l;
            }
            let i = st.pop().unwrap();
            out.push(self.nodes[i].key);
            cur = self.nodes[i].r;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn sorted_input_degenerates_bst_not_treap() {
        let (mut b, mut t) = (Tree::bst(), Tree::treap(42));
        for k in 0..2000 {
            b.insert(k);
            t.insert(k);
        }
        assert_eq!(b.height(), 2000);
        assert!(t.height() < 60, "{}", t.height());
        assert_eq!(b.depth_of(1999), Some(2000));
        assert_eq!(Tree::bst().height(), 0);
    }

    #[test]
    fn random_vs_btreeset() {
        for treap in [false, true] {
            let mut t = if treap { Tree::treap(7) } else { Tree::bst() };
            let mut m = BTreeSet::new();
            let mut x = 5u64;
            for _ in 0..5000 {
                x = mix(x);
                let k = x % 3000;
                assert_eq!(t.insert(k), m.insert(k));
                assert_eq!(t.depth_of(k).is_some(), true);
                assert_eq!(t.depth_of(3001), None);
            }
            assert_eq!(t.keys(), m.iter().copied().collect::<Vec<_>>());
            assert_eq!(t.len(), m.len());
        }
    }
}
