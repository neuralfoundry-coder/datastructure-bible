//! 이항 힙(binomial heap, Vuillemin 1978).
//! 차수 k인 이항 트리 B_k는 노드 2^k개. 힙은 차수가 서로 다른
//! 이항 트리들의 모음이고, 차수 집합은 n의 이진 표현과 같다.

struct Node<T> {
    key: T,
    /// children[i]는 차수 i인 이항 트리다.
    children: Vec<Box<Node<T>>>,
}

/// 같은 차수 두 트리를 하나의 더 높은 차수 트리로 잇는다. O(1).
fn link<T: Ord>(mut a: Box<Node<T>>, mut b: Box<Node<T>>) -> Box<Node<T>> {
    debug_assert_eq!(a.children.len(), b.children.len());
    if b.key < a.key {
        std::mem::swap(&mut a, &mut b);
    }
    a.children.push(b);
    a
}

/// 이항 최소 힙.
///
/// - push: 상각 O(1), 최악 O(log n)
/// - pop, peek, meld: O(log n)
pub struct BinomialHeap<T: Ord> {
    /// trees[k]는 차수 k인 트리(있으면). 이진수의 k번째 비트와 같다.
    trees: Vec<Option<Box<Node<T>>>>,
    len: usize,
}

impl<T: Ord> Default for BinomialHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> BinomialHeap<T> {
    /// 빈 힙.
    pub fn new() -> Self {
        Self {
            trees: Vec::new(),
            len: 0,
        }
    }

    /// 원소 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 트리 하나를 "더한다". 이진 덧셈의 올림(carry)과 똑같다.
    fn add_tree(&mut self, mut t: Box<Node<T>>) {
        let mut k = t.children.len();
        loop {
            if k >= self.trees.len() {
                self.trees.resize_with(k + 1, || None);
            }
            match self.trees[k].take() {
                None => {
                    self.trees[k] = Some(t);
                    return;
                }
                Some(u) => {
                    t = link(t, u);
                    k += 1;
                }
            }
        }
    }

    /// 원소를 넣는다: 차수 0 트리를 더하는 것은 이진 카운터 +1.
    pub fn push(&mut self, x: T) {
        let n = Box::new(Node {
            key: x,
            children: Vec::new(),
        });
        self.add_tree(n);
        self.len += 1;
    }

    fn min_index(&self) -> Option<usize> {
        let mut best: Option<usize> = None;
        for (i, t) in self.trees.iter().enumerate() {
            if let Some(t) = t {
                match best {
                    Some(b)
                        if self.trees[b].as_ref().unwrap().key <= t.key => {
                    }
                    _ => best = Some(i),
                }
            }
        }
        best
    }

    /// 최솟값을 본다. 뿌리 O(log n)개를 훑는다.
    pub fn peek(&self) -> Option<&T> {
        self.min_index()
            .map(|i| &self.trees[i].as_ref().unwrap().key)
    }

    /// 최솟값을 꺼낸다. 뿌리의 자식들은 그 자체로 이항 힙이다.
    pub fn pop(&mut self) -> Option<T> {
        let i = self.min_index()?;
        let root = self.trees[i].take().unwrap();
        while matches!(self.trees.last(), Some(None)) {
            self.trees.pop();
        }
        let Node { key, children } = *root;
        for c in children {
            self.add_tree(c);
        }
        self.len -= 1;
        Some(key)
    }

    /// 두 힙을 합친다. 두 이진수의 덧셈.
    pub fn meld(&mut self, other: Self) {
        self.len += other.len;
        for t in other.trees.into_iter().flatten() {
            self.add_tree(t);
        }
    }

    /// 현재 트리들의 차수 목록(작은 차수부터). n의 이진 표현과 같다.
    pub fn orders(&self) -> Vec<usize> {
        (0..self.trees.len())
            .filter(|&k| self.trees[k].is_some())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    #[test]
    fn orders_match_binary() {
        let mut h = BinomialHeap::new();
        for n in 1..=100u32 {
            h.push(n);
            let bits: Vec<usize> =
                (0..32).filter(|b| n >> b & 1 == 1).collect();
            assert_eq!(h.orders(), bits);
        }
    }

    #[test]
    fn random_against_std() {
        let mut rng = Rng(42);
        let mut hs: Vec<BinomialHeap<u32>> =
            (0..4).map(|_| BinomialHeap::new()).collect();
        let mut ss: Vec<BinaryHeap<Reverse<u32>>> =
            (0..4).map(|_| BinaryHeap::new()).collect();
        for _ in 0..30_000 {
            let i = (rng.next() % 4) as usize;
            match rng.next() % 6 {
                0..=2 => {
                    let x = (rng.next() % 1000) as u32;
                    hs[i].push(x);
                    ss[i].push(Reverse(x));
                }
                3 | 4 => {
                    assert_eq!(hs[i].pop(), ss[i].pop().map(|r| r.0))
                }
                _ => {
                    let j = (rng.next() % 4) as usize;
                    if i != j {
                        let h = std::mem::take(&mut hs[j]);
                        hs[i].meld(h);
                        let s = std::mem::take(&mut ss[j]);
                        ss[i].extend(s);
                    }
                }
            }
            assert_eq!(hs[i].len(), ss[i].len());
            assert_eq!(hs[i].peek(), ss[i].peek().map(|r| &r.0));
        }
    }
}
