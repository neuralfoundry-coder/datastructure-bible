//! 아레나(Vec)에 저장한 이진 트리와 네 가지 순회.
//!
//! 노드를 `Vec`에 모아 두고 인덱스로 가리키면 소유권 문제 없이
//! Morris 순회처럼 포인터를 잠시 바꾸는 알고리즘도 안전하게 쓴다.

#[derive(Debug, Clone)]
pub struct BNode<T> {
    pub val: T,
    pub left: Option<usize>,
    pub right: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct BinaryTree<T> {
    pub nodes: Vec<BNode<T>>,
    pub root: Option<usize>,
}

impl<T> BinaryTree<T> {
    pub fn new() -> Self {
        BinaryTree {
            nodes: Vec::new(),
            root: None,
        }
    }

    /// 새 노드를 아레나에 넣고 번호를 돌려준다. O(1) 분할상환.
    pub fn add(&mut self, val: T) -> usize {
        self.nodes.push(BNode {
            val,
            left: None,
            right: None,
        });
        self.nodes.len() - 1
    }

    /// 재귀 중위 순회(기준 구현). 깊이 h에 대해 스택 O(h).
    pub fn inorder_rec(&self) -> Vec<usize> {
        fn go<T>(
            t: &BinaryTree<T>,
            v: Option<usize>,
            out: &mut Vec<usize>,
        ) {
            if let Some(v) = v {
                go(t, t.nodes[v].left, out);
                out.push(v);
                go(t, t.nodes[v].right, out);
            }
        }
        let mut out = Vec::new();
        go(self, self.root, &mut out);
        out
    }

    /// 반복 전위 순회. 시간 O(n), 추가 공간 O(h).
    pub fn preorder(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack: Vec<usize> = self.root.into_iter().collect();
        while let Some(v) = stack.pop() {
            out.push(v);
            let nd = &self.nodes[v];
            stack.extend(nd.right);
            stack.extend(nd.left);
        }
        out
    }

    /// 반복 중위 순회: 왼쪽 끝까지 내려가며 쌓는다. O(n), 공간 O(h).
    pub fn inorder(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = Vec::new();
        let mut cur = self.root;
        while cur.is_some() || !stack.is_empty() {
            while let Some(v) = cur {
                stack.push(v);
                cur = self.nodes[v].left;
            }
            let v = stack.pop().unwrap();
            out.push(v);
            cur = self.nodes[v].right;
        }
        out
    }

    /// 반복 후위 순회: 직전에 낸 노드를 기억한다. O(n), 공간 O(h).
    pub fn postorder(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = Vec::new();
        let mut cur = self.root;
        let mut last: Option<usize> = None;
        while cur.is_some() || !stack.is_empty() {
            while let Some(v) = cur {
                stack.push(v);
                cur = self.nodes[v].left;
            }
            let top = *stack.last().unwrap();
            let r = self.nodes[top].right;
            if r.is_some() && r != last {
                cur = r; // 오른쪽 부분트리를 아직 안 봤다.
            } else {
                out.push(top);
                last = Some(top);
                stack.pop();
            }
        }
        out
    }

    /// Morris 중위 순회: 추가 공간 O(1), 시간 O(n).
    /// 각 노드의 중위 선행자 오른쪽 포인터를 잠시 자기에게 걸었다가
    /// 두 번째 방문 때 되돌린다. 끝나면 트리는 원래 모양이다.
    pub fn morris_inorder(&mut self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut cur = self.root;
        while let Some(v) = cur {
            match self.nodes[v].left {
                None => {
                    out.push(v);
                    cur = self.nodes[v].right;
                }
                Some(l) => {
                    // 왼쪽 부분트리의 가장 오른쪽 노드(선행자)를 찾는다.
                    let mut p = l;
                    while let Some(r) = self.nodes[p].right {
                        if r == v {
                            break;
                        }
                        p = r;
                    }
                    if self.nodes[p].right.is_none() {
                        self.nodes[p].right = Some(v); // 실 걸기
                        cur = Some(l);
                    } else {
                        self.nodes[p].right = None; // 실 풀기
                        out.push(v);
                        cur = self.nodes[v].right;
                    }
                }
            }
        }
        out
    }

