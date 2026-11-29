//! 상향식(bottom-up) 스플레이 트리 (Sleator & Tarjan 1985).
//!
//! 접근한 노드를 지그·지그지그·지그재그 회전으로 루트까지 올린다.
//! 한 번의 연산은 최악 O(n)일 수 있지만 m번 연산의 총비용은
//! O((m + n) log n), 즉 분할상환 O(log n)이다. 스플레이를 반복문으로
//! 구현해 퇴화한 트리에서도 스택이 넘치지 않는다.

use std::cmp::Ordering;

const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    val: V,
    left: usize,
    right: usize,
    parent: usize,
}

/// 스플레이 트리 맵. 읽기 연산도 트리 모양을 바꾸므로 `&mut self`.
pub struct SplayTree<K, V> {
    nodes: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    root: usize,
    len: usize,
    /// 누적 회전 수(분할상환 분석 계측).
    pub rotations: u64,
}

impl<K: Ord, V> Default for SplayTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> SplayTree<K, V> {
    /// 빈 트리. O(1).
    pub fn new() -> Self {
        SplayTree {
            nodes: Vec::new(),
            free: Vec::new(),
            root: NIL,
            len: 0,
            rotations: 0,
        }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가. O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn n(&self, i: usize) -> &Node<K, V> {
        self.nodes[i].as_ref().expect("살아 있는 노드")
    }

    fn m(&mut self, i: usize) -> &mut Node<K, V> {
        self.nodes[i].as_mut().expect("살아 있는 노드")
    }

    fn set_parent(&mut self, c: usize, p: usize) {
        if c != NIL {
            self.m(c).parent = p;
        }
    }

    /// x를 부모 위로 한 단계 올린다. O(1).
    fn rotate(&mut self, x: usize) {
        self.rotations += 1;
        let p = self.n(x).parent;
        let g = self.n(p).parent;
        if self.n(p).left == x {
            let b = self.n(x).right;
            self.m(p).left = b;
            self.set_parent(b, p);
            self.m(x).right = p;
        } else {
            let b = self.n(x).left;
            self.m(p).right = b;
            self.set_parent(b, p);
            self.m(x).left = p;
        }
        self.m(p).parent = x;
        self.m(x).parent = g;
        if g == NIL {
            self.root = x;
        } else if self.n(g).left == p {
            self.m(g).left = x;
        } else {
            self.m(g).right = x;
        }
    }

    /// x를 루트로 올린다. 분할상환 O(log n).
    fn splay(&mut self, x: usize) {
        while self.n(x).parent != NIL {
            let p = self.n(x).parent;
            let g = self.n(p).parent;
            if g == NIL {
                self.rotate(x); // 지그
            } else if (self.n(g).left == p) == (self.n(p).left == x) {
                self.rotate(p); // 지그지그: 부모 먼저
                self.rotate(x);
            } else {
                self.rotate(x); // 지그재그: 자신을 두 번
                self.rotate(x);
            }
        }
    }

    /// key를 찾아 내려가다 멈춘 마지막 노드(일치 또는 이웃).
    fn descend(&self, key: &K) -> usize {
        let mut x = self.root;
        let mut last = NIL;
        while x != NIL {
            last = x;
            match key.cmp(&self.n(x).key) {
                Ordering::Less => x = self.n(x).left,
                Ordering::Greater => x = self.n(x).right,
                Ordering::Equal => return x,
            }
        }
        last
    }

    /// 키를 찾고, 마지막으로 닿은 노드를 루트로 올린다.
    /// 분할상환 O(log n).
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let x = self.descend(key);
        if x == NIL {
            return None;
        }
        self.splay(x);
        let n = self.n(x);
        (n.key == *key).then_some(&n.val)
    }

