//! 오일러 투어 트리(Henzinger–King 1995). 트리의 오일러 투어를
//! 트립(treap) 하나로 저장한다. 정점 노드 (v, v)와 방향 간선 노드
//! (u, v), (v, u)가 투어에 나타난다. 연산은 기대 O(log n)이다.

use std::collections::HashMap;

const NIL: usize = usize::MAX;

#[derive(Clone, Debug)]
struct Node {
    l: usize,
    r: usize,
    p: usize,
    pri: u64,
    size: usize,
    /// 이 부분 트리 안의 정점 노드 수(성분 크기 질의용).
    verts: usize,
    is_vert: bool,
}

/// 간선 삽입·삭제와 연결성 질의를 지원하는 동적 숲.
pub struct EulerTourForest {
    t: Vec<Node>,
    edge: HashMap<(usize, usize), usize>,
    free: Vec<usize>,
    seed: u64,
}

impl EulerTourForest {
    /// 정점 `n`개, 간선 없는 숲. O(n).
    pub fn new(n: usize) -> Self {
        let mut f = EulerTourForest {
            t: Vec::with_capacity(3 * n),
            edge: HashMap::new(),
            free: Vec::new(),
            seed: 0x9E37_79B9_7F4A_7C15,
        };
        for _ in 0..n {
            f.alloc(true);
        }
        f
    }

    fn rand(&mut self) -> u64 {
        // xorshift64: 우선순위용 의사 난수.
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }

    fn alloc(&mut self, is_vert: bool) -> usize {
        let pri = self.rand();
        let n = Node {
            l: NIL,
            r: NIL,
            p: NIL,
            pri,
            size: 1,
            verts: is_vert as usize,
            is_vert,
        };
        if let Some(i) = self.free.pop() {
            self.t[i] = n;
            i
        } else {
            self.t.push(n);
            self.t.len() - 1
        }
    }

    fn sz(&self, x: usize) -> usize {
        if x == NIL {
            0
        } else {
            self.t[x].size
        }
    }

    fn vc(&self, x: usize) -> usize {
        if x == NIL {
            0
        } else {
            self.t[x].verts
        }
    }

    fn update(&mut self, x: usize) {
        let (l, r) = (self.t[x].l, self.t[x].r);
        self.t[x].size = 1 + self.sz(l) + self.sz(r);
        self.t[x].verts =
            self.t[x].is_vert as usize + self.vc(l) + self.vc(r);
        if l != NIL {
            self.t[l].p = x;
        }
        if r != NIL {
            self.t[r].p = x;
        }
    }

    fn merge(&mut self, a: usize, b: usize) -> usize {
        if a == NIL {
            return b;
        }
        if b == NIL {
            return a;
        }
        if self.t[a].pri > self.t[b].pri {
            let r = self.t[a].r;
            let m = self.merge(r, b);
            self.t[a].r = m;
            self.update(a);
            self.t[a].p = NIL;
            a
        } else {
            let l = self.t[b].l;
            let m = self.merge(a, l);
            self.t[b].l = m;
            self.update(b);
            self.t[b].p = NIL;
            b
        }
    }

    /// 앞 `k`개와 나머지로 자른다. 두 뿌리의 부모는 NIL이 된다.
    fn split(&mut self, x: usize, k: usize) -> (usize, usize) {
        if x == NIL {
            return (NIL, NIL);
        }
        let ls = self.sz(self.t[x].l);
        let res = if k <= ls {
            let l = self.t[x].l;
            let (a, b) = self.split(l, k);
            self.t[x].l = b;
            self.update(x);
            (a, x)
        } else {
            let r = self.t[x].r;
            let (a, b) = self.split(r, k - ls - 1);
            self.t[x].r = a;
            self.update(x);
            (x, b)
        };
        for y in [res.0, res.1] {
            if y != NIL {
                self.t[y].p = NIL;
            }
        }
        res
    }

    fn root(&self, mut x: usize) -> usize {
        while self.t[x].p != NIL {
            x = self.t[x].p;
        }
        x
    }

    /// 투어 안에서 노드 `x`의 0부터 센 위치. 기대 O(log n).
    fn index(&self, mut x: usize) -> usize {
        let mut i = self.sz(self.t[x].l);
        while self.t[x].p != NIL {
            let p = self.t[x].p;
            if self.t[p].r == x {
                i += self.sz(self.t[p].l) + 1;
            }
            x = p;
        }
        i
    }

    /// 투어를 회전해 정점 `v`에서 시작하게 한다. 새 뿌리를 돌려준다.
    fn reroot(&mut self, v: usize) -> usize {
        let r = self.root(v);
        let i = self.index(v);
        let (a, b) = self.split(r, i);
        self.merge(b, a)
    }

    pub fn connected(&self, u: usize, v: usize) -> bool {
        self.root(u) == self.root(v)
    }

    /// `v`가 속한 트리의 정점 수. 기대 O(log n).
    pub fn component_size(&self, v: usize) -> usize {
        self.t[self.root(v)].verts
    }

    /// 간선 (u, v) 삽입. 이미 연결돼 있으면 `false`.
    pub fn link(&mut self, u: usize, v: usize) -> bool {
        if u == v || self.connected(u, v) {
            return false;
        }
        let tu = self.reroot(u);
        let tv = self.reroot(v);
        let e1 = self.alloc(false);
        let e2 = self.alloc(false);
        self.edge.insert((u, v), e1);
        self.edge.insert((v, u), e2);
        let m = self.merge(tu, e1);
        let m = self.merge(m, tv);
        self.merge(m, e2);
        true
    }

    /// 간선 (u, v) 삭제. 간선이 없으면 `false`.
    pub fn cut(&mut self, u: usize, v: usize) -> bool {
        let (Some(mut e1), Some(mut e2)) =
            (self.edge.remove(&(u, v)), self.edge.remove(&(v, u)))
        else {
            return false;
        };
        let (mut i, mut j) = (self.index(e1), self.index(e2));
        if i > j {
            std::mem::swap(&mut i, &mut j);
            std::mem::swap(&mut e1, &mut e2);
        }
        let r = self.root(e1);
        // 투어 = A e1 B e2 C. B는 떨어져 나갈 쪽 트리다.
        let (a, rest) = self.split(r, i);
        let (mid, c) = self.split(rest, j - i + 1);
        let (_, mid) = self.split(mid, 1);
        let k = self.sz(mid) - 1;
        let (_b, _) = self.split(mid, k);
        self.merge(a, c);
        self.free.push(e1);
        self.free.push(e2);
        true
    }
}
