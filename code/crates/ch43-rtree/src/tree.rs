//! R*-트리: 삽입(R* ChooseSubtree + R* 분할), 삭제(재삽입),
//! 범위 질의, 최근접 이웃(최우선 탐색).

use crate::rect::Rect;
use crate::split::{mbr, rstar_split};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub(crate) enum Node<T> {
    Leaf(Vec<(Rect, T)>),
    Inner(Vec<(Rect, Box<Node<T>>)>),
}

impl<T> Node<T> {
    fn len(&self) -> usize {
        match self {
            Node::Leaf(v) => v.len(),
            Node::Inner(v) => v.len(),
        }
    }
    pub(crate) fn rect(&self) -> Rect {
        match self {
            Node::Leaf(v) => mbr(v, &|e: &(Rect, T)| e.0),
            Node::Inner(v) => mbr(v, &|e: &(Rect, Box<Node<T>>)| e.0),
        }
    }
    fn drain_into(self, out: &mut Vec<(Rect, T)>) {
        match self {
            Node::Leaf(v) => out.extend(v),
            Node::Inner(v) => {
                for (_, c) in v {
                    c.drain_into(out);
                }
            }
        }
    }
}

/// 노드 하나에 자식이 `min..=max` 개 들어가는 R*-트리.
pub struct RTree<T> {
    pub(crate) root: Node<T>,
    pub(crate) max: usize,
    pub(crate) min: usize,
    pub(crate) len: usize,
}

impl<T> Default for RTree<T> {
    fn default() -> Self {
        Self::new(16)
    }
}

