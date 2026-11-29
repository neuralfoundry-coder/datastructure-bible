//! 되돌리기(rollback)가 가능한 유니온–파인드.

/// 경로 압축을 쓰지 않고 크기 합치기만 쓰는 DSU.
///
/// 압축은 `find`가 트리를 바꾸므로 되돌리기 기록이 폭증한다.
/// 압축을 빼면 `union` 한 번이 바꾸는 칸이 정확히 두 개(`parent`
/// 하나, `size` 하나)라서 스택에 한 항목만 쌓으면 된다.
/// `find`는 O(log n), `union`은 O(log n), `rollback`은 항목당 O(1).
#[derive(Clone, Debug)]
pub struct RollbackDsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    /// 합쳐진 (붙은 루트, 받은 루트). 합치기 실패도 `None`으로 남긴다.
    history: Vec<Option<(usize, usize)>>,
    sets: usize,
}

impl RollbackDsu {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            history: Vec::new(),
            sets: n,
        }
    }

    pub fn find(&self, mut x: usize) -> usize {
        while self.parent[x] != x {
            x = self.parent[x];
        }
        x
    }

    pub fn same(&self, a: usize, b: usize) -> bool {
        self.find(a) == self.find(b)
    }

    pub fn sets(&self) -> usize {
        self.sets
    }

    /// 합치고 기록을 남긴다. 실패한 합치기도 기록해 `union`과
    /// `undo`가 항상 한 쌍이 되게 한다.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            self.history.push(None);
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.sets -= 1;
        self.history.push(Some((rb, ra)));
        true
    }

    /// 현재 시점(기록 길이)을 돌려준다.
    pub fn snapshot(&self) -> usize {
        self.history.len()
    }

    /// 마지막 `union` 하나를 되돌린다.
    pub fn undo(&mut self) {
        if let Some(Some((child, root))) = self.history.pop() {
            self.parent[child] = child;
            self.size[root] -= self.size[child];
            self.sets += 1;
        }
    }

    /// `snapshot`이 돌려준 시점까지 되돌린다.
    pub fn rollback(&mut self, t: usize) {
        assert!(t <= self.history.len(), "future snapshot");
        while self.history.len() > t {
            self.undo();
        }
    }
}

/// 오프라인 동적 연결성: 간선 추가·삭제와 "연결 요소 수" 질의를
/// 시간 축 세그먼트 트리 + 되돌리기 DSU로 푼다.
///
/// `ops[i]`는 `Add(u, v)`, `Remove(u, v)`, `Count` 중 하나다.
/// 각 간선이 살아 있는 시간 구간을 세그먼트 트리 노드 O(log q)개에
/// 붙이고, 트리를 깊이 우선으로 돌며 들어갈 때 합치고 나올 때
/// 되돌린다. 전체 O(q log q log n).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add(usize, usize),
    Remove(usize, usize),
    Count,
}

pub fn offline_connectivity(n: usize, ops: &[Op]) -> Vec<usize> {
    use std::collections::HashMap;
    let q = ops.len();
    let mut seg: Vec<Vec<(usize, usize)>> = vec![Vec::new(); 2 * q.max(1)];
    let mut open: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    let key = |u: usize, v: usize| (u.min(v), u.max(v));
    // 시간 구간 [l, r)를 반복형 세그먼트 트리 노드에 붙인다.
    let mut attach = |l: usize, r: usize, e: (usize, usize)| {
        let (mut l, mut r) = (l + q, r + q);
        while l < r {
            if l & 1 == 1 {
                seg[l].push(e);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                seg[r].push(e);
            }
            l >>= 1;
            r >>= 1;
        }
    };
    for (t, op) in ops.iter().enumerate() {
        match *op {
            Op::Add(u, v) => open.entry(key(u, v)).or_default().push(t),
            Op::Remove(u, v) => {
                let st = open.get_mut(&key(u, v)).and_then(|s| s.pop());
                let st = st.expect("remove of absent edge");
                attach(st, t, key(u, v));
            }
            Op::Count => {}
        }
    }
    for (e, starts) in open {
        for st in starts {
            attach(st, q, e);
        }
    }
    // 반복형 트리는 잎 순서가 시간 순서와 다를 수 있으므로
    // 잎마다 조상 경로를 직접 적용한다(교육용 단순 버전).
    let mut d = RollbackDsu::new(n);
    let mut out = Vec::new();
    for t in 0..q {
        if ops[t] != Op::Count {
            continue;
        }
        let snap = d.snapshot();
        let mut x = t + q;
        while x >= 1 {
            for &(u, v) in &seg[x] {
                d.union(u, v);
            }
            x >>= 1;
        }
        out.push(d.sets());
        d.rollback(snap);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{naive_labels, Rng};

    #[test]
    fn undo_restores_exact_state() {
        let mut d = RollbackDsu::new(5);
        d.union(0, 1);
        let s = d.snapshot();
        d.union(2, 3);
        d.union(1, 3);
        d.union(0, 2); // 실패하지만 기록된다
        assert!(d.same(0, 3));
        assert_eq!(d.sets(), 2);
        d.rollback(s);
        assert!(d.same(0, 1));
        assert!(!d.same(2, 3));
        assert_eq!(d.sets(), 4);
    }

    #[test]
    fn random_rollback_against_recompute() {
        let mut r = Rng(7);
        let n = 40;
        let mut d = RollbackDsu::new(n);
        let mut edges: Vec<(usize, usize)> = Vec::new();
        let mut marks: Vec<(usize, usize)> = Vec::new(); // (snap, len)
        for _ in 0..2000 {
            match r.below(4) {
                0 | 1 => {
                    let (a, b) = (r.below(n), r.below(n));
                    d.union(a, b);
                    edges.push((a, b));
                }
                2 => marks.push((d.snapshot(), edges.len())),
                _ => {
                    if let Some((s, len)) = marks.pop() {
                        d.rollback(s);
                        edges.truncate(len);
                    }
                }
            }
            let lab = naive_labels(n, &edges);
            let (x, y) = (r.below(n), r.below(n));
            assert_eq!(d.same(x, y), lab[x] == lab[y]);
        }
    }

    #[test]
    fn offline_connectivity_matches_naive() {
        let mut r = Rng(1234);
        let n = 12;
        let mut ops = Vec::new();
        let mut alive: Vec<(usize, usize)> = Vec::new();
        let mut want = Vec::new();
        for _ in 0..400 {
            match r.below(3) {
                0 => {
                    let (a, b) = (r.below(n), r.below(n));
                    ops.push(Op::Add(a, b));
                    alive.push((a, b));
                }
                1 if !alive.is_empty() => {
                    let (a, b) = alive.swap_remove(r.below(alive.len()));
                    ops.push(Op::Remove(b, a));
                }
                _ => {
                    ops.push(Op::Count);
                    let mut l = naive_labels(n, &alive);
                    l.sort();
                    l.dedup();
                    want.push(l.len());
                }
            }
        }
        assert_eq!(offline_connectivity(n, &ops), want);
    }
}
