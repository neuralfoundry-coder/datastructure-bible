//! CLRS식 고전 레드–블랙 트리. 노드를 `Vec` 아레나에 두고
//! 인덱스로 연결한다. 인덱스 0은 공용 경비 노드 NIL(검정)이다.
//!
//! 부모 링크가 있어 삽입 수리(회전 최대 2회)와 삭제 수리(회전
//! 최대 3회)를 교과서 그대로 옮길 수 있다. `unsafe`는 쓰지 않는다.

use std::cmp::Ordering;

const NIL: usize = 0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Color {
    Red,
    Black,
}

struct Node<K, V> {
    kv: Option<(K, V)>, // NIL과 빈 슬롯은 None
    color: Color,
    left: usize,
    right: usize,
    parent: usize,
}

/// 배열 아레나 위의 레드–블랙 트리 맵.
pub struct RbTree<K, V> {
    nodes: Vec<Node<K, V>>,
    free: Vec<usize>,
    root: usize,
    len: usize,
    /// 지금까지 수행한 회전 수(분석용 계측).
    pub rotations: u64,
}

impl<K: Ord, V> Default for RbTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> RbTree<K, V> {
    /// 빈 트리. O(1).
    pub fn new() -> Self {
        let nil = Node {
            kv: None,
            color: Color::Black,
            left: NIL,
            right: NIL,
            parent: NIL,
        };
        RbTree {
            nodes: vec![nil],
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

    fn key(&self, x: usize) -> &K {
        &self.nodes[x].kv.as_ref().expect("NIL의 키").0
    }

    fn find(&self, key: &K) -> usize {
        let mut x = self.root;
        while x != NIL {
            match key.cmp(self.key(x)) {
                Ordering::Less => x = self.nodes[x].left,
                Ordering::Greater => x = self.nodes[x].right,
                Ordering::Equal => return x,
            }
        }
        NIL
    }

    /// 키로 값을 찾는다. O(log n).
    pub fn get(&self, key: &K) -> Option<&V> {
        let x = self.find(key);
        self.nodes[x].kv.as_ref().map(|p| &p.1)
    }

    fn alloc(&mut self, key: K, val: V, parent: usize) -> usize {
        let n = Node {
            kv: Some((key, val)),
            color: Color::Red,
            left: NIL,
            right: NIL,
            parent,
        };
        match self.free.pop() {
            Some(i) => {
                self.nodes[i] = n;
                i
            }
            None => {
                self.nodes.push(n);
                self.nodes.len() - 1
            }
        }
    }

    fn left_rotate(&mut self, x: usize) {
        self.rotations += 1;
        let y = self.nodes[x].right;
        let b = self.nodes[y].left;
        self.nodes[x].right = b;
        if b != NIL {
            self.nodes[b].parent = x;
        }
        let p = self.nodes[x].parent;
        self.nodes[y].parent = p;
        if p == NIL {
            self.root = y;
        } else if self.nodes[p].left == x {
            self.nodes[p].left = y;
        } else {
            self.nodes[p].right = y;
        }
        self.nodes[y].left = x;
        self.nodes[x].parent = y;
    }

    fn right_rotate(&mut self, x: usize) {
        self.rotations += 1;
        let y = self.nodes[x].left;
        let b = self.nodes[y].right;
        self.nodes[x].left = b;
        if b != NIL {
            self.nodes[b].parent = x;
        }
        let p = self.nodes[x].parent;
        self.nodes[y].parent = p;
        if p == NIL {
            self.root = y;
        } else if self.nodes[p].right == x {
            self.nodes[p].right = y;
        } else {
            self.nodes[p].left = y;
        }
        self.nodes[y].right = x;
        self.nodes[x].parent = y;
    }

    fn red(&self, x: usize) -> bool {
        self.nodes[x].color == Color::Red
    }

    /// 삽입. 같은 키면 값을 바꾼다. O(log n), 회전 최대 2회.
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let mut y = NIL;
        let mut x = self.root;
        let mut go_left = false;
        while x != NIL {
            y = x;
            match key.cmp(self.key(x)) {
                Ordering::Less => {
                    go_left = true;
                    x = self.nodes[x].left;
                }
                Ordering::Greater => {
                    go_left = false;
                    x = self.nodes[x].right;
                }
                Ordering::Equal => {
                    let kv = self.nodes[x].kv.as_mut().unwrap();
                    return Some(std::mem::replace(&mut kv.1, val));
                }
            }
        }
        let z = self.alloc(key, val, y);
        if y == NIL {
            self.root = z;
        } else if go_left {
            self.nodes[y].left = z;
        } else {
            self.nodes[y].right = z;
        }
        self.len += 1;
        self.insert_fixup(z);
        None
    }

    fn insert_fixup(&mut self, mut z: usize) {
        while self.red(self.nodes[z].parent) {
            let p = self.nodes[z].parent;
            let g = self.nodes[p].parent;
            if p == self.nodes[g].left {
                let u = self.nodes[g].right;
                if self.red(u) {
                    // 경우 1: 삼촌이 빨강 → 색 뒤집고 위로
                    self.nodes[p].color = Color::Black;
                    self.nodes[u].color = Color::Black;
                    self.nodes[g].color = Color::Red;
                    z = g;
                } else {
                    if z == self.nodes[p].right {
                        // 경우 2: 꺾인 모양 → 펴기
                        z = p;
                        self.left_rotate(z);
                    }
                    // 경우 3: 일자 모양 → 할아버지에서 회전
                    let p = self.nodes[z].parent;
                    let g = self.nodes[p].parent;
                    self.nodes[p].color = Color::Black;
                    self.nodes[g].color = Color::Red;
                    self.right_rotate(g);
                }
            } else {
                let u = self.nodes[g].left;
                if self.red(u) {
                    self.nodes[p].color = Color::Black;
                    self.nodes[u].color = Color::Black;
                    self.nodes[g].color = Color::Red;
                    z = g;
                } else {
                    if z == self.nodes[p].left {
                        z = p;
                        self.right_rotate(z);
                    }
                    let p = self.nodes[z].parent;
                    let g = self.nodes[p].parent;
                    self.nodes[p].color = Color::Black;
                    self.nodes[g].color = Color::Red;
                    self.left_rotate(g);
                }
            }
        }
        let r = self.root;
        self.nodes[r].color = Color::Black;
    }

    /// u 자리에 v를 앉힌다. v가 NIL이어도 parent는 기록한다.
    fn transplant(&mut self, u: usize, v: usize) {
        let p = self.nodes[u].parent;
        if p == NIL {
            self.root = v;
        } else if u == self.nodes[p].left {
            self.nodes[p].left = v;
        } else {
            self.nodes[p].right = v;
        }
        self.nodes[v].parent = p;
    }

    fn minimum(&self, mut x: usize) -> usize {
        while self.nodes[x].left != NIL {
            x = self.nodes[x].left;
        }
        x
    }

    /// 삭제. O(log n), 회전 최대 3회.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let z = self.find(key);
        if z == NIL {
            return None;
        }
        let mut y = z;
        let mut y_color = self.nodes[y].color;
        let x;
        if self.nodes[z].left == NIL {
            x = self.nodes[z].right;
            self.transplant(z, x);
        } else if self.nodes[z].right == NIL {
            x = self.nodes[z].left;
            self.transplant(z, x);
        } else {
            y = self.minimum(self.nodes[z].right);
            y_color = self.nodes[y].color;
            x = self.nodes[y].right;
            if self.nodes[y].parent == z {
                self.nodes[x].parent = y;
            } else {
                self.transplant(y, x);
                let zr = self.nodes[z].right;
                self.nodes[y].right = zr;
                self.nodes[zr].parent = y;
            }
            self.transplant(z, y);
            let zl = self.nodes[z].left;
            self.nodes[y].left = zl;
            self.nodes[zl].parent = y;
            self.nodes[y].color = self.nodes[z].color;
        }
        if y_color == Color::Black {
            self.delete_fixup(x);
        }
        // NIL의 parent는 임시 기록이므로 되돌려 둔다.
        self.nodes[NIL].parent = NIL;
        self.len -= 1;
        self.free.push(z);
        let n = &mut self.nodes[z];
        n.left = NIL;
        n.right = NIL;
        n.parent = NIL;
        n.kv.take().map(|p| p.1)
    }

