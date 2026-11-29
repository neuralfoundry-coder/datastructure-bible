//! 최소 차수(minimum degree) t인 B-트리 (Bayer & McCreight 1972,
//! CLRS 18장 방식).
//!
//! 루트를 뺀 모든 노드는 키를 t-1개 이상 2t-1개 이하로 가진다.
//! 모든 잎의 깊이가 같으므로 높이는 log_t((n+1)/2) 이하다.
//! 내려가면서 미리 분할·보충하므로 한 번만 내려가면 끝난다.

use std::cmp::Ordering;

struct Node<K, V> {
    keys: Vec<K>,
    vals: Vec<V>,
    kids: Vec<Box<Node<K, V>>>, // 비어 있으면 잎
}

impl<K, V> Node<K, V> {
    fn new() -> Self {
        Node {
            keys: Vec::new(),
            vals: Vec::new(),
            kids: Vec::new(),
        }
    }
    fn leaf(&self) -> bool {
        self.kids.is_empty()
    }
}

/// B-트리 맵.
pub struct BTree<K, V> {
    root: Box<Node<K, V>>,
    t: usize,
    len: usize,
}

impl<K: Ord, V> BTree<K, V> {
    /// 최소 차수 t(2 이상)로 빈 트리를 만든다. t=2이면 2-3-4 트리다.
    pub fn new(t: usize) -> Self {
        assert!(t >= 2, "최소 차수는 2 이상");
        BTree {
            root: Box::new(Node::new()),
            t,
            len: 0,
        }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가. O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 높이(노드 층 수). 디스크라면 탐색 한 번의 페이지 읽기 수. O(h).
    pub fn height(&self) -> usize {
        let mut h = 1;
        let mut x = &self.root;
        while let Some(c) = x.kids.first() {
            h += 1;
            x = c;
        }
        h
    }

    /// 탐색. 노드마다 이진 탐색: O(log t · log_t n) = O(log n).
    pub fn get(&self, key: &K) -> Option<&V> {
        let mut x = &self.root;
        loop {
            match x.keys.binary_search(key) {
                Ok(i) => return Some(&x.vals[i]),
                Err(i) if x.leaf() => {
                    let _ = i;
                    return None;
                }
                Err(i) => x = &x.kids[i],
            }
        }
    }

    /// 가득 찬 자식 x.kids\[i\]를 반으로 나누고 중앙 키를 x로 올린다.
    fn split_child(x: &mut Node<K, V>, i: usize, t: usize) {
        let y = &mut x.kids[i];
        let mut z = Node::new();
        z.keys = y.keys.split_off(t);
        z.vals = y.vals.split_off(t);
        if !y.leaf() {
            z.kids = y.kids.split_off(t);
        }
        let mk = y.keys.pop().unwrap();
        let mv = y.vals.pop().unwrap();
        x.keys.insert(i, mk);
        x.vals.insert(i, mv);
        x.kids.insert(i + 1, Box::new(z));
    }

    /// 삽입. 같은 키면 값을 바꾼다. O(t log_t n).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let t = self.t;
        if self.root.keys.len() == 2 * t - 1 {
            let old =
                std::mem::replace(&mut self.root, Box::new(Node::new()));
            self.root.kids.push(old);
            Self::split_child(&mut self.root, 0, t);
        }
        let mut x = &mut self.root;
        loop {
            let mut i = match x.keys.binary_search(&key) {
                Ok(i) => {
                    return Some(std::mem::replace(&mut x.vals[i], val))
                }
                Err(i) => i,
            };
            if x.leaf() {
                x.keys.insert(i, key);
                x.vals.insert(i, val);
                self.len += 1;
                return None;
            }
            if x.kids[i].keys.len() == 2 * t - 1 {
                Self::split_child(x, i, t);
                match key.cmp(&x.keys[i]) {
                    Ordering::Equal => {
                        return Some(std::mem::replace(
                            &mut x.vals[i],
                            val,
                        ));
                    }
                    Ordering::Greater => i += 1,
                    Ordering::Less => {}
                }
            }
            x = &mut x.kids[i];
        }
    }

