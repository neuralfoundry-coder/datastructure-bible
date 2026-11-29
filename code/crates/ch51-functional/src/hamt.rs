//! 해시 배열 매핑 트라이(HAMT). 32비트 비트맵 + 빽빽한 자식 배열.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};
use std::rc::Rc;

const BITS: u32 = 5;
const MASK: u64 = (1 << BITS) - 1;

enum Child<K, V> {
    Leaf(u64, K, V),
    Sub(Rc<Node<K, V>>),
}

impl<K: Clone, V: Clone> Clone for Child<K, V> {
    fn clone(&self) -> Self {
        match self {
            Child::Leaf(h, k, v) => Child::Leaf(*h, k.clone(), v.clone()),
            Child::Sub(n) => Child::Sub(n.clone()),
        }
    }
}

enum Node<K, V> {
    /// 비트 i가 켜져 있으면 조각 i의 자식이 kids에 있다.
    Branch { bitmap: u32, kids: Vec<Child<K, V>> },
    /// 64비트 해시가 완전히 같은 키들.
    Collision(u64, Vec<(K, V)>),
}

fn frag(h: u64, shift: u32) -> u32 {
    ((h >> shift) & MASK) as u32
}

/// 영속 해시 맵. 연산당 최대 13단계(64비트 / 5비트)만 복사한다.
pub struct HamtMap<K, V, S = RandomState> {
    root: Rc<Node<K, V>>,
    len: usize,
    hasher: S,
}

impl<K, V, S: Clone> Clone for HamtMap<K, V, S> {
    fn clone(&self) -> Self {
        HamtMap {
            root: self.root.clone(),
            len: self.len,
            hasher: self.hasher.clone(),
        }
    }
}

