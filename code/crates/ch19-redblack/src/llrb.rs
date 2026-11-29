//! 좌편향 레드–블랙 트리(LLRB, Sedgewick 2008의 2-3 변형).
//!
//! 빨간 링크는 언제나 왼쪽으로만 기울고, 한 노드에 빨간 링크가
//! 둘 붙지 않는다. 그래서 LLRB는 2-3 트리와 일대일로 대응한다.
//! 탐색·삽입·삭제 모두 최악 O(log n)이다.

use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Color {
    Red,
    Black,
}
use Color::{Black, Red};

type Link<K, V> = Option<Box<Node<K, V>>>;

struct Node<K, V> {
    key: K,
    val: V,
    color: Color, // 부모에서 이 노드로 오는 링크의 색
    left: Link<K, V>,
    right: Link<K, V>,
}

/// 좌편향 레드–블랙 트리 맵.
pub struct Llrb<K, V> {
    root: Link<K, V>,
    len: usize,
}

fn is_red<K, V>(h: &Link<K, V>) -> bool {
    matches!(h, Some(n) if n.color == Red)
}

fn left_left_red<K, V>(h: &Node<K, V>) -> bool {
    matches!(&h.left, Some(l) if is_red(&l.left))
}

fn right_left_red<K, V>(h: &Node<K, V>) -> bool {
    matches!(&h.right, Some(r) if is_red(&r.left))
}

/// 오른쪽으로 기운 빨간 링크를 왼쪽으로 돌린다. O(1).
fn rotate_left<K, V>(mut h: Box<Node<K, V>>) -> Box<Node<K, V>> {
    let mut x = h.right.take().expect("오른쪽 자식 필요");
    h.right = x.left.take();
    x.color = h.color;
    h.color = Red;
    x.left = Some(h);
    x
}

/// 왼쪽으로 기운 빨간 링크를 오른쪽으로 돌린다. O(1).
fn rotate_right<K, V>(mut h: Box<Node<K, V>>) -> Box<Node<K, V>> {
    let mut x = h.left.take().expect("왼쪽 자식 필요");
    h.left = x.right.take();
    x.color = h.color;
    h.color = Red;
    x.right = Some(h);
    x
}

fn toggle(c: &mut Color) {
    *c = if *c == Red { Black } else { Red };
}

/// 노드와 두 자식의 색을 뒤집는다(4-노드 분할 또는 결합). O(1).
fn flip_colors<K, V>(h: &mut Node<K, V>) {
    toggle(&mut h.color);
    if let Some(l) = h.left.as_mut() {
        toggle(&mut l.color);
    }
    if let Some(r) = h.right.as_mut() {
        toggle(&mut r.color);
    }
}

/// 올라오면서 좌편향 불변식을 복구한다. O(1).
fn fix_up<K, V>(mut h: Box<Node<K, V>>) -> Box<Node<K, V>> {
    if is_red(&h.right) && !is_red(&h.left) {
        h = rotate_left(h);
    }
    if is_red(&h.left) && left_left_red(&h) {
        h = rotate_right(h);
    }
    if is_red(&h.left) && is_red(&h.right) {
        flip_colors(&mut h);
    }
    h
}

/// 왼쪽 자식을 빨갛게(2-노드가 아니게) 만든다.
fn move_red_left<K, V>(mut h: Box<Node<K, V>>) -> Box<Node<K, V>> {
    flip_colors(&mut h);
    if right_left_red(&h) {
        let r = h.right.take().unwrap();
        h.right = Some(rotate_right(r));
        h = rotate_left(h);
        flip_colors(&mut h);
    }
    h
}

/// 오른쪽 자식을 빨갛게(2-노드가 아니게) 만든다.
fn move_red_right<K, V>(mut h: Box<Node<K, V>>) -> Box<Node<K, V>> {
    flip_colors(&mut h);
    if left_left_red(&h) {
        h = rotate_right(h);
        flip_colors(&mut h);
    }
    h
}