impl<T> RTree<T> {
    /// 최대 팬아웃 `max`(>= 4). 최소 채움은 R* 권장값 40%.
    pub fn new(max: usize) -> Self {
        assert!(max >= 4);
        let min = (max * 2 / 5).max(2);
        RTree {
            root: Node::Leaf(Vec::new()),
            max,
            min,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 트리 높이(잎만 있으면 1).
    pub fn height(&self) -> usize {
        let mut h = 1;
        let mut n = &self.root;
        while let Node::Inner(v) = n {
            h += 1;
            n = &v[0].1;
        }
        h
    }

    /// 삽입. 평균 O(log n), 분할 비용 O(M log M).
    pub fn insert(&mut self, r: Rect, val: T) {
        self.len += 1;
        let (max, min) = (self.max, self.min);
        if let Some(sib) = insert_rec(&mut self.root, r, val, max, min) {
            let old =
                std::mem::replace(&mut self.root, Node::Leaf(Vec::new()));
            let a = old.rect();
            let b = sib.rect();
            self.root =
                Node::Inner(vec![(a, Box::new(old)), (b, Box::new(sib))]);
        }
    }

    /// `q` 와 겹치는 항목을 모두 찾는다. O(log n + k) 기대
    /// (최악은 겹침 때문에 O(n)).
    pub fn search(&self, q: &Rect) -> Vec<&T> {
        let mut out = Vec::new();
        let mut stack = vec![&self.root];
        while let Some(n) = stack.pop() {
            match n {
                Node::Leaf(v) => {
                    for (r, t) in v {
                        if r.intersects(q) {
                            out.push(t);
                        }
                    }
                }
                Node::Inner(v) => {
                    for (r, c) in v {
                        if r.intersects(q) {
                            stack.push(c);
                        }
                    }
                }
            }
        }
        out
    }

    /// 점 `p` 에서 가까운 `k` 개(거리 제곱과 함께).
    /// Hjaltason–Samet 최우선(best-first) 탐색.
    pub fn nearest(&self, p: [f64; 2], k: usize) -> Vec<(f64, &T)> {
        let mut heap = BinaryHeap::new();
        let mut out = Vec::new();
        heap.push(Item {
            d: 0.0,
            e: Elem::Node(&self.root),
        });
        while let Some(Item { d, e }) = heap.pop() {
            if out.len() == k {
                break;
            }
            match e {
                Elem::Val(t) => out.push((d, t)),
                Elem::Node(Node::Leaf(v)) => {
                    for (r, t) in v {
                        let d = r.min_dist2(p);
                        heap.push(Item { d, e: Elem::Val(t) });
                    }
                }
                Elem::Node(Node::Inner(v)) => {
                    for (r, c) in v {
                        let d = r.min_dist2(p);
                        heap.push(Item {
                            d,
                            e: Elem::Node(c),
                        });
                    }
                }
            }
        }
        out
    }

    /// 사각형이 `r` 이고 `pred` 를 만족하는 항목 하나를 지운다.
    /// 모자란 노드는 해체해 항목을 다시 넣는다(condense tree).
    pub fn remove(
        &mut self,
        r: &Rect,
        pred: impl Fn(&T) -> bool,
    ) -> Option<T> {
        let mut orphans = Vec::new();
        let got =
            remove_rec(&mut self.root, r, &pred, self.min, &mut orphans)?;
        self.len -= 1;
        // 뿌리 줄이기: 자식이 하나뿐인 내부 노드는 그 자식으로.
        loop {
            match &mut self.root {
                Node::Inner(v) if v.len() == 1 => {
                    let (_, c) = v.pop().unwrap();
                    self.root = *c;
                }
                Node::Inner(v) if v.is_empty() => {
                    self.root = Node::Leaf(Vec::new());
                }
                _ => break,
            }
        }
        self.len -= orphans.len();
        for (r, t) in orphans {
            self.insert(r, t);
        }
        Some(got)
    }
}

fn insert_rec<T>(
    n: &mut Node<T>,
    r: Rect,
    val: T,
    max: usize,
    min: usize,
) -> Option<Node<T>> {
    match n {
        Node::Leaf(v) => {
            v.push((r, val));
            if v.len() <= max {
                return None;
            }
            let all = std::mem::take(v);
            let (a, b) = rstar_split(all, min, |e| e.0);
            *v = a;
            Some(Node::Leaf(b))
        }
        Node::Inner(v) => {
            let i = choose_subtree(v, &r);
            let split = insert_rec(&mut v[i].1, r, val, max, min);
            v[i].0 = v[i].1.rect();
            if let Some(sib) = split {
                v.push((sib.rect(), Box::new(sib)));
            }
            if v.len() <= max {
                return None;
            }
            let all = std::mem::take(v);
            let (a, b) = rstar_split(all, min, |e| e.0);
            *v = a;
            Some(Node::Inner(b))
        }
    }
}

/// R* ChooseSubtree: 자식이 잎이면 겹침 증가 최소, 아니면 넓이
/// 증가 최소. 동률은 넓이 증가, 다음 넓이로 깬다.
fn choose_subtree<T>(v: &[(Rect, Box<Node<T>>)], r: &Rect) -> usize {
    let leaf_children = matches!(*v[0].1, Node::Leaf(_));
    let mut best = 0;
    let mut key = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    for (i, (ri, _)) in v.iter().enumerate() {
        let grown = ri.union(r);
        let ov = if leaf_children {
            let mut d = 0.0;
            for (j, (rj, _)) in v.iter().enumerate() {
                if i != j {
                    d += grown.overlap(rj) - ri.overlap(rj);
                }
            }
            d
        } else {
            0.0
        };
        let k = (ov, ri.enlargement(r), ri.area());
        if k < key {
            key = k;
            best = i;
        }
    }
    best
}

fn remove_rec<T>(
    n: &mut Node<T>,
    r: &Rect,
    pred: &impl Fn(&T) -> bool,
    min: usize,
    orphans: &mut Vec<(Rect, T)>,
) -> Option<T> {
    match n {
        Node::Leaf(v) => {
            let i = v.iter().position(|(q, t)| q == r && pred(t))?;
            Some(v.swap_remove(i).1)
        }
        Node::Inner(v) => {
            for i in 0..v.len() {
                if !v[i].0.contains(r) {
                    continue;
                }
                if let Some(t) =
                    remove_rec(&mut v[i].1, r, pred, min, orphans)
                {
                    if v[i].1.len() < min {
                        let (_, c) = v.swap_remove(i);
                        c.drain_into(orphans);
                    } else {
                        v[i].0 = v[i].1.rect();
                    }
                    return Some(t);
                }
            }
            None
        }
    }
}

enum Elem<'a, T> {
    Node(&'a Node<T>),
    Val(&'a T),
}

struct Item<'a, T> {
    d: f64,
    e: Elem<'a, T>,
}

impl<T> PartialEq for Item<'_, T> {
    fn eq(&self, o: &Self) -> bool {
        self.d == o.d
    }
}
impl<T> Eq for Item<'_, T> {}
impl<T> PartialOrd for Item<'_, T> {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl<T> Ord for Item<'_, T> {
    // BinaryHeap 은 최대 힙이므로 거리를 뒤집어 최소 힙으로 쓴다.
    fn cmp(&self, o: &Self) -> Ordering {
        o.d.total_cmp(&self.d)
    }
}
