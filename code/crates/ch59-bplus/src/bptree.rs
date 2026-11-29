//! 아레나(Vec) 위의 B+트리. 노드 번호가 페이지 번호 역할을 한다.

/// 노드. 값은 잎에만 있고, 내부 노드는 구분 키만 가진다.
pub enum Node<K, V> {
    Leaf {
        keys: Vec<K>,
        vals: Vec<V>,
        next: Option<usize>,
    },
    Inner {
        keys: Vec<K>,
        kids: Vec<usize>,
    },
}

impl<K, V> Node<K, V> {
    pub fn len(&self) -> usize {
        match self {
            Node::Leaf { keys, .. } | Node::Inner { keys, .. } => {
                keys.len()
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// 노드당 키 수를 `max`로 제한한 B+트리. 뿌리 아닌 노드는
/// 최소 `max / 2`개 키를 가진다. 탐색·삽입·삭제 $O(log_B n)$ 노드 방문.
pub struct BPlusTree<K, V> {
    pub nodes: Vec<Node<K, V>>,
    pub root: usize,
    pub max: usize,
    len: usize,
    free: Vec<usize>,
}

enum Ins<K> {
    Done,
    Split(K, usize),
}

impl<K: Ord + Clone, V> BPlusTree<K, V> {
    pub fn new(max: usize) -> Self {
        assert!(max >= 3);
        BPlusTree {
            nodes: vec![Node::Leaf {
                keys: vec![],
                vals: vec![],
                next: None,
            }],
            root: 0,
            max,
            len: 0,
            free: vec![],
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    fn min(&self) -> usize {
        self.max / 2
    }
    fn alloc(&mut self, n: Node<K, V>) -> usize {
        match self.free.pop() {
            Some(i) => {
                self.nodes[i] = n;
                i
            }
            None => {
                self.nodes.push(n);
                self.nodes.len() - 1
            }
        }
    }

    /// 내부 노드에서 `k`가 내려갈 자식 위치. 구분 키와 같으면 오른쪽.
    pub fn child_pos(keys: &[K], k: &K) -> usize {
        keys.partition_point(|s| s <= k)
    }

    /// `k`가 들어 있거나 들어갈 잎 노드 번호.
    pub fn find_leaf(&self, k: &K) -> usize {
        let mut n = self.root;
        while let Node::Inner { keys, kids } = &self.nodes[n] {
            n = kids[Self::child_pos(keys, k)];
        }
        n
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        match &self.nodes[self.find_leaf(k)] {
            Node::Leaf { keys, vals, .. } => {
                keys.binary_search(k).ok().map(|i| &vals[i])
            }
            _ => unreachable!(),
        }
    }

    /// `lo` 이상 `hi` 미만 범위를 잎 연결 리스트로 훑는다.
    /// 시간 $O(log_B n + m)$, $m$은 결과 수.
    pub fn range(&self, lo: &K, hi: &K) -> Vec<(&K, &V)> {
        let mut out = vec![];
        let mut cur = Some(self.find_leaf(lo));
        while let Some(n) = cur {
            let Node::Leaf { keys, vals, next } = &self.nodes[n] else {
                unreachable!()
            };
            for (k, v) in keys.iter().zip(vals) {
                if k >= hi {
                    return out;
                }
                if k >= lo {
                    out.push((k, v));
                }
            }
            cur = *next;
        }
        out
    }

    /// 삽입. 이미 있으면 값을 바꾸고 옛 값을 돌려준다.
    pub fn insert(&mut self, k: K, v: V) -> Option<V> {
        let mut old = None;
        if let Ins::Split(sep, right) = self.ins(self.root, k, v, &mut old)
        {
            // 뿌리가 쪼개지면 트리가 한 층 높아진다.
            let r = self.root;
            self.root = self.alloc(Node::Inner {
                keys: vec![sep],
                kids: vec![r, right],
            });
        }
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn ins(&mut self, n: usize, k: K, v: V, old: &mut Option<V>) -> Ins<K> {
        let max = self.max;
        let (pos, child) = match &mut self.nodes[n] {
            Node::Leaf { keys, vals, next } => {
                match keys.binary_search(&k) {
                    Ok(i) => {
                        *old = Some(std::mem::replace(&mut vals[i], v));
                        return Ins::Done;
                    }
                    Err(i) => {
                        keys.insert(i, k);
                        vals.insert(i, v);
                    }
                }
                if keys.len() <= max {
                    return Ins::Done;
                }
                // 잎 분할: 오른쪽 절반의 첫 키를 부모로 *복사*한다.
                let mid = keys.len() / 2;
                let rk = keys.split_off(mid);
                let rv = vals.split_off(mid);
                let sep = rk[0].clone();
                let nx = next.take();
                let r = self.alloc(Node::Leaf {
                    keys: rk,
                    vals: rv,
                    next: nx,
                });
                if let Node::Leaf { next, .. } = &mut self.nodes[n] {
                    *next = Some(r);
                }
                return Ins::Split(sep, r);
            }
            Node::Inner { keys, kids } => {
                let p = Self::child_pos(keys, &k);
                (p, kids[p])
            }
        };
        let Ins::Split(sep, r) = self.ins(child, k, v, old) else {
            return Ins::Done;
        };
        let Node::Inner { keys, kids } = &mut self.nodes[n] else {
            unreachable!()
        };
        keys.insert(pos, sep);
        kids.insert(pos + 1, r);
        if keys.len() <= max {
            return Ins::Done;
        }
        // 내부 분할: 가운데 키는 부모로 *올라가고* 여기서 빠진다.
        let mid = keys.len() / 2;
        let rk = keys.split_off(mid + 1);
        let up = keys.pop().unwrap();
        let rc = kids.split_off(mid + 1);
        let r = self.alloc(Node::Inner { keys: rk, kids: rc });
        Ins::Split(up, r)
    }

    /// 삭제. 모자란 노드는 형제에게서 빌리거나 형제와 병합한다.
    pub fn remove(&mut self, k: &K) -> Option<V> {
        let out = self.rem(self.root, k);
        if out.is_some() {
            self.len -= 1;
        }
        if let Node::Inner { keys, kids } = &self.nodes[self.root] {
            if keys.is_empty() {
                // 뿌리가 자식 하나만 남으면 트리가 한 층 낮아진다.
                let old = self.root;
                self.root = kids[0];
                self.free.push(old);
            }
        }
        out
    }

    fn rem(&mut self, n: usize, k: &K) -> Option<V> {
        let (i, c) = match &mut self.nodes[n] {
            Node::Leaf { keys, vals, .. } => {
                let i = keys.binary_search(k).ok()?;
                keys.remove(i);
                return Some(vals.remove(i));
            }
            Node::Inner { keys, kids } => {
                let i = Self::child_pos(keys, k);
                (i, kids[i])
            }
        };
        let out = self.rem(c, k)?;
        if self.nodes[c].len() < self.min() {
            self.fix(n, i);
        }
        Some(out)
    }

    fn take(&mut self, i: usize) -> Node<K, V> {
        let dummy = Node::Inner {
            keys: vec![],
            kids: vec![],
        };
        std::mem::replace(&mut self.nodes[i], dummy)
    }

    /// 부모 `p`의 `i`번째 자식이 모자랄 때 고친다.
    fn fix(&mut self, p: usize, i: usize) {
        let Node::Inner { kids, .. } = &self.nodes[p] else {
            unreachable!()
        };
        let nk = kids.len();
        let left = (i > 0).then(|| kids[i - 1]);
        let right = (i + 1 < nk).then(|| kids[i + 1]);
        let c = kids[i];
        let min = self.min();
        if let Some(l) = left.filter(|&l| self.nodes[l].len() > min) {
            self.borrow_left(p, i, l, c);
        } else if let Some(r) = right.filter(|&r| self.nodes[r].len() > min)
        {
            self.borrow_right(p, i, c, r);
        } else if let Some(l) = left {
            self.merge(p, i - 1, l, c);
        } else if let Some(r) = right {
            self.merge(p, i, c, r);
        }
    }

    fn borrow_left(&mut self, p: usize, i: usize, l: usize, c: usize) {
        let mut ln = self.take(l);
        let mut cn = self.take(c);
        let Node::Inner { keys: pk, .. } = &mut self.nodes[p] else {
            unreachable!()
        };
        match (&mut ln, &mut cn) {
            (
                Node::Leaf {
                    keys: lk, vals: lv, ..
                },
                Node::Leaf {
                    keys: ck, vals: cv, ..
                },
            ) => {
                ck.insert(0, lk.pop().unwrap());
                cv.insert(0, lv.pop().unwrap());
                pk[i - 1] = ck[0].clone();
            }
            (
                Node::Inner { keys: lk, kids: lc },
                Node::Inner { keys: ck, kids: cc },
            ) => {
                // 회전: 부모 키가 내려오고 왼쪽 마지막 키가 올라간다.
                let up = lk.pop().unwrap();
                ck.insert(0, std::mem::replace(&mut pk[i - 1], up));
                cc.insert(0, lc.pop().unwrap());
            }
            _ => unreachable!(),
        }
        self.nodes[l] = ln;
        self.nodes[c] = cn;
    }

    fn borrow_right(&mut self, p: usize, i: usize, c: usize, r: usize) {
        let mut cn = self.take(c);
        let mut rn = self.take(r);
        let Node::Inner { keys: pk, .. } = &mut self.nodes[p] else {
            unreachable!()
        };
        match (&mut cn, &mut rn) {
            (
                Node::Leaf {
                    keys: ck, vals: cv, ..
                },
                Node::Leaf {
                    keys: rk, vals: rv, ..
                },
            ) => {
                ck.push(rk.remove(0));
                cv.push(rv.remove(0));
                pk[i] = rk[0].clone();
            }
            (
                Node::Inner { keys: ck, kids: cc },
                Node::Inner { keys: rk, kids: rc },
            ) => {
                let up = rk.remove(0);
                ck.push(std::mem::replace(&mut pk[i], up));
                cc.push(rc.remove(0));
            }
            _ => unreachable!(),
        }
        self.nodes[c] = cn;
        self.nodes[r] = rn;
    }

    /// 부모의 `j`번째 키를 사이에 둔 두 자식 `a`, `b`를 `a`로 합친다.
    fn merge(&mut self, p: usize, j: usize, a: usize, b: usize) {
        let bn = self.take(b);
        let Node::Inner { keys: pk, kids } = &mut self.nodes[p] else {
            unreachable!()
        };
        let sep = pk.remove(j);
        kids.remove(j + 1);
        match (&mut self.nodes[a], bn) {
            (
                Node::Leaf { keys, vals, next },
                Node::Leaf {
                    keys: bk,
                    vals: bv,
                    next: bnx,
                },
            ) => {
                keys.extend(bk);
                vals.extend(bv);
                *next = bnx;
            }
            (
                Node::Inner { keys, kids },
                Node::Inner { keys: bk, kids: bc },
            ) => {
                keys.push(sep);
                keys.extend(bk);
                kids.extend(bc);
            }
            _ => unreachable!(),
        }
        self.free.push(b);
    }

    /// 트리 높이(잎만 있으면 1).
    pub fn height(&self) -> usize {
        let mut h = 1;
        let mut n = self.root;
        while let Node::Inner { kids, .. } = &self.nodes[n] {
            n = kids[0];
            h += 1;
        }
        h
    }

    /// 불변식 검사: 정렬, 키 수, 구분 키 범위, 같은 잎 깊이,
    /// 잎 연결 리스트가 모든 키를 순서대로 지남.
    pub fn check(&self) {
        let mut leaves = vec![];
        let d = self.walk(self.root, None, None, true, &mut leaves);
        let _ = d;
        let mut cnt = 0;
        let mut cur = leaves.first().copied();
        let mut prev: Option<&K> = None;
        let mut seen = 0;
        while let Some(n) = cur {
            assert_eq!(n, leaves[seen], "잎 연결 순서");
            seen += 1;
            let Node::Leaf { keys, next, .. } = &self.nodes[n] else {
                unreachable!()
            };
            for k in keys {
                assert!(prev.is_none_or(|p| p < k));
                prev = Some(k);
                cnt += 1;
            }
            cur = *next;
        }
        assert_eq!(seen, leaves.len());
        assert_eq!(cnt, self.len);
    }

    fn walk(
        &self,
        n: usize,
        lo: Option<&K>,
        hi: Option<&K>,
        root: bool,
        leaves: &mut Vec<usize>,
    ) -> usize {
        let node = &self.nodes[n];
        assert!(node.len() <= self.max);
        if !root {
            assert!(node.len() >= self.min(), "모자란 노드");
        }
        match node {
            Node::Leaf { keys, vals, .. } => {
                assert_eq!(keys.len(), vals.len());
                for k in keys {
                    assert!(lo.is_none_or(|l| l <= k));
                    assert!(hi.is_none_or(|h| k < h));
                }
                leaves.push(n);
                1
            }
            Node::Inner { keys, kids } => {
                assert_eq!(kids.len(), keys.len() + 1);
                assert!(keys.windows(2).all(|w| w[0] < w[1]));
                let mut depth = None;
                for (j, &c) in kids.iter().enumerate() {
                    let l = if j == 0 { lo } else { Some(&keys[j - 1]) };
                    let h =
                        if j == keys.len() { hi } else { Some(&keys[j]) };
                    let d = self.walk(c, l, h, false, leaves);
                    assert!(depth.is_none_or(|x| x == d), "잎 깊이");
                    depth = Some(d);
                }
                depth.unwrap() + 1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn grow_and_shrink() {
        let mut t = BPlusTree::new(4);
        for i in 0..1000 {
            assert_eq!(t.insert(i, i * 10), None);
            t.check();
        }
        assert!(t.height() >= 4);
        assert_eq!(t.insert(5, 0), Some(50));
        let r: Vec<_> =
            t.range(&10, &14).into_iter().map(|p| *p.0).collect();
        assert_eq!(r, vec![10, 11, 12, 13]);
        for i in 0..1000 {
            assert!(t.remove(&i).is_some());
            t.check();
        }
        assert!(t.is_empty());
        assert_eq!(t.height(), 1);
        assert_eq!(t.remove(&3), None);
    }

    #[test]
    fn random_vs_btreemap() {
        for &max in &[3usize, 4, 5, 8, 32] {
            let mut rng = Rng::new(59 + max as u64);
            let mut t = BPlusTree::new(max);
            let mut m = BTreeMap::new();
            for step in 0..30_000 {
                let k = rng.below(2000);
                match rng.below(5) {
                    0 | 1 => {
                        assert_eq!(t.insert(k, step), m.insert(k, step))
                    }
                    2 | 3 => assert_eq!(t.remove(&k), m.remove(&k)),
                    _ => {
                        assert_eq!(t.get(&k), m.get(&k));
                        let hi = k + rng.below(50);
                        let a: Vec<_> = t.range(&k, &hi);
                        let b: Vec<_> = m.range(k..hi).collect();
                        assert_eq!(a, b);
                    }
                }
                if step % 1000 == 0 {
                    t.check();
                }
            }
            t.check();
            assert_eq!(t.len(), m.len());
        }
    }
}
