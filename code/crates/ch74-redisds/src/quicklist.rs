//! 퀵리스트(quicklist) 축소판.
//!
//! 레디스 리스트는 리스트팩 노드의 이중 연결 리스트다. 노드마다
//! 최대 `fill`개 항목을 담아, 연결 리스트의 포인터 비용과 큰
//! 연속 배열의 재배치 비용 사이에서 균형을 잡는다. 여기서는
//! 노드를 `VecDeque`에 담아 이중 연결을 흉내 낸다.
use crate::listpack::{Listpack, Value};
use std::collections::VecDeque;

/// 리스트팩 노드들의 덱.
#[derive(Debug)]
pub struct Quicklist {
    nodes: VecDeque<Listpack>,
    fill: usize,
    len: usize,
}

impl Quicklist {
    /// 노드당 최대 `fill`개를 담는 빈 리스트.
    pub fn new(fill: usize) -> Self {
        Quicklist {
            nodes: VecDeque::new(),
            fill: fill.max(1),
            len: 0,
        }
    }

    /// 전체 항목 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 노드 수.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// RPUSH. 마지막 노드가 차면 새 노드. O(fill).
    pub fn push_back(&mut self, v: Value) {
        if self.nodes.back().map_or(true, |n| n.len() >= self.fill) {
            self.nodes.push_back(Listpack::new());
        }
        self.nodes.back_mut().unwrap().push_back(v);
        self.len += 1;
    }

    /// LPUSH. 첫 노드가 차면 새 노드. O(fill).
    pub fn push_front(&mut self, v: Value) {
        if self.nodes.front().map_or(true, |n| n.len() >= self.fill) {
            self.nodes.push_front(Listpack::new());
        }
        self.nodes.front_mut().unwrap().insert(0, v);
        self.len += 1;
    }

    /// LPOP. 빈 노드는 떼어 낸다. O(fill).
    pub fn pop_front(&mut self) -> Option<Value> {
        let n = self.nodes.front_mut()?;
        let v = n.remove(0);
        if n.is_empty() {
            self.nodes.pop_front();
        }
        self.len -= 1;
        Some(v)
    }

    /// RPOP. O(fill).
    pub fn pop_back(&mut self) -> Option<Value> {
        let n = self.nodes.back_mut()?;
        let v = n.remove(n.len() - 1);
        if n.is_empty() {
            self.nodes.pop_back();
        }
        self.len -= 1;
        Some(v)
    }

    /// LINDEX. 노드 단위로 건너뛴 뒤 노드 안을 훑는다.
    /// O(노드 수 + fill).
    pub fn get(&self, mut idx: usize) -> Option<Value> {
        for n in &self.nodes {
            if idx < n.len() {
                return n.get(idx);
            }
            idx -= n.len();
        }
        None
    }

    /// LINSERT 흉내: `idx`에 끼운다. 노드가 넘치면 반으로 쪼갠다.
    pub fn insert(&mut self, mut idx: usize, v: Value) {
        assert!(idx <= self.len);
        if idx == self.len {
            return self.push_back(v);
        }
        let mut ni = 0;
        while idx >= self.nodes[ni].len() {
            idx -= self.nodes[ni].len();
            ni += 1;
        }
        self.nodes[ni].insert(idx, v);
        self.len += 1;
        if self.nodes[ni].len() > self.fill {
            let all = self.nodes[ni].iter();
            let half = all.len() / 2;
            let mut a = Listpack::new();
            let mut b = Listpack::new();
            for (i, x) in all.into_iter().enumerate() {
                if i < half {
                    a.push_back(x);
                } else {
                    b.push_back(x);
                }
            }
            self.nodes[ni] = a;
            self.nodes.insert(ni + 1, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_pops() {
        let mut q = Quicklist::new(4);
        assert_eq!(q.pop_front(), None);
        assert_eq!(q.pop_back(), None);
        assert_eq!(q.get(0), None);
    }

    #[test]
    fn nodes_split() {
        let mut q = Quicklist::new(4);
        for i in 0..10 {
            q.push_back(Value::Int(i));
        }
        assert_eq!(q.node_count(), 3);
        q.insert(1, Value::Int(99));
        assert_eq!(q.node_count(), 4);
        assert_eq!(q.get(1), Some(Value::Int(99)));
    }

    #[test]
    fn random_vs_vecdeque() {
        let mut r = Rng::new(32);
        let mut q = Quicklist::new(8);
        let mut d: VecDeque<Value> = VecDeque::new();
        for _ in 0..30_000 {
            let x = Value::Int(r.below(1000) as i64);
            match r.below(6) {
                0 => {
                    q.push_back(x.clone());
                    d.push_back(x);
                }
                1 => {
                    q.push_front(x.clone());
                    d.push_front(x);
                }
                2 => assert_eq!(q.pop_front(), d.pop_front()),
                3 => assert_eq!(q.pop_back(), d.pop_back()),
                4 => {
                    let i = r.below(d.len() as u64 + 1) as usize;
                    q.insert(i, x.clone());
                    d.insert(i, x);
                }
                _ => {
                    let i = r.below(d.len() as u64 + 1) as usize;
                    assert_eq!(q.get(i), d.get(i).cloned());
                }
            }
            assert_eq!(q.len(), d.len());
        }
    }
}