    fn delete_fixup(&mut self, mut x: usize) {
        // x는 "검정을 하나 더 짊어진" 노드다.
        while x != self.root && !self.red(x) {
            let p = self.nodes[x].parent;
            if x == self.nodes[p].left {
                let mut w = self.nodes[p].right;
                if self.red(w) {
                    // 경우 1: 형제가 빨강 → 회전해 검은 형제로
                    self.nodes[w].color = Color::Black;
                    self.nodes[p].color = Color::Red;
                    self.left_rotate(p);
                    w = self.nodes[p].right;
                }
                let (wl, wr) = (self.nodes[w].left, self.nodes[w].right);
                if !self.red(wl) && !self.red(wr) {
                    // 경우 2: 형제의 두 자식이 검정 → 검정을 위로
                    self.nodes[w].color = Color::Red;
                    x = p;
                } else {
                    if !self.red(wr) {
                        // 경우 3: 가까운 조카만 빨강 → 형제에서 회전
                        self.nodes[wl].color = Color::Black;
                        self.nodes[w].color = Color::Red;
                        self.right_rotate(w);
                        w = self.nodes[p].right;
                    }
                    // 경우 4: 먼 조카가 빨강 → 부모에서 회전, 끝
                    self.nodes[w].color = self.nodes[p].color;
                    self.nodes[p].color = Color::Black;
                    let wr = self.nodes[w].right;
                    self.nodes[wr].color = Color::Black;
                    self.left_rotate(p);
                    x = self.root;
                }
            } else {
                let mut w = self.nodes[p].left;
                if self.red(w) {
                    self.nodes[w].color = Color::Black;
                    self.nodes[p].color = Color::Red;
                    self.right_rotate(p);
                    w = self.nodes[p].left;
                }
                let (wl, wr) = (self.nodes[w].left, self.nodes[w].right);
                if !self.red(wl) && !self.red(wr) {
                    self.nodes[w].color = Color::Red;
                    x = p;
                } else {
                    if !self.red(wl) {
                        self.nodes[wr].color = Color::Black;
                        self.nodes[w].color = Color::Red;
                        self.left_rotate(w);
                        w = self.nodes[p].left;
                    }
                    self.nodes[w].color = self.nodes[p].color;
                    self.nodes[p].color = Color::Black;
                    let wl = self.nodes[w].left;
                    self.nodes[wl].color = Color::Black;
                    self.right_rotate(p);
                    x = self.root;
                }
            }
        }
        self.nodes[x].color = Color::Black;
    }

