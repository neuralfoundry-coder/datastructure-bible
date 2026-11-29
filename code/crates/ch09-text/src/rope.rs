//! 로프(rope): 짧은 문자열 잎을 이진 트리로 엮은 문자열.
//! 각 내부 노드는 왼쪽 부분 트리의 바이트 길이(weight)를 안다.
use crate::TextBuffer;
use std::rc::Rc;

const LEAF_MAX: usize = 64;

/// 불변 노드. `Rc`로 공유해 편집 전 판본을 값싸게 보존한다.
enum Node {
    Leaf(String),
    Concat {
        left: Rc<Node>,
        right: Rc<Node>,
        weight: usize,
        len: usize,
        depth: usize,
    },
}

fn len(n: &Node) -> usize {
    match n {
        Node::Leaf(s) => s.len(),
        Node::Concat { len, .. } => *len,
    }
}

fn depth(n: &Node) -> usize {
    match n {
        Node::Leaf(_) => 0,
        Node::Concat { depth, .. } => *depth,
    }
}

fn concat(a: Rc<Node>, b: Rc<Node>) -> Rc<Node> {
    if len(&a) == 0 {
        return b;
    }
    if len(&b) == 0 {
        return a;
    }
    // 작은 잎끼리는 합쳐 잎 수를 줄인다.
    if let (Node::Leaf(x), Node::Leaf(y)) = (&*a, &*b) {
        if x.len() + y.len() <= LEAF_MAX {
            return Rc::new(Node::Leaf(format!("{x}{y}")));
        }
    }
    Rc::new(Node::Concat {
        weight: len(&a),
        len: len(&a) + len(&b),
        depth: 1 + depth(&a).max(depth(&b)),
        left: a,
        right: b,
    })
}

/// `at`에서 둘로 쪼갠다. 깊이 h에 대해 O(h + LEAF_MAX).
fn split(n: &Rc<Node>, at: usize) -> (Rc<Node>, Rc<Node>) {
    match &**n {
        Node::Leaf(s) => (
            Rc::new(Node::Leaf(s[..at].to_string())),
            Rc::new(Node::Leaf(s[at..].to_string())),
        ),
        Node::Concat {
            left,
            right,
            weight,
            ..
        } => {
            if at < *weight {
                let (a, b) = split(left, at);
                (a, concat(b, Rc::clone(right)))
            } else {
                let (a, b) = split(right, at - weight);
                (concat(Rc::clone(left), a), b)
            }
        }
    }
}

fn collect_leaves(n: &Rc<Node>, out: &mut Vec<Rc<Node>>) {
    match &**n {
        Node::Leaf(_) => out.push(Rc::clone(n)),
        Node::Concat { left, right, .. } => {
            collect_leaves(left, out);
            collect_leaves(right, out);
        }
    }
}

fn build(leaves: &[Rc<Node>]) -> Rc<Node> {
    match leaves.len() {
        0 => Rc::new(Node::Leaf(String::new())),
        1 => Rc::clone(&leaves[0]),
        n => concat(build(&leaves[..n / 2]), build(&leaves[n / 2..])),
    }
}

/// 영속(persistent) 로프. `clone`은 O(1)이고 옛 판본을 지킨다.
#[derive(Clone)]
pub struct Rope {
    root: Rc<Node>,
}

impl Rope {
    /// 문자열로 만든다. 잎을 균형 있게 쌓는다. O(n).
    pub fn from_str(s: &str) -> Self {
        let mut leaves = Vec::new();
        let mut i = 0;
        while i < s.len() {
            let mut j = (i + LEAF_MAX).min(s.len());
            while !s.is_char_boundary(j) {
                j -= 1;
            }
            leaves.push(Rc::new(Node::Leaf(s[i..j].to_string())));
            i = j;
        }
        Rope {
            root: build(&leaves),
        }
    }

    /// 트리 깊이.
    pub fn depth(&self) -> usize {
        depth(&self.root)
    }

    /// 바이트 위치의 바이트. O(h).
    pub fn byte_at(&self, mut i: usize) -> Option<u8> {
        let mut n = &self.root;
        loop {
            match &**n {
                Node::Leaf(s) => return s.as_bytes().get(i).copied(),
                Node::Concat {
                    left,
                    right,
                    weight,
                    ..
                } => {
                    if i < *weight {
                        n = left;
                    } else {
                        i -= weight;
                        n = right;
                    }
                }
            }
        }
    }

    /// 깊이가 너무 커지면 잎을 모아 다시 균형 있게 쌓는다. O(n/L).
    fn rebalance_if_needed(&mut self) {
        let leaves_est = len(&self.root) / (LEAF_MAX / 2) + 2;
        let limit = 2 * (usize::BITS - leaves_est.leading_zeros()) + 8;
        if self.depth() > limit as usize {
            let mut v = Vec::new();
            collect_leaves(&self.root, &mut v);
            self.root = build(&v);
        }
    }
}

impl TextBuffer for Rope {
    /// split 두 번과 concat 두 번. 균형일 때 O(log n).
    fn insert(&mut self, at: usize, s: &str) {
        let (a, b) = split(&self.root, at);
        let mid = Rope::from_str(s).root;
        self.root = concat(concat(a, mid), b);
        self.rebalance_if_needed();
    }

    fn delete(&mut self, from: usize, to: usize) {
        let (a, rest) = split(&self.root, from);
        let (_, c) = split(&rest, to - from);
        self.root = concat(a, c);
        self.rebalance_if_needed();
    }

    fn text(&self) -> String {
        let mut v = Vec::new();
        collect_leaves(&self.root, &mut v);
        let mut s = String::with_capacity(len(&self.root));
        for l in v {
            if let Node::Leaf(x) = &*l {
                s.push_str(x);
            }
        }
        s
    }

    fn len(&self) -> usize {
        len(&self.root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistence() {
        let mut r = Rope::from_str("hello");
        let old = r.clone();
        r.insert(5, " world");
        assert_eq!(old.text(), "hello");
        assert_eq!(r.text(), "hello world");
        assert_eq!(r.byte_at(6), Some(b'w'));
        assert_eq!(r.byte_at(11), None);
    }

    #[test]
    fn depth_stays_logarithmic() {
        let mut r = Rope::from_str("");
        for i in 0..20_000 {
            r.insert(r.len(), if i % 2 == 0 { "ab" } else { "cd" });
        }
        assert_eq!(r.len(), 40_000);
        assert!(r.depth() < 40, "depth {}", r.depth());
    }

    #[test]
    fn fuzz() {
        crate::fuzz_against_string(Rope::from_str(""), 4);
        let big = "가나다라마바사".repeat(50);
        let mut r = Rope::from_str(&big);
        r.delete(0, big.len());
        crate::fuzz_against_string(r, 5);
    }
}
