//! 영속 리스트. 꼬리를 `Rc`로 공유하므로 push/pop이 O(1)이다.

use std::rc::Rc;

struct Node<T> {
    val: T,
    len: usize,
    next: Option<Rc<Node<T>>>,
}

/// 불변 단일 연결 리스트(영속 스택).
pub struct List<T> {
    head: Option<Rc<Node<T>>>,
}

impl<T> Clone for List<T> {
    /// O(1): 머리 포인터의 참조 횟수만 늘린다.
    fn clone(&self) -> Self {
        List {
            head: self.head.clone(),
        }
    }
}

impl<T> Default for List<T> {
    fn default() -> Self {
        List { head: None }
    }
}

impl<T> List<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// 길이. O(1)(노드에 저장).
    pub fn len(&self) -> usize {
        self.head.as_ref().map_or(0, |n| n.len)
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    /// 새 머리를 붙인 새 버전. 원래 버전은 그대로다. O(1).
    pub fn push(&self, val: T) -> Self {
        let len = self.len() + 1;
        let next = self.head.clone();
        List {
            head: Some(Rc::new(Node { val, len, next })),
        }
    }

    /// 머리 원소 참조. O(1).
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|n| &n.val)
    }

    /// 머리를 뗀 새 버전. O(1).
    pub fn pop(&self) -> Option<Self> {
        self.head.as_ref().map(|n| List {
            head: n.next.clone(),
        })
    }

    /// 두 버전이 같은 노드를 가리키는가(구조 공유 확인용).
    pub fn ptr_eq(&self, other: &Self) -> bool {
        match (&self.head, &other.head) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            cur: self.head.as_deref(),
        }
    }
}

impl<T: Clone> List<T> {
    /// 뒤집은 새 리스트. O(n).
    pub fn reversed(&self) -> Self {
        let mut out = List::new();
        for x in self.iter() {
            out = out.push(x.clone());
        }
        out
    }
}

impl<T> Drop for List<T> {
    /// 재귀 해제는 긴 리스트에서 스택을 넘친다.
    /// 유일 소유한 노드만 반복문으로 하나씩 떼어 낸다.
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(rc) = cur {
            match Rc::try_unwrap(rc) {
                Ok(mut node) => cur = node.next.take(),
                Err(_) => break, // 다른 버전이 공유 중: 거기서 멈춘다
            }
        }
    }
}

pub struct Iter<'a, T> {
    cur: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.cur.map(|n| {
            self.cur = n.next.as_deref();
            &n.val
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn versions_are_independent() {
        let a = List::new().push(1).push(2);
        let b = a.push(3);
        let c = a.pop().unwrap().push(9);
        assert_eq!(a.iter().copied().collect::<Vec<_>>(), [2, 1]);
        assert_eq!(b.iter().copied().collect::<Vec<_>>(), [3, 2, 1]);
        assert_eq!(c.iter().copied().collect::<Vec<_>>(), [9, 1]);
        assert!(b.pop().unwrap().ptr_eq(&a));
    }

    #[test]
    fn long_list_drop_no_overflow() {
        let mut l = List::new();
        for i in 0..1_000_000 {
            l = l.push(i);
        }
        assert_eq!(l.len(), 1_000_000);
        drop(l);
    }

    #[test]
    fn random_versions_vs_vec() {
        let mut rng = Rng(77);
        let mut vers: Vec<(List<u64>, Vec<u64>)> =
            vec![(List::new(), vec![])];
        for _ in 0..3000 {
            let i = rng.below(vers.len() as u64) as usize;
            let (l, v) = (vers[i].0.clone(), vers[i].1.clone());
            if rng.below(3) == 0 && !v.is_empty() {
                let mut v2 = v.clone();
                v2.pop();
                vers.push((l.pop().unwrap(), v2));
            } else {
                let x = rng.next();
                let mut v2 = v.clone();
                v2.push(x);
                vers.push((l.push(x), v2));
            }
        }
        for (l, v) in &vers {
            let got: Vec<u64> = l.iter().copied().collect();
            let want: Vec<u64> = v.iter().rev().copied().collect();
            assert_eq!(got, want);
            assert_eq!(l.len(), v.len());
        }
    }
}