    /// x.kids\[i\]가 t-1개뿐이면 형제에게 빌리거나 병합해 t개 이상으로
    /// 만든다. 내려갈 자식의 새 인덱스를 돌려준다.
    fn fill(x: &mut Node<K, V>, i: usize, t: usize) -> usize {
        if x.kids[i].keys.len() >= t {
            return i;
        }
        if i > 0 && x.kids[i - 1].keys.len() >= t {
            // 왼쪽 형제에게서 빌리기(오른쪽 회전)
            let (l, r) = x.kids.split_at_mut(i);
            let (left, cur) = (&mut l[i - 1], &mut r[0]);
            let lk = left.keys.pop().unwrap();
            let lv = left.vals.pop().unwrap();
            let pk = std::mem::replace(&mut x.keys[i - 1], lk);
            let pv = std::mem::replace(&mut x.vals[i - 1], lv);
            cur.keys.insert(0, pk);
            cur.vals.insert(0, pv);
            if let Some(c) = left.kids.pop() {
                cur.kids.insert(0, c);
            }
            i
        } else if i + 1 < x.kids.len() && x.kids[i + 1].keys.len() >= t {
            // 오른쪽 형제에게서 빌리기(왼쪽 회전)
            let (l, r) = x.kids.split_at_mut(i + 1);
            let (cur, right) = (&mut l[i], &mut r[0]);
            let rk = right.keys.remove(0);
            let rv = right.vals.remove(0);
            let pk = std::mem::replace(&mut x.keys[i], rk);
            let pv = std::mem::replace(&mut x.vals[i], rv);
            cur.keys.push(pk);
            cur.vals.push(pv);
            if !right.leaf() {
                cur.kids.push(right.kids.remove(0));
            }
            i
        } else if i + 1 < x.kids.len() {
            Self::merge(x, i);
            i
        } else {
            Self::merge(x, i - 1);
            i - 1
        }
    }

    /// x.kids\[i\] + x.keys\[i\] + x.kids\[i+1\]을 한 노드로 합친다.
    fn merge(x: &mut Node<K, V>, i: usize) {
        let right = *x.kids.remove(i + 1);
        let k = x.keys.remove(i);
        let v = x.vals.remove(i);
        let left = &mut x.kids[i];
        left.keys.push(k);
        left.vals.push(v);
        left.keys.extend(right.keys);
        left.vals.extend(right.vals);
        left.kids.extend(right.kids);
    }

    fn pop_max(x: &mut Node<K, V>, t: usize) -> (K, V) {
        if x.leaf() {
            return (x.keys.pop().unwrap(), x.vals.pop().unwrap());
        }
        let i = Self::fill(x, x.kids.len() - 1, t);
        Self::pop_max(&mut x.kids[i], t)
    }

    fn pop_min(x: &mut Node<K, V>, t: usize) -> (K, V) {
        if x.leaf() {
            return (x.keys.remove(0), x.vals.remove(0));
        }
        let i = Self::fill(x, 0, t);
        Self::pop_min(&mut x.kids[i], t)
    }

    fn remove_at(x: &mut Node<K, V>, key: &K, t: usize) -> Option<V> {
        match x.keys.binary_search(key) {
            Ok(i) if x.leaf() => {
                x.keys.remove(i);
                Some(x.vals.remove(i))
            }
            Ok(i) => {
                if x.kids[i].keys.len() >= t {
                    // 경우 2a: 앞선자(predecessor)로 대체
                    let (k, v) = Self::pop_max(&mut x.kids[i], t);
                    x.keys[i] = k;
                    Some(std::mem::replace(&mut x.vals[i], v))
                } else if x.kids[i + 1].keys.len() >= t {
                    // 경우 2b: 후속자(successor)로 대체
                    let (k, v) = Self::pop_min(&mut x.kids[i + 1], t);
                    x.keys[i] = k;
                    Some(std::mem::replace(&mut x.vals[i], v))
                } else {
                    // 경우 2c: 병합 후 아래에서 지운다
                    Self::merge(x, i);
                    Self::remove_at(&mut x.kids[i], key, t)
                }
            }
            Err(_) if x.leaf() => None,
            Err(i) => {
                // 경우 3: 내려갈 자식을 미리 t개 이상으로
                let i = Self::fill(x, i, t);
                Self::remove_at(&mut x.kids[i], key, t)
            }
        }
    }

