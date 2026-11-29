//! 페어링 힙(pairing heap, Fredman·Sedgewick·Sleator·Tarjan 1986).
//! 다진 트리 하나. 병합은 뿌리 비교 한 번, 최솟값 삭제는
//! 자식들을 "둘씩 짝짓기(two-pass pairing)"로 다시 합친다.

use crate::{Meld, MinQueue};

struct Node<T> {
    key: T,
    children: Vec<Box<Node<T>>>,
}

/// 두 트리를 잇는다: 뿌리가 큰 쪽이 작은 쪽의 자식이 된다. O(1).
fn link<T: Ord>(mut a: Box<Node<T>>, mut b: Box<Node<T>>) -> Box<Node<T>> {
    if b.key < a.key {
        std::mem::swap(&mut a, &mut b);
    }
    a.children.push(b);
    a
}

/// 두 단계 짝짓기. 1단계: 왼쪽부터 둘씩 잇는다.
/// 2단계: 오른쪽 끝에서부터 하나로 누적한다.
fn two_pass<T: Ord>(kids: Vec<Box<Node<T>>>) -> Option<Box<Node<T>>> {
    let mut pairs = Vec::with_capacity(kids.len() / 2 + 1);
    let mut it = kids.into_iter();
    while let Some(a) = it.next() {
        match it.next() {
            Some(b) => pairs.push(link(a, b)),
            None => pairs.push(a),
        }
    }
    let mut acc = pairs.pop()?;
    while let Some(t) = pairs.pop() {
        acc = link(t, acc);
    }
    Some(acc)
}

/// 페어링 최소 힙.
///
/// - push, meld, peek: 최악 O(1)
/// - pop: 상각 O(log n)
pub struct PairingHeap<T: Ord> {
    root: Option<Box<Node<T>>>,
    len: usize,
}

impl<T: Ord> Default for PairingHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> PairingHeap<T> {
    /// 빈 힙.
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    fn meld_root(&mut self, t: Box<Node<T>>) {
        self.root = Some(match self.root.take() {
            None => t,
            Some(r) => link(r, t),
        });
    }
}

impl<T: Ord> MinQueue<T> for PairingHeap<T> {
    fn push(&mut self, x: T) {
        let n = Box::new(Node {
            key: x,
            children: Vec::new(),
        });
        self.meld_root(n);
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        let r = self.root.take()?;
        let Node { key, children } = *r;
        self.root = two_pass(children);
        self.len -= 1;
        Some(key)
    }

    fn peek(&self) -> Option<&T> {
        self.root.as_ref().map(|n| &n.key)
    }

    fn len(&self) -> usize {
        self.len
    }
}

impl<T: Ord> Meld<T> for PairingHeap<T> {
    fn meld(&mut self, mut other: Self) {
        if let Some(t) = other.root.take() {
            self.meld_root(t);
        }
        self.len += std::mem::take(&mut other.len);
    }
}

impl<T: Ord> Drop for PairingHeap<T> {
    /// 트리 깊이가 O(n)일 수 있으므로 반복문으로 해제한다.
    fn drop(&mut self) {
        let mut stack: Vec<Box<Node<T>>> =
            self.root.take().into_iter().collect();
        while let Some(mut n) = stack.pop() {
            stack.append(&mut n.children);
        }
    }
}
