//! 스큐 힙(skew heap, Sleator–Tarjan 1986).
//! 레프티스트 힙에서 rank를 버리고, 병합 경로의 모든 노드에서
//! 무조건 두 자식을 바꾼다. 상각 O(log n).

use crate::{Meld, MinQueue};

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    key: T,
    left: Link<T>,
    right: Link<T>,
}

/// 하향식 반복 병합. 한 번의 병합 경로가 O(n)일 수 있으므로
/// 재귀 대신 경로를 벡터에 모은 뒤 아래에서 위로 다시 엮는다.
fn merge<T: Ord>(a: Link<T>, b: Link<T>) -> Link<T> {
    let mut path: Vec<Box<Node<T>>> = Vec::new();
    let (mut a, mut b) = (a, b);
    let tail = loop {
        match (a, b) {
            (None, rest) | (rest, None) => break rest,
            (Some(x), Some(y)) => {
                let (mut s, o) =
                    if y.key < x.key { (y, x) } else { (x, y) };
                a = s.right.take();
                b = Some(o);
                path.push(s);
            }
        }
    };
    // 재귀판: s.right = merge(s.right, o); swap(s.left, s.right)
    // 즉 새 left = 병합 결과, 새 right = 옛 left.
    let mut acc = tail;
    while let Some(mut s) = path.pop() {
        s.right = s.left.take();
        s.left = acc;
        acc = Some(s);
    }
    acc
}

/// 스큐 최소 힙. 연산당 상각 O(log n), 최악 O(n).
pub struct SkewHeap<T: Ord> {
    root: Link<T>,
    len: usize,
}

impl<T: Ord> Default for SkewHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> SkewHeap<T> {
    /// 빈 힙.
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }
}

impl<T: Ord> MinQueue<T> for SkewHeap<T> {
    fn push(&mut self, x: T) {
        let node = Box::new(Node {
            key: x,
            left: None,
            right: None,
        });
        self.root = merge(self.root.take(), Some(node));
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        let mut r = self.root.take()?;
        self.root = merge(r.left.take(), r.right.take());
        self.len -= 1;
        Some(r.key)
    }

    fn peek(&self) -> Option<&T> {
        self.root.as_ref().map(|n| &n.key)
    }

    fn len(&self) -> usize {
        self.len
    }
}

impl<T: Ord> Meld<T> for SkewHeap<T> {
    fn meld(&mut self, mut other: Self) {
        self.root = merge(self.root.take(), other.root.take());
        self.len += std::mem::take(&mut other.len);
    }
}

impl<T: Ord> Drop for SkewHeap<T> {
    fn drop(&mut self) {
        let mut stack: Vec<Box<Node<T>>> =
            self.root.take().into_iter().collect();
        while let Some(mut n) = stack.pop() {
            stack.extend(n.left.take());
            stack.extend(n.right.take());
        }
    }
}