fn insert_at<K: Ord, V>(
    h: Link<K, V>,
    key: K,
    val: V,
    old: &mut Option<V>,
) -> Box<Node<K, V>> {
    let mut h = match h {
        None => {
            return Box::new(Node {
                key,
                val,
                color: Red,
                left: None,
                right: None,
            })
        }
        Some(h) => h,
    };
    match key.cmp(&h.key) {
        Ordering::Less => {
            h.left = Some(insert_at(h.left.take(), key, val, old));
        }
        Ordering::Greater => {
            h.right = Some(insert_at(h.right.take(), key, val, old));
        }
        Ordering::Equal => *old = Some(std::mem::replace(&mut h.val, val)),
    }
    fix_up(h)
}

/// 부분 트리의 최솟값을 떼어 낸다. 반환: (새 부분 트리, 떼어 낸 쌍).
fn delete_min_at<K, V>(mut h: Box<Node<K, V>>) -> (Link<K, V>, (K, V)) {
    if h.left.is_none() {
        // LLRB에서 왼쪽이 비면 오른쪽도 비어 있다.
        let n = *h;
        return (None, (n.key, n.val));
    }
    if !is_red(&h.left) && !left_left_red(&h) {
        h = move_red_left(h);
    }
    let (l, kv) = delete_min_at(h.left.take().unwrap());
    h.left = l;
    (Some(fix_up(h)), kv)
}

/// `key`가 반드시 있는 부분 트리에서 지운다.
fn delete_at<K: Ord, V>(
    mut h: Box<Node<K, V>>,
    key: &K,
    out: &mut Option<V>,
) -> Link<K, V> {
    if *key < h.key {
        if !is_red(&h.left) && !left_left_red(&h) {
            h = move_red_left(h);
        }
        let l = h.left.take().unwrap();
        h.left = delete_at(l, key, out);
    } else {
        if is_red(&h.left) {
            h = rotate_right(h);
        }
        if *key == h.key && h.right.is_none() {
            *out = Some(h.val);
            return None;
        }
        if !is_red(&h.right) && !right_left_red(&h) {
            h = move_red_right(h);
        }
        if *key == h.key {
            let (r, (mk, mv)) = delete_min_at(h.right.take().unwrap());
            h.right = r;
            h.key = mk;
            *out = Some(std::mem::replace(&mut h.val, mv));
        } else {
            let r = h.right.take().unwrap();
            h.right = delete_at(r, key, out);
        }
    }
    Some(fix_up(h))
}

