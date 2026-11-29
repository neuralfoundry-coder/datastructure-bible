//! `Option<Box<Node>>`로 만든 단일 연결 리스트.

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}

/// 앞쪽 삽입·삭제가 O(1)인 단일 연결 리스트.
pub struct SList<T> {
    head: Link<T>,
    len: usize,
}

impl<T> Default for SList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> SList<T> {
    /// 빈 리스트.
    pub fn new() -> Self {
        SList { head: None, len: 0 }
    }

    /// 길이. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지 여부.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 앞에 넣는다. O(1).
    pub fn push_front(&mut self, elem: T) {
        let next = self.head.take();
        self.head = Some(Box::new(Node { elem, next }));
        self.len += 1;
    }

    /// 앞에서 꺼낸다. O(1).
    pub fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|n| {
            self.head = n.next;
            self.len -= 1;
            n.elem
        })
    }

    /// 맨 앞 원소.
    pub fn front(&self) -> Option<&T> {
        self.head.as_deref().map(|n| &n.elem)
    }

    /// 제자리 뒤집기: 포인터 세 개(prev, cur, next). O(n).
    pub fn reverse(&mut self) {
        let mut prev: Link<T> = None;
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take(); // next 보관
            node.next = prev; // 화살표 뒤집기
            prev = Some(node); // 한 칸 전진
        }
        self.head = prev;
    }

    /// 조건을 만족하는 첫 원소를 지운다. O(n).
    /// "링크에 대한 가변 참조"를 커서로 쓰는 관용구.
    pub fn remove_first<F: FnMut(&T) -> bool>(
        &mut self,
        mut pred: F,
    ) -> Option<T> {
        let mut link = &mut self.head;
        loop {
            match link {
                None => return None,
                Some(node) if pred(&node.elem) => {
                    let mut node = link.take().unwrap();
                    *link = node.next.take();
                    self.len -= 1;
                    return Some(node.elem);
                }
                Some(node) => link = &mut node.next,
            }
        }
    }

    /// 앞에서 뒤로 반복자.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut next = self.head.as_deref();
        std::iter::from_fn(move || {
            next.map(|n| {
                next = n.next.as_deref();
                &n.elem
            })
        })
    }

    /// 중간 노드(길이 짝수면 뒤쪽 중간). 토끼와 거북이. O(n).
    pub fn middle(&self) -> Option<&T> {
        let mut slow = self.head.as_deref()?;
        let mut fast = self.head.as_deref();
        while let Some(f) = fast.and_then(|f| f.next.as_deref()) {
            fast = f.next.as_deref();
            slow = slow.next.as_deref().unwrap();
        }
        Some(&slow.elem)
    }
}

impl<T> Drop for SList<T> {
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut n) = cur {
            cur = n.next.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::VecDeque;

    fn from(v: &[i32]) -> SList<i32> {
        let mut l = SList::new();
        for &x in v.iter().rev() {
            l.push_front(x);
        }
        l
    }

    #[test]
    fn reverse_and_middle() {
        let mut l = from(&[1, 2, 3, 4, 5]);
        assert_eq!(l.middle(), Some(&3));
        l.reverse();
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), [5, 4, 3, 2, 1]);
        assert_eq!(from(&[1, 2, 3, 4]).middle(), Some(&3));
        assert_eq!(from(&[]).middle(), None);
        let mut e = from(&[]);
        e.reverse();
        assert!(e.is_empty());
    }

    #[test]
    fn remove_first_cases() {
        let mut l = from(&[1, 2, 3, 2]);
        assert_eq!(l.remove_first(|&x| x == 2), Some(2));
        assert_eq!(l.remove_first(|&x| x == 1), Some(1));
        assert_eq!(l.remove_first(|&x| x == 9), None);
        assert_eq!(l.iter().copied().collect::<Vec<_>>(), [3, 2]);
        assert_eq!(l.len(), 2);
    }

    #[test]
    fn random_vs_vecdeque() {
        let mut rng = XorShift(77);
        let mut l = SList::new();
        let mut d = VecDeque::new();
        for _ in 0..20_000 {
            match rng.below(5) {
                0 | 1 => {
                    let x = rng.below(50) as i32;
                    l.push_front(x);
                    d.push_front(x);
                }
                2 => assert_eq!(l.pop_front(), d.pop_front()),
                3 => {
                    let k = rng.below(50) as i32;
                    let got = l.remove_first(|&x| x == k);
                    let pos = d.iter().position(|&x| x == k);
                    assert_eq!(got, pos.and_then(|i| d.remove(i)));
                }
                _ => {
                    l.reverse();
                    d.make_contiguous().reverse();
                }
            }
            assert_eq!(l.len(), d.len());
            assert_eq!(l.front(), d.front());
        }
        assert!(l.iter().eq(d.iter()));
    }

    #[test]
    fn long_list_drop() {
        let mut l = SList::new();
        for i in 0..1_000_000 {
            l.push_front(i);
        }
    }
}