    /// 중위 순회 키 목록. O(n).
    pub fn keys(&self) -> Vec<&K> {
        let mut out = Vec::with_capacity(self.len);
        let mut stack = Vec::new();
        let mut x = self.root;
        loop {
            while x != NIL {
                stack.push(x);
                x = self.nodes[x].left;
            }
            match stack.pop() {
                None => break,
                Some(n) => {
                    out.push(self.key(n));
                    x = self.nodes[n].right;
                }
            }
        }
        out
    }

    /// 다섯 가지 성질과 부모 링크를 검사하고 검은 높이를 준다. O(n).
    pub fn check(&self) -> Result<usize, &'static str> {
        if self.red(NIL) {
            return Err("성질 3: NIL이 빨강");
        }
        if self.red(self.root) {
            return Err("성질 2: 루트가 빨강");
        }
        self.check_at(self.root, None, None)
    }

    fn check_at(
        &self,
        x: usize,
        lo: Option<&K>,
        hi: Option<&K>,
    ) -> Result<usize, &'static str> {
        if x == NIL {
            return Ok(1);
        }
        let k = self.key(x);
        if lo.is_some_and(|lo| k <= lo) || hi.is_some_and(|hi| k >= hi) {
            return Err("BST 순서 위반");
        }
        let (l, r) = (self.nodes[x].left, self.nodes[x].right);
        for c in [l, r] {
            if c != NIL && self.nodes[c].parent != x {
                return Err("부모 링크 불일치");
            }
        }
        if self.red(x) && (self.red(l) || self.red(r)) {
            return Err("성질 4: 빨강의 자식이 빨강");
        }
        let a = self.check_at(l, lo, Some(k))?;
        let b = self.check_at(r, Some(k), hi)?;
        if a != b {
            return Err("성질 5: 검은 높이 불일치");
        }
        Ok(a + usize::from(!self.red(x)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn clrs_figure_sequence() {
        let mut t = RbTree::new();
        for k in [11, 2, 14, 1, 7, 15, 5, 8, 4] {
            t.insert(k, ());
            t.check().unwrap();
        }
        let ks: Vec<i32> = t.keys().into_iter().copied().collect();
        assert_eq!(ks, vec![1, 2, 4, 5, 7, 8, 11, 14, 15]);
    }

    #[test]
    fn rotations_per_insert_bounded() {
        let mut t = RbTree::new();
        let mut rng = Rng::new(7);
        for _ in 0..10_000 {
            let before = t.rotations;
            t.insert(rng.next(), ());
            assert!(t.rotations - before <= 2);
        }
        for k in t.keys().into_iter().copied().collect::<Vec<_>>() {
            let before = t.rotations;
            t.remove(&k);
            assert!(t.rotations - before <= 3);
        }
        assert!(t.is_empty());
    }

    #[test]
    fn random_ops_match_btreemap() {
        let mut rng = Rng::new(2024);
        let mut t = RbTree::new();
        let mut m = BTreeMap::new();
        for step in 0..30_000u32 {
            let k = rng.below(700);
            if rng.below(2) == 0 {
                assert_eq!(t.insert(k, step), m.insert(k, step));
            } else {
                assert_eq!(t.remove(&k), m.remove(&k));
            }
            assert_eq!(t.get(&k), m.get(&k));
            assert_eq!(t.len(), m.len());
            if step % 101 == 0 {
                t.check().unwrap();
                let ks: Vec<_> = m.keys().collect();
                assert_eq!(t.keys(), ks);
            }
        }
        // 빈 슬롯 재사용으로 아레나가 무한히 자라지 않는다.
        assert!(t.nodes.len() <= 701);
    }
}
