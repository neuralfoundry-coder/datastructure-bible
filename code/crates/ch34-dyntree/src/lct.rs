//! 링크–컷 트리(Sleator–Tarjan 1983). 스플레이 트리로 선호 경로를
//! 표현한다. 모든 연산은 분할 상환 O(log n)이다.

use std::ops::Add;

const NIL: usize = usize::MAX;

#[derive(Clone, Debug)]
struct Node<T> {
    ch: [usize; 2],
    /// 스플레이 부모 또는 경로 부모(path-parent)를 함께 담는다.
    p: usize,
    rev: bool,
    val: T,
    agg: T,
}

/// 정점마다 값 `T`를 갖고, 경로 위 값의 합을 묻는 링크–컷 트리.
pub struct LinkCut<T> {
    t: Vec<Node<T>>,
}

impl<T: Copy + Add<Output = T> + Default> LinkCut<T> {
    /// 정점 `n`개짜리 숲(간선 없음)을 만든다. O(n).
    pub fn new(vals: &[T]) -> Self {
        let t = vals
            .iter()
            .map(|&v| Node {
                ch: [NIL, NIL],
                p: NIL,
                rev: false,
                val: v,
                agg: v,
            })
            .collect();
        LinkCut { t }
    }

    pub fn len(&self) -> usize {
        self.t.len()
    }

    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }

    /// `x`가 자기 스플레이 트리의 뿌리인가? 부모가 없거나,
    /// 부모의 자식이 아니면(경로 부모 포인터) 뿌리다.
    fn is_root(&self, x: usize) -> bool {
        let p = self.t[x].p;
        p == NIL || (self.t[p].ch[0] != x && self.t[p].ch[1] != x)
    }

    fn pull(&mut self, x: usize) {
        let mut a = self.t[x].val;
        for c in self.t[x].ch {
            if c != NIL {
                a = self.t[c].agg + a;
            }
        }
        self.t[x].agg = a;
    }

    fn push(&mut self, x: usize) {
        if self.t[x].rev {
            self.t[x].ch.swap(0, 1);
            for c in self.t[x].ch {
                if c != NIL {
                    self.t[c].rev ^= true;
                }
            }
            self.t[x].rev = false;
        }
    }

    fn rotate(&mut self, x: usize) {
        let p = self.t[x].p;
        let g = self.t[p].p;
        let d = (self.t[p].ch[1] == x) as usize;
        if !self.is_root(p) {
            let gd = (self.t[g].ch[1] == p) as usize;
            self.t[g].ch[gd] = x;
        }
        self.t[x].p = g;
        let b = self.t[x].ch[d ^ 1];
        self.t[p].ch[d] = b;
        if b != NIL {
            self.t[b].p = p;
        }
        self.t[x].ch[d ^ 1] = p;
        self.t[p].p = x;
        self.pull(p);
        self.pull(x);
    }

    fn splay(&mut self, x: usize) {
        // 위에서 아래로 뒤집기 표시를 먼저 내린다.
        let mut stack = vec![x];
        let mut y = x;
        while !self.is_root(y) {
            y = self.t[y].p;
            stack.push(y);
        }
        while let Some(z) = stack.pop() {
            self.push(z);
        }
        while !self.is_root(x) {
            let p = self.t[x].p;
            if !self.is_root(p) {
                let g = self.t[p].p;
                let zz = (self.t[g].ch[0] == p) == (self.t[p].ch[0] == x);
                self.rotate(if zz { p } else { x });
            }
            self.rotate(x);
        }
    }

    /// 뿌리에서 `x`까지를 하나의 선호 경로로 만든다. 분할 상환
    /// O(log n). 돌려주는 값은 마지막으로 이어 붙인 경로의 꼭대기.
    fn access(&mut self, x: usize) -> usize {
        let mut last = NIL;
        let mut y = x;
        while y != NIL {
            self.splay(y);
            self.t[y].ch[1] = last;
            self.pull(y);
            last = y;
            y = self.t[y].p;
        }
        self.splay(x);
        last
    }

    /// `x`를 자기 트리의 뿌리로 만든다(evert). O(log n).
    pub fn make_root(&mut self, x: usize) {
        self.access(x);
        self.t[x].rev ^= true;
        self.push(x);
    }

    /// `x`가 속한 트리의 뿌리. O(log n).
    pub fn find_root(&mut self, x: usize) -> usize {
        self.access(x);
        let mut y = x;
        loop {
            self.push(y);
            let l = self.t[y].ch[0];
            if l == NIL {
                break;
            }
            y = l;
        }
        self.splay(y);
        y
    }

    /// 두 정점이 같은 트리에 있는가? O(log n).
    pub fn connected(&mut self, u: usize, v: usize) -> bool {
        u == v || self.find_root(u) == self.find_root(v)
    }

    /// 간선 (u, v)를 잇는다. 이미 연결돼 있으면 `false`. O(log n).
    pub fn link(&mut self, u: usize, v: usize) -> bool {
        if self.connected(u, v) {
            return false;
        }
        self.make_root(u);
        self.t[u].p = v; // 경로 부모 포인터로 매단다.
        true
    }

    /// 간선 (u, v)를 끊는다. 간선이 없으면 `false`. O(log n).
    pub fn cut(&mut self, u: usize, v: usize) -> bool {
        self.make_root(u);
        self.access(v);
        // 이제 u–v 경로가 하나의 스플레이 트리다. 간선이 있으려면
        // v의 왼쪽 부분 트리가 정확히 u 한 노드여야 한다.
        let l = self.t[v].ch[0];
        if l != u || self.t[u].ch != [NIL, NIL] {
            return false;
        }
        self.t[v].ch[0] = NIL;
        self.t[u].p = NIL;
        self.pull(v);
        true
    }

    /// u–v 경로 위 정점 값의 합. 연결돼 있지 않으면 `None`.
    pub fn path_sum(&mut self, u: usize, v: usize) -> Option<T> {
        if !self.connected(u, v) {
            return None;
        }
        self.make_root(u);
        self.access(v);
        Some(self.t[v].agg)
    }

    /// 정점 값을 바꾼다. O(log n).
    pub fn set(&mut self, x: usize, val: T) {
        self.access(x);
        self.t[x].val = val;
        self.pull(x);
    }

    /// 뿌리를 `r`로 잡았을 때 `u`, `v`의 최소 공통 조상.
    pub fn lca(&mut self, r: usize, u: usize, v: usize) -> Option<usize> {
        if !self.connected(r, u) || !self.connected(r, v) {
            return None;
        }
        self.make_root(r);
        self.access(u);
        Some(self.access(v))
    }
}
