//! 32갈래 트라이 영속 벡터. 색인 i의 5비트 조각이 경로가 된다.

use std::rc::Rc;

const BITS: u32 = 5;
const B: usize = 1 << BITS;
const MASK: usize = B - 1;

enum PNode<T> {
    Inner(Vec<Rc<PNode<T>>>),
    Leaf(Vec<T>),
}

/// 영속 벡터. get/set/push/pop 모두 O(log_32 n).
pub struct PVec<T> {
    root: Rc<PNode<T>>,
    shift: u32,
    len: usize,
}

impl<T> Clone for PVec<T> {
    fn clone(&self) -> Self {
        PVec {
            root: self.root.clone(),
            shift: self.shift,
            len: self.len,
        }
    }
}

impl<T: Clone> Default for PVec<T> {
    fn default() -> Self {
        PVec {
            root: Rc::new(PNode::Leaf(vec![])),
            shift: 0,
            len: 0,
        }
    }
}

impl<T: Clone> PVec<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 트리 높이(잎만 있으면 1).
    pub fn depth(&self) -> u32 {
        self.shift / BITS + 1
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        if i >= self.len {
            return None;
        }
        let mut node: &PNode<T> = &self.root;
        let mut shift = self.shift;
        loop {
            match node {
                PNode::Inner(kids) => {
                    node = &kids[(i >> shift) & MASK];
                    shift -= BITS;
                }
                PNode::Leaf(v) => return Some(&v[i & MASK]),
            }
        }
    }

    fn new_path(shift: u32, x: T) -> Rc<PNode<T>> {
        if shift == 0 {
            Rc::new(PNode::Leaf(vec![x]))
        } else {
            Rc::new(PNode::Inner(vec![Self::new_path(shift - BITS, x)]))
        }
    }

    fn push_rec(n: &PNode<T>, shift: u32, i: usize, x: T) -> Rc<PNode<T>> {
        match n {
            PNode::Leaf(v) => {
                let mut v = v.clone();
                v.push(x);
                Rc::new(PNode::Leaf(v))
            }
            PNode::Inner(kids) => {
                let idx = (i >> shift) & MASK;
                let mut kids = kids.clone();
                if idx < kids.len() {
                    kids[idx] =
                        Self::push_rec(&kids[idx], shift - BITS, i, x);
                } else {
                    kids.push(Self::new_path(shift - BITS, x));
                }
                Rc::new(PNode::Inner(kids))
            }
        }
    }

    /// 뒤에 붙인 새 버전.
    pub fn push(&self, x: T) -> Self {
        let cap = 1usize << (self.shift + BITS);
        if self.len == cap {
            // 루트가 가득 찼다: 한 층 높인다.
            let right = Self::new_path(self.shift, x);
            let root =
                Rc::new(PNode::Inner(vec![self.root.clone(), right]));
            return PVec {
                root,
                shift: self.shift + BITS,
                len: self.len + 1,
            };
        }
        let root = Self::push_rec(&self.root, self.shift, self.len, x);
        PVec {
            root,
            shift: self.shift,
            len: self.len + 1,
        }
    }

    fn set_rec(n: &PNode<T>, shift: u32, i: usize, x: T) -> Rc<PNode<T>> {
        match n {
            PNode::Leaf(v) => {
                let mut v = v.clone();
                v[i & MASK] = x;
                Rc::new(PNode::Leaf(v))
            }
            PNode::Inner(kids) => {
                let idx = (i >> shift) & MASK;
                let mut kids = kids.clone();
                kids[idx] = Self::set_rec(&kids[idx], shift - BITS, i, x);
                Rc::new(PNode::Inner(kids))
            }
        }
    }

    /// i번째를 바꾼 새 버전. 범위 밖이면 None.
    pub fn set(&self, i: usize, x: T) -> Option<Self> {
        (i < self.len).then(|| PVec {
            root: Self::set_rec(&self.root, self.shift, i, x),
            shift: self.shift,
            len: self.len,
        })
    }

    fn pop_rec(n: &PNode<T>, shift: u32, i: usize) -> Option<Rc<PNode<T>>> {
        match n {
            PNode::Leaf(v) => {
                let v = v[..v.len() - 1].to_vec();
                (!v.is_empty()).then(|| Rc::new(PNode::Leaf(v)))
            }
            PNode::Inner(kids) => {
                let idx = (i >> shift) & MASK;
                let mut kids = kids.clone();
                match Self::pop_rec(&kids[idx], shift - BITS, i) {
                    Some(c) => kids[idx] = c,
                    None => {
                        kids.pop();
                    }
                }
                (!kids.is_empty()).then(|| Rc::new(PNode::Inner(kids)))
            }
        }
    }

    /// 마지막을 뺀 새 버전. 비었으면 None.
    pub fn pop(&self) -> Option<Self> {
        if self.len == 0 {
            return None;
        }
        let Some(mut root) =
            Self::pop_rec(&self.root, self.shift, self.len - 1)
        else {
            return Some(Self::new());
        };
        let mut shift = self.shift;
        // 루트에 자식이 하나뿐이면 한 층 낮춘다.
        while shift > 0 {
            let only = match &*root {
                PNode::Inner(k) if k.len() == 1 => k[0].clone(),
                _ => break,
            };
            root = only;
            shift -= BITS;
        }
        Some(PVec {
            root,
            shift,
            len: self.len - 1,
        })
    }

    pub fn to_vec(&self) -> Vec<T> {
        (0..self.len)
            .map(|i| self.get(i).unwrap().clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn grows_across_levels() {
        let mut v = PVec::new();
        for i in 0..40_000usize {
            v = v.push(i);
        }
        assert_eq!(v.depth(), 4); // 32^3 < 40000 <= 32^4
        for i in (0..40_000).step_by(997) {
            assert_eq!(v.get(i), Some(&i));
        }
        assert_eq!(v.get(40_000), None);
        for _ in 0..40_000 - 1000 {
            v = v.pop().unwrap();
        }
        assert_eq!(v.depth(), 2);
        assert_eq!(v.to_vec(), (0..1000).collect::<Vec<_>>());
    }

    #[test]
    fn random_versions_vs_vec() {
        let mut rng = Rng(123);
        let mut vers: Vec<(PVec<u64>, Vec<u64>)> =
            vec![(PVec::new(), vec![])];
        for _ in 0..6000 {
            let i = rng.below(vers.len() as u64) as usize;
            let (p, mut m) = (vers[i].0.clone(), vers[i].1.clone());
            let p2 = match rng.below(4) {
                0 if !m.is_empty() => {
                    m.pop();
                    p.pop().unwrap()
                }
                1 if !m.is_empty() => {
                    let j = rng.below(m.len() as u64) as usize;
                    let x = rng.next();
                    m[j] = x;
                    p.set(j, x).unwrap()
                }
                _ => {
                    let x = rng.next();
                    m.push(x);
                    p.push(x)
                }
            };
            vers.push((p2, m));
        }
        for (p, m) in &vers {
            assert_eq!(&p.to_vec(), m);
        }
    }
}