    /// 삽입 후 새 노드를 루트로 올린다. 분할상환 O(log n).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let p = self.descend(&key);
        if p != NIL && self.n(p).key == key {
            self.splay(p);
            return Some(std::mem::replace(&mut self.m(p).val, val));
        }
        let node = Node {
            key,
            val,
            left: NIL,
            right: NIL,
            parent: p,
        };
        let x = match self.free.pop() {
            Some(i) => {
                self.nodes[i] = Some(node);
                i
            }
            None => {
                self.nodes.push(Some(node));
                self.nodes.len() - 1
            }
        };
        if p == NIL {
            self.root = x;
        } else if self.n(x).key < self.n(p).key {
            self.m(p).left = x;
        } else {
            self.m(p).right = x;
        }
        self.len += 1;
        self.splay(x);
        None
    }

    /// 삭제: 대상을 루트로 올린 뒤 왼쪽 부분 트리의 최댓값을
    /// 스플레이해 오른쪽 부분 트리를 붙인다. 분할상환 O(log n).
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let x = self.descend(key);
        if x == NIL {
            return None;
        }
        self.splay(x);
        if self.n(x).key != *key {
            return None;
        }
        let (l, r) = (self.n(x).left, self.n(x).right);
        self.set_parent(l, NIL);
        self.set_parent(r, NIL);
        if l == NIL {
            self.root = r;
        } else {
            let mut mx = l;
            while self.n(mx).right != NIL {
                mx = self.n(mx).right;
            }
            self.root = l;
            self.splay(mx); // 이제 mx는 오른쪽 자식이 없는 루트
            self.m(mx).right = r;
            self.set_parent(r, mx);
        }
        self.len -= 1;
        self.free.push(x);
        self.nodes[x].take().map(|n| n.val)
    }

    /// 루트의 키(마지막 접근 위치). O(1).
    pub fn root_key(&self) -> Option<&K> {
        (self.root != NIL).then(|| &self.n(self.root).key)
    }

    /// 높이. 명시적 스택을 써 O(n).
    pub fn height(&self) -> usize {
        let mut best = 0;
        let mut st = Vec::new();
        if self.root != NIL {
            st.push((self.root, 1));
        }
        while let Some((x, d)) = st.pop() {
            best = best.max(d);
            for c in [self.n(x).left, self.n(x).right] {
                if c != NIL {
                    st.push((c, d + 1));
                }
            }
        }
        best
    }

    /// 중위 순회 키 목록(모양은 바꾸지 않는다). O(n).
    pub fn keys(&self) -> Vec<&K> {
        let mut out = Vec::with_capacity(self.len);
        let mut st = Vec::new();
        let mut x = self.root;
        loop {
            while x != NIL {
                st.push(x);
                x = self.n(x).left;
            }
            match st.pop() {
                None => break,
                Some(i) => {
                    out.push(&self.n(i).key);
                    x = self.n(i).right;
                }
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
    fn degenerate_then_one_access_halves_depth() {
        let mut t = SplayTree::new();
        let n = 100_000u32;
        for i in 0..n {
            t.insert(i, ()); // 매번 새 루트: 왼쪽으로 긴 사슬
        }
        assert_eq!(t.height(), n as usize);
        // 가장 깊은 노드를 한 번 접근하면 깊이가 대략 절반이 된다.
        assert!(t.get(&0).is_some());
        assert!(t.height() <= n as usize / 2 + 2);
    }

    #[test]
    fn sequential_access_is_linear() {
        let mut t = SplayTree::new();
        let mut rng = Rng::new(5);
        let n = 50_000u64;
        let mut ks: Vec<u64> = (0..n).collect();
        for i in (1..ks.len()).rev() {
            let j = rng.below(i as u64 + 1) as usize;
            ks.swap(i, j);
        }
        for &k in &ks {
            t.insert(k, ());
        }
        let before = t.rotations;
        for k in 0..n {
            t.get(&k);
        }
        // 순차 접근 정리: 총 회전 O(n). 상수는 넉넉히 잡는다.
        assert!(t.rotations - before < 5 * n);
    }

    #[test]
    fn amortized_bound_on_random_ops() {
        let mut t = SplayTree::new();
        let mut rng = Rng::new(99);
        let m = 200_000u64;
        for _ in 0..m {
            let k = rng.below(10_000);
            if rng.below(3) == 0 {
                t.remove(&k);
            } else {
                t.insert(k, ());
            }
        }
        // 3 log2 n + 1 ≈ 41(n=10^4). 회전 수는 그 이하여야 한다.
        assert!(t.rotations < 41 * m);
    }

    #[test]
    fn random_ops_match_btreemap() {
        let mut rng = Rng::new(20);
        let mut t = SplayTree::new();
        let mut m = BTreeMap::new();
        for step in 0..30_000u32 {
            let k = rng.below(400);
            match rng.below(3) {
                0 => assert_eq!(t.insert(k, step), m.insert(k, step)),
                1 => assert_eq!(t.remove(&k), m.remove(&k)),
                _ => assert_eq!(t.get(&k), m.get(&k)),
            }
            assert_eq!(t.len(), m.len());
            if step % 53 == 0 {
                let ks: Vec<_> = m.keys().collect();
                assert_eq!(t.keys(), ks);
            }
        }
    }
}