    /// 삭제. 한 번 내려가며 처리한다. O(t log_t n).
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let out = Self::remove_at(&mut self.root, key, self.t);
        if self.root.keys.is_empty() && !self.root.leaf() {
            self.root = self.root.kids.pop().unwrap(); // 높이 감소
        }
        if out.is_some() {
            self.len -= 1;
        }
        out
    }

    /// lo 이상 hi 미만의 쌍을 순서대로 모은다. O(log n + 결과 수).
    pub fn range(&self, lo: &K, hi: &K) -> Vec<(&K, &V)> {
        fn go<'a, K: Ord, V>(
            x: &'a Node<K, V>,
            lo: &K,
            hi: &K,
            out: &mut Vec<(&'a K, &'a V)>,
        ) {
            let start = x.keys.partition_point(|k| k < lo);
            for i in start..=x.keys.len() {
                if !x.leaf() {
                    go(&x.kids[i], lo, hi, out);
                }
                match x.keys.get(i) {
                    Some(k) if k < hi => out.push((k, &x.vals[i])),
                    _ => return,
                }
            }
        }
        let mut out = Vec::new();
        go(&self.root, lo, hi, &mut out);
        out
    }

    /// 불변식 검사: 키 수 범위, 정렬, 잎 깊이 균일. O(n).
    pub fn check(&self) -> Result<(), String> {
        fn go<K: Ord, V>(
            x: &Node<K, V>,
            t: usize,
            root: bool,
            lo: Option<&K>,
            hi: Option<&K>,
        ) -> Result<usize, String> {
            let n = x.keys.len();
            if (!root && n < t - 1) || n > 2 * t - 1 {
                return Err(format!("키 수 {n}이 범위 밖"));
            }
            if x.vals.len() != n || (!x.leaf() && x.kids.len() != n + 1) {
                return Err("배열 길이 불일치".into());
            }
            for w in x.keys.windows(2) {
                if w[0] >= w[1] {
                    return Err("노드 안 정렬 위반".into());
                }
            }
            if let (Some(lo), Some(f)) = (lo, x.keys.first()) {
                if f <= lo {
                    return Err("하한 위반".into());
                }
            }
            if let (Some(hi), Some(l)) = (hi, x.keys.last()) {
                if l >= hi {
                    return Err("상한 위반".into());
                }
            }
            if x.leaf() {
                return Ok(1);
            }
            let mut depth = None;
            for (i, c) in x.kids.iter().enumerate() {
                let clo = if i == 0 { lo } else { Some(&x.keys[i - 1]) };
                let chi = x.keys.get(i).or(hi);
                let d = go(c, t, false, clo, chi)?;
                if *depth.get_or_insert(d) != d {
                    return Err("잎 깊이 불일치".into());
                }
            }
            Ok(depth.unwrap() + 1)
        }
        go(&self.root, self.t, true, None, None).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn height_bound() {
        let t = 50;
        let mut b = BTree::new(t);
        let n = 1_000_000u32;
        for i in 0..n {
            b.insert(i, ());
        }
        b.check().unwrap();
        // h - 1 <= log_t((n+1)/2) ≈ 3.37 이므로 높이는 4 이하
        assert!(b.height() <= 4, "height = {}", b.height());
    }

    #[test]
    fn delete_everything_shrinks_to_empty_leaf() {
        let mut b = BTree::new(2);
        for i in 0..2000 {
            b.insert(i, i);
        }
        for i in (0..2000).step_by(2).chain((1..2000).step_by(2)) {
            assert_eq!(b.remove(&i), Some(i));
            if i % 37 == 0 {
                b.check().unwrap();
            }
        }
        assert!(b.is_empty());
        assert_eq!(b.height(), 1);
    }

    #[test]
    fn random_ops_match_btreemap() {
        for t in [2, 3, 5] {
            let mut rng = Rng::new(t as u64 * 1000 + 1);
            let mut b = BTree::new(t);
            let mut m = BTreeMap::new();
            for step in 0..20_000u32 {
                let k = rng.below(800);
                if rng.below(5) < 3 {
                    assert_eq!(b.insert(k, step), m.insert(k, step));
                } else {
                    assert_eq!(b.remove(&k), m.remove(&k));
                }
                assert_eq!(b.get(&k), m.get(&k));
                assert_eq!(b.len(), m.len());
                if step % 61 == 0 {
                    b.check().unwrap();
                    let lo = rng.below(800);
                    let hi = lo + rng.below(200);
                    let want: Vec<_> = m.range(lo..hi).collect();
                    assert_eq!(b.range(&lo, &hi), want);
                }
            }
        }
    }
}