impl<K: Ord, V> Default for Llrb<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> Llrb<K, V> {
    /// 빈 트리. O(1).
    pub fn new() -> Self {
        Llrb { root: None, len: 0 }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가. O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 키로 값을 찾는다. 최악 O(log n), 비교 2 log n 이하.
    pub fn get(&self, key: &K) -> Option<&V> {
        let mut cur = &self.root;
        while let Some(n) = cur {
            match key.cmp(&n.key) {
                Ordering::Less => cur = &n.left,
                Ordering::Greater => cur = &n.right,
                Ordering::Equal => return Some(&n.val),
            }
        }
        None
    }

    /// 삽입. 같은 키가 있으면 값을 바꾸고 옛 값을 돌려준다. O(log n).
    pub fn insert(&mut self, key: K, val: V) -> Option<V> {
        let mut old = None;
        let mut r = insert_at(self.root.take(), key, val, &mut old);
        r.color = Black;
        self.root = Some(r);
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    /// 최솟값을 지운다. O(log n).
    pub fn pop_min(&mut self) -> Option<(K, V)> {
        let mut root = self.root.take()?;
        if !is_red(&root.left) && !is_red(&root.right) {
            root.color = Red;
        }
        let (r, kv) = delete_min_at(root);
        self.root = r;
        if let Some(r) = self.root.as_mut() {
            r.color = Black;
        }
        self.len -= 1;
        Some(kv)
    }

    /// 키를 지우고 값을 돌려준다. O(log n).
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.get(key)?;
        let mut root = self.root.take().unwrap();
        if !is_red(&root.left) && !is_red(&root.right) {
            root.color = Red;
        }
        let mut out = None;
        self.root = delete_at(root, key, &mut out);
        if let Some(r) = self.root.as_mut() {
            r.color = Black;
        }
        self.len -= 1;
        out
    }

    /// 트리 높이(간선 수 + 1). O(n).
    pub fn height(&self) -> usize {
        fn h<K, V>(l: &Link<K, V>) -> usize {
            l.as_ref().map_or(0, |n| 1 + h(&n.left).max(h(&n.right)))
        }
        h(&self.root)
    }

    /// 중위 순회로 키를 모은다. O(n).
    pub fn keys(&self) -> Vec<&K> {
        let mut out = Vec::with_capacity(self.len);
        let mut stack = Vec::new();
        let mut cur = self.root.as_deref();
        loop {
            while let Some(n) = cur {
                stack.push(n);
                cur = n.left.as_deref();
            }
            match stack.pop() {
                None => break,
                Some(n) => {
                    out.push(&n.key);
                    cur = n.right.as_deref();
                }
            }
        }
        out
    }

    /// 불변식 검사: BST 순서, 오른쪽 빨강 없음, 연속 빨강 없음,
    /// 검은 높이 균일. 성공하면 검은 높이를 돌려준다. O(n).
    pub fn check(&self) -> Result<usize, &'static str> {
        if is_red(&self.root) {
            return Err("루트가 빨강");
        }
        fn go<K: Ord, V>(
            l: &Link<K, V>,
            lo: Option<&K>,
            hi: Option<&K>,
        ) -> Result<usize, &'static str> {
            let n = match l {
                None => return Ok(1),
                Some(n) => n,
            };
            if lo.is_some_and(|lo| n.key <= *lo)
                || hi.is_some_and(|hi| n.key >= *hi)
            {
                return Err("BST 순서 위반");
            }
            if is_red(&n.right) {
                return Err("오른쪽 빨간 링크");
            }
            if n.color == Red && is_red(&n.left) {
                return Err("빨강 연속");
            }
            let a = go(&n.left, lo, Some(&n.key))?;
            let b = go(&n.right, Some(&n.key), hi)?;
            if a != b {
                return Err("검은 높이 불일치");
            }
            Ok(a + usize::from(n.color == Black))
        }
        go(&self.root, None, None)
    }
}

impl<K, V> Drop for Llrb<K, V> {
    fn drop(&mut self) {
        // 높이가 O(log n)이므로 재귀 해제도 안전하지만, 습관적으로
        // 명시적 스택을 써서 해제한다.
        let mut stack: Vec<Box<Node<K, V>>> = Vec::new();
        stack.extend(self.root.take());
        while let Some(mut n) = stack.pop() {
            stack.extend(n.left.take());
            stack.extend(n.right.take());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn empty_and_single() {
        let mut t: Llrb<i32, i32> = Llrb::new();
        assert!(t.is_empty());
        assert_eq!(t.remove(&1), None);
        assert_eq!(t.pop_min(), None);
        t.insert(1, 10);
        assert_eq!(t.check(), Ok(2));
        assert_eq!(t.remove(&1), Some(10));
        assert!(t.is_empty());
    }

    #[test]
    fn ascending_insert_stays_shallow() {
        let mut t = Llrb::new();
        let n = 1 << 16;
        for i in 0..n {
            t.insert(i, ());
        }
        t.check().unwrap();
        // 높이 <= 2 log2(n+1)
        assert!(t.height() <= 2 * 17);
    }

    #[test]
    fn random_ops_match_btreemap() {
        let mut rng = Rng::new(19);
        let mut t = Llrb::new();
        let mut m = BTreeMap::new();
        for step in 0..20_000 {
            let k = rng.below(500);
            match rng.below(4) {
                0 | 1 => assert_eq!(t.insert(k, step), m.insert(k, step)),
                2 => assert_eq!(t.remove(&k), m.remove(&k)),
                _ => {
                    let a = t.pop_min().map(|p| p.0);
                    let b = m.pop_first().map(|p| p.0);
                    assert_eq!(a, b);
                }
            }
            assert_eq!(t.get(&k), m.get(&k));
            assert_eq!(t.len(), m.len());
            if step % 97 == 0 {
                t.check().unwrap();
                let ks: Vec<_> = m.keys().collect();
                assert_eq!(t.keys(), ks);
            }
        }
    }
}
