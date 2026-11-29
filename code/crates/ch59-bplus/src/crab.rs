//! 래치 크래빙(latch crabbing). 뿌리에서 잎으로 내려가며 자식 래치를
//! 잡은 *뒤에* 부모 래치를 놓는다. 자식이 "안전"하면(이번 연산으로
//! 분할·병합이 일어나지 않으면) 그 위 조상 래치를 모두 놓아도 된다.
use crate::bptree::{BPlusTree, Node};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Read,
    Insert,
    Delete,
}

/// 한 연산의 래치 기록.
#[derive(Debug, Default, PartialEq)]
pub struct Trace {
    /// 잎에 도착했을 때 쥐고 있는 래치(뿌리 쪽부터).
    pub held_at_leaf: Vec<usize>,
    /// 동시에 쥔 래치의 최대 수.
    pub max_held: usize,
}

impl<K: Ord + Clone, V> BPlusTree<K, V> {
    /// 노드가 연산 `op`에 대해 안전한가.
    pub fn is_safe(&self, n: usize, op: Op) -> bool {
        let len = self.nodes[n].len();
        match op {
            Op::Read => true,
            Op::Insert => len < self.max,
            // 뿌리는 키가 하나 남으면 안전하지 않다(높이가 준다).
            Op::Delete if n == self.root => len > 1,
            Op::Delete => len > self.max / 2,
        }
    }

    /// 비관적 크래빙을 흉내 낸다. 실제 래치는 잡지 않는다.
    pub fn crab(&self, k: &K, op: Op) -> Trace {
        let mut held = vec![self.root];
        let mut max_held = 1;
        let mut n = self.root;
        while let Node::Inner { keys, kids } = &self.nodes[n] {
            let c = kids[Self::child_pos(keys, k)];
            held.push(c); // 자식을 먼저 잡고
            max_held = max_held.max(held.len());
            if self.is_safe(c, op) {
                held.drain(..held.len() - 1); // 조상을 놓는다
            }
            n = c;
        }
        Trace {
            held_at_leaf: held,
            max_held,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_holds_two_at_most() {
        let mut t = BPlusTree::new(4);
        for i in 0..500 {
            t.insert(i, ());
        }
        let tr = t.crab(&123, Op::Read);
        assert_eq!(tr.held_at_leaf.len(), 1);
        assert!(tr.max_held <= 2);
    }

    #[test]
    fn full_path_keeps_ancestors() {
        // max 3, 키 순서대로 넣으면 오른쪽 경로 노드들이 꽉 찬다.
        let mut t = BPlusTree::new(3);
        for i in 0..40 {
            t.insert(i, ());
        }
        let leaf = t.find_leaf(&1000);
        let tr = t.crab(&1000, Op::Insert);
        assert_eq!(*tr.held_at_leaf.last().unwrap(), leaf);
        // 잡힌 래치는 분할이 번질 수 있는 구간과 정확히 같다.
        let unsafe_tail = tr.held_at_leaf[1..]
            .iter()
            .all(|&n| !t.is_safe(n, Op::Insert));
        assert!(unsafe_tail);
        // 낙관적 탐색이 실패하는 경우: 잎이 꽉 찼다.
        assert!(!t.is_safe(leaf, Op::Insert) || tr.held_at_leaf.len() == 1);
    }

    #[test]
    fn insert_then_real_split_within_held() {
        let mut t = BPlusTree::new(4);
        for i in (0..300).step_by(3) {
            t.insert(i, ());
        }
        for k in 0..300 {
            let tr = t.crab(&k, Op::Insert);
            let before: Vec<usize> = tr.held_at_leaf.clone();
            let h = t.height();
            let snap: Vec<usize> =
                before.iter().map(|&n| t.nodes[n].len()).collect();
            t.insert(k, ());
            // 쥔 래치 위쪽(놓은 조상)은 바뀌지 않아야 한다: 높이가
            // 늘었다면 뿌리 래치를 쥐고 있었어야 한다.
            if t.height() > h {
                assert_eq!(before[0], tr.held_at_leaf[0]);
                assert_eq!(snap.len(), h);
            }
        }
        t.check();
    }
}
