//! 레프티스트 힙(leftist heap, Crane 1972).
//! 불변식: 모든 노드에서 rank(왼쪽) >= rank(오른쪽).
//! rank = 오른쪽 척추(right spine)의 길이.

use crate::{Meld, MinQueue};

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    key: T,
    rank: usize,
    left: Link<T>,
    right: Link<T>,
}

fn rank<T>(l: &Link<T>) -> usize {
    l.as_ref().map_or(0, |n| n.rank)
}

/// 두 레프티스트 힙을 합친다. 오른쪽 척추만 따라 내려가므로
/// O(log n)이고, 재귀 깊이도 O(log n)이다.
fn merge<T: Ord>(a: Link<T>, b: Link<T>) -> Link<T> {
    match (a, b) {
        (None, b) => b,
        (a, None) => a,
        (Some(mut a), Some(mut b)) => {
            if b.key < a.key {
                std::mem::swap(&mut a, &mut b);
            }
            let r = a.right.take();
            a.right = merge(r, Some(b));
            // 왼쪽이 더 "짧으면" 두 자식을 바꿔 불변식을 회복한다.
            if rank(&a.left) < rank(&a.right) {
                std::mem::swap(&mut a.left, &mut a.right);
            }
            a.rank = rank(&a.right) + 1;
            Some(a)
        }
    }
}

/// 레프티스트 최소 힙. push, pop, meld 모두 최악 O(log n).
pub struct LeftistHeap<T: Ord> {
    root: Link<T>,
    len: usize,
}

impl<T: Ord> Default for LeftistHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> LeftistHeap<T> {
    /// 빈 힙.
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }
}

impl<T: Ord> MinQueue<T> for LeftistHeap<T> {
    fn push(&mut self, x: T) {
        let node = Box::new(Node {
            key: x,
            rank: 1,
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

impl<T: Ord> Meld<T> for LeftistHeap<T> {
    fn meld(&mut self, mut other: Self) {
        self.root = merge(self.root.take(), other.root.take());
        self.len += std::mem::take(&mut other.len);
    }
}

impl<T: Ord> Drop for LeftistHeap<T> {
    /// 왼쪽 경로는 O(n)까지 길어질 수 있으므로 반복문으로 해제한다.
    fn drop(&mut self) {
        let mut stack: Vec<Box<Node<T>>> =
            self.root.take().into_iter().collect();
        while let Some(mut n) = stack.pop() {
            stack.extend(n.left.take());
            stack.extend(n.right.take());
        }
    }
}