    /// 높이: 빈 트리 -1, 노드 하나 0. 레벨 단위로 세어 O(n).
    pub fn height(&self) -> isize {
        let mut level: Vec<usize> = self.root.into_iter().collect();
        let mut h = -1;
        while !level.is_empty() {
            h += 1;
            level = level
                .iter()
                .flat_map(|&v| {
                    let nd = &self.nodes[v];
                    nd.left.into_iter().chain(nd.right)
                })
                .collect();
        }
        h
    }
}

/// 전위·중위 순회 결과(값이 서로 다름)로 트리를 복원한다. O(n).
pub fn from_pre_in<T: Clone + Eq + std::hash::Hash>(
    pre: &[T],
    ino: &[T],
) -> BinaryTree<T> {
    use std::collections::HashMap;
    let pos: HashMap<&T, usize> =
        ino.iter().enumerate().map(|(i, x)| (x, i)).collect();
    let mut t = BinaryTree::new();
    let mut next = 0;
    // (lo, hi): 중위 배열에서 이 부분트리가 차지하는 구간
    fn build<T: Clone + Eq + std::hash::Hash>(
        t: &mut BinaryTree<T>,
        pre: &[T],
        pos: &HashMap<&T, usize>,
        next: &mut usize,
        lo: usize,
        hi: usize,
    ) -> Option<usize> {
        if lo >= hi {
            return None;
        }
        let x = &pre[*next];
        *next += 1;
        let m = pos[x];
        let v = t.add(x.clone());
        let l = build(t, pre, pos, next, lo, m);
        let r = build(t, pre, pos, next, m + 1, hi);
        t.nodes[v].left = l;
        t.nodes[v].right = r;
        Some(v)
    }
    t.root = build(&mut t, pre, &pos, &mut next, 0, ino.len());
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    /// 무작위 이진 트리: 새 노드를 빈 자리 아무 곳에나 붙인다.
    fn random_tree(n: usize, rng: &mut XorShift) -> BinaryTree<u32> {
        let mut t = BinaryTree::new();
        if n == 0 {
            return t;
        }
        t.root = Some(t.add(0));
        for i in 1..n {
            let v = t.add(i as u32);
            let mut cur = 0;
            loop {
                let go_left = rng.next() & 1 == 0;
                let slot = if go_left {
                    &mut t.nodes[cur].left
                } else {
                    &mut t.nodes[cur].right
                };
                match *slot {
                    Some(c) => cur = c,
                    None => {
                        *slot = Some(v);
                        break;
                    }
                }
            }
        }
        t
    }

    fn rec_pre(t: &BinaryTree<u32>, v: Option<usize>, o: &mut Vec<usize>) {
        if let Some(v) = v {
            o.push(v);
            rec_pre(t, t.nodes[v].left, o);
            rec_pre(t, t.nodes[v].right, o);
        }
    }

    fn rec_post(t: &BinaryTree<u32>, v: Option<usize>, o: &mut Vec<usize>) {
        if let Some(v) = v {
            rec_post(t, t.nodes[v].left, o);
            rec_post(t, t.nodes[v].right, o);
            o.push(v);
        }
    }

    #[test]
    fn empty_tree() {
        let mut t: BinaryTree<u8> = BinaryTree::new();
        assert!(t.preorder().is_empty());
        assert!(t.inorder().is_empty());
        assert!(t.postorder().is_empty());
        assert!(t.morris_inorder().is_empty());
        assert_eq!(t.height(), -1);
    }

    #[test]
    fn random_traversals_agree() {
        let mut rng = XorShift(12345);
        for _ in 0..500 {
            let n = rng.below(80);
            let mut t = random_tree(n, &mut rng);
            let (mut pre, mut post) = (vec![], vec![]);
            rec_pre(&t, t.root, &mut pre);
            rec_post(&t, t.root, &mut post);
            let ino = t.inorder_rec();
            assert_eq!(t.preorder(), pre);
            assert_eq!(t.inorder(), ino);
            assert_eq!(t.postorder(), post);
            assert_eq!(t.morris_inorder(), ino);
            // Morris 이후에도 트리가 그대로인지 다시 확인
            assert_eq!(t.inorder(), ino);
            assert_eq!(t.preorder(), pre);
            // 복원 후 같은 순회를 내는지
            let pv: Vec<u32> =
                pre.iter().map(|&v| t.nodes[v].val).collect();
            let iv: Vec<u32> =
                ino.iter().map(|&v| t.nodes[v].val).collect();
            let r = from_pre_in(&pv, &iv);
            let rp: Vec<u32> =
                r.preorder().iter().map(|&v| r.nodes[v].val).collect();
            let rpost: Vec<u32> =
                r.postorder().iter().map(|&v| r.nodes[v].val).collect();
            let tpost: Vec<u32> =
                post.iter().map(|&v| t.nodes[v].val).collect();
            assert_eq!(rp, pv);
            assert_eq!(rpost, tpost);
            assert_eq!(r.height(), t.height());
        }
    }
}