impl<K: Eq + Hash + Clone, V: Clone> HamtMap<K, V, RandomState> {
    /// 무작위 seed 해셔로 만든다(해시 홍수 방어).
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Eq + Hash + Clone, V: Clone> Default for HamtMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V, S> HamtMap<K, V, S>
where
    K: Eq + Hash + Clone,
    V: Clone,
    S: BuildHasher + Clone,
{
    pub fn with_hasher(hasher: S) -> Self {
        let root = Rc::new(Node::Branch {
            bitmap: 0,
            kids: vec![],
        });
        HamtMap {
            root,
            len: 0,
            hasher,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn hash(&self, k: &K) -> u64 {
        self.hasher.hash_one(k)
    }

    /// 탐색. O(log_32 n) 단계, 각 단계 popcount 한 번.
    pub fn get(&self, k: &K) -> Option<&V> {
        let h = self.hash(k);
        let mut node: &Node<K, V> = &self.root;
        let mut shift = 0;
        loop {
            match node {
                Node::Collision(_, es) => {
                    return es.iter().find(|e| e.0 == *k).map(|e| &e.1)
                }
                Node::Branch { bitmap, kids } => {
                    let bit = 1u32 << frag(h, shift);
                    if bitmap & bit == 0 {
                        return None;
                    }
                    let idx = (bitmap & (bit - 1)).count_ones() as usize;
                    match &kids[idx] {
                        Child::Leaf(h2, k2, v) => {
                            return (*h2 == h && k2 == k).then_some(v)
                        }
                        Child::Sub(n) => node = n,
                    }
                }
            }
            shift += BITS;
        }
    }

    /// k → v 를 넣은 새 버전.
    pub fn insert(&self, k: K, v: V) -> Self {
        let h = self.hash(&k);
        let (root, added) = Self::ins(&self.root, h, 0, k, v);
        HamtMap {
            root: Rc::new(root),
            len: self.len + usize::from(added),
            hasher: self.hasher.clone(),
        }
    }

    fn pair(shift: u32, a: Child<K, V>, b: Child<K, V>) -> Node<K, V> {
        let (ha, hb) = match (&a, &b) {
            (Child::Leaf(x, ..), Child::Leaf(y, ..)) => (*x, *y),
            _ => unreachable!(),
        };
        if shift >= 64 {
            let es = [a, b].into_iter().map(|c| match c {
                Child::Leaf(_, k, v) => (k, v),
                _ => unreachable!(),
            });
            return Node::Collision(ha, es.collect());
        }
        let (fa, fb) = (frag(ha, shift), frag(hb, shift));
        if fa == fb {
            let sub = Self::pair(shift + BITS, a, b);
            let kids = vec![Child::Sub(Rc::new(sub))];
            Node::Branch {
                bitmap: 1 << fa,
                kids,
            }
        } else {
            let bitmap = (1 << fa) | (1 << fb);
            let kids = if fa < fb { vec![a, b] } else { vec![b, a] };
            Node::Branch { bitmap, kids }
        }
    }

    fn ins(
        n: &Node<K, V>,
        h: u64,
        shift: u32,
        k: K,
        v: V,
    ) -> (Node<K, V>, bool) {
        match n {
            Node::Collision(ch, es) => {
                let mut es = es.clone();
                if let Some(e) = es.iter_mut().find(|e| e.0 == k) {
                    e.1 = v;
                    return (Node::Collision(*ch, es), false);
                }
                es.push((k, v));
                (Node::Collision(*ch, es), true)
            }
            Node::Branch { bitmap, kids } => {
                let bit = 1u32 << frag(h, shift);
                let idx = (bitmap & (bit - 1)).count_ones() as usize;
                let mut kids = kids.clone(); // 자식 포인터만 복사
                if bitmap & bit == 0 {
                    kids.insert(idx, Child::Leaf(h, k, v));
                    let bitmap = bitmap | bit;
                    return (Node::Branch { bitmap, kids }, true);
                }
                let added;
                kids[idx] = match &kids[idx] {
                    Child::Leaf(h2, k2, _) if *h2 == h && *k2 == k => {
                        added = false;
                        Child::Leaf(h, k, v)
                    }
                    Child::Leaf(..) => {
                        added = true;
                        let old = kids[idx].clone();
                        let new = Child::Leaf(h, k, v);
                        let sub = Self::pair(shift + BITS, old, new);
                        Child::Sub(Rc::new(sub))
                    }
                    Child::Sub(s) => {
                        let (ns, a) = Self::ins(s, h, shift + BITS, k, v);
                        added = a;
                        Child::Sub(Rc::new(ns))
                    }
                };
                (
                    Node::Branch {
                        bitmap: *bitmap,
                        kids,
                    },
                    added,
                )
            }
        }
    }

    /// k를 지운 새 버전. 없으면 구조를 그대로 공유한다.
    pub fn remove(&self, k: &K) -> Self {
        if self.get(k).is_none() {
            return self.clone();
        }
        let h = self.hash(k);
        let root = Self::rem(&self.root, h, 0, k).unwrap_or(Node::Branch {
            bitmap: 0,
            kids: vec![],
        });
        HamtMap {
            root: Rc::new(root),
            len: self.len - 1,
            hasher: self.hasher.clone(),
        }
    }

    /// 노드가 잎 하나로 줄었으면 그 잎을 꺼낸다(경로 압축).
    fn single_leaf(n: &Node<K, V>) -> Option<Child<K, V>> {
        match n {
            Node::Branch { kids, .. } if kids.len() == 1 => {
                match &kids[0] {
                    Child::Leaf(..) => Some(kids[0].clone()),
                    Child::Sub(_) => None,
                }
            }
            Node::Collision(h, es) if es.len() == 1 => {
                Some(Child::Leaf(*h, es[0].0.clone(), es[0].1.clone()))
            }
            _ => None,
        }
    }

    /// 키가 있다고 가정한다. 비면 None.
    fn rem(
        n: &Node<K, V>,
        h: u64,
        shift: u32,
        k: &K,
    ) -> Option<Node<K, V>> {
        match n {
            Node::Collision(ch, es) => {
                let es: Vec<_> =
                    es.iter().filter(|e| e.0 != *k).cloned().collect();
                (!es.is_empty()).then(|| Node::Collision(*ch, es))
            }
            Node::Branch { bitmap, kids } => {
                let bit = 1u32 << frag(h, shift);
                let idx = (bitmap & (bit - 1)).count_ones() as usize;
                let mut kids = kids.clone();
                let mut bitmap = *bitmap;
                let repl = match &kids[idx] {
                    Child::Leaf(..) => None,
                    Child::Sub(s) => {
                        Self::rem(s, h, shift + BITS, k).map(|ns| {
                            Self::single_leaf(&ns)
                                .unwrap_or(Child::Sub(Rc::new(ns)))
                        })
                    }
                };
                match repl {
                    Some(c) => kids[idx] = c,
                    None => {
                        kids.remove(idx);
                        bitmap &= !bit;
                    }
                }
                (!kids.is_empty()).then_some(Node::Branch { bitmap, kids })
            }
        }
    }

    /// 모든 (키, 값). 순서는 해시 순서다.
    pub fn entries(&self) -> Vec<(K, V)> {
        let mut out = Vec::with_capacity(self.len);
        let mut stack: Vec<&Node<K, V>> = vec![&self.root];
        while let Some(n) = stack.pop() {
            match n {
                Node::Collision(_, es) => out.extend(es.iter().cloned()),
                Node::Branch { kids, .. } => {
                    for c in kids {
                        match c {
                            Child::Leaf(_, k, v) => {
                                out.push((k.clone(), v.clone()))
                            }
                            Child::Sub(s) => stack.push(s),
                        }
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::HashMap;
    use std::hash::{BuildHasherDefault, Hasher};

    /// 모든 키를 같은 해시로 보내는 악의적 해셔.
    #[derive(Default)]
    struct Evil;
    impl Hasher for Evil {
        fn finish(&self) -> u64 {
            42
        }
        fn write(&mut self, _: &[u8]) {}
    }

    fn sorted<K: Ord + Clone, V: Ord + Clone>(
        mut v: Vec<(K, V)>,
    ) -> Vec<(K, V)> {
        v.sort();
        v
    }

    #[test]
    fn basic_and_versions() {
        let a = HamtMap::new().insert("x", 1).insert("y", 2);
        let b = a.insert("x", 10).remove(&"y");
        assert_eq!(a.get(&"x"), Some(&1));
        assert_eq!(a.get(&"y"), Some(&2));
        assert_eq!(b.get(&"x"), Some(&10));
        assert_eq!(b.get(&"y"), None);
        assert_eq!((a.len(), b.len()), (2, 1));
    }

    #[test]
    fn full_collisions_still_correct() {
        let h = BuildHasherDefault::<Evil>::default();
        let mut m = HamtMap::with_hasher(h);
        for i in 0..100 {
            m = m.insert(i, i * 2);
        }
        for i in 0..100 {
            assert_eq!(m.get(&i), Some(&(i * 2)));
        }
        for i in 0..100 {
            m = m.remove(&i);
        }
        assert!(m.is_empty());
    }

    #[test]
    fn random_versions_vs_hashmap() {
        let mut rng = Rng(99);
        let mut vers: Vec<(HamtMap<u64, u64>, HashMap<u64, u64>)> =
            vec![(HamtMap::new(), HashMap::new())];
        for _ in 0..5000 {
            let i = rng.below(vers.len() as u64) as usize;
            let (p, mut m) = (vers[i].0.clone(), vers[i].1.clone());
            let k = rng.below(500);
            let p2 = if rng.below(3) == 0 {
                m.remove(&k);
                p.remove(&k)
            } else {
                let v = rng.next();
                m.insert(k, v);
                p.insert(k, v)
            };
            assert_eq!(p2.get(&k), m.get(&k));
            vers.push((p2, m));
        }
        for (p, m) in &vers {
            let want = sorted(m.iter().map(|(a, b)| (*a, *b)).collect());
            assert_eq!(sorted(p.entries()), want);
            assert_eq!(p.len(), m.len());
        }
    }
}
