//! `NonNull`로 만든 이중 연결 리스트(unsafe).
//!
//! 불변식:
//! (I1) 비었으면 head == tail == None, len == 0.
//! (I2) 비지 않았으면 head.prev == None, tail.next == None이고,
//!      모든 노드 a에 대해 a.next == Some(b)이면 b.prev == Some(a).
//! (I3) 모든 노드는 Box::into_raw로 만들어졌고 이 리스트만이
//!      소유한다. 해제는 Box::from_raw로 정확히 한 번 한다.
use std::marker::PhantomData;
use std::ptr::NonNull;

type Ptr<T> = Option<NonNull<Node<T>>>;

struct Node<T> {
    elem: T,
    prev: Ptr<T>,
    next: Ptr<T>,
}

/// 양쪽 끝 삽입·삭제와 커서 편집이 O(1)인 리스트.
pub struct DList<T> {
    head: Ptr<T>,
    tail: Ptr<T>,
    len: usize,
    // T를 소유함을 drop 검사기에 알린다.
    _own: PhantomData<Box<Node<T>>>,
}

impl<T> Default for DList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> DList<T> {
    /// 빈 리스트.
    pub fn new() -> Self {
        DList {
            head: None,
            tail: None,
            len: 0,
            _own: PhantomData,
        }
    }

    /// 길이. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지 여부.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn alloc(elem: T) -> NonNull<Node<T>> {
        let b = Box::new(Node {
            elem,
            prev: None,
            next: None,
        });
        // SAFETY: Box::into_raw는 널이 아니다.
        unsafe { NonNull::new_unchecked(Box::into_raw(b)) }
    }

    /// 앞에 넣는다. O(1).
    pub fn push_front(&mut self, elem: T) {
        let n = Self::alloc(elem);
        // SAFETY: n은 방금 만든 유일한 노드, head는 (I3)로 유효.
        unsafe {
            (*n.as_ptr()).next = self.head;
            match self.head {
                Some(h) => (*h.as_ptr()).prev = Some(n),
                None => self.tail = Some(n),
            }
        }
        self.head = Some(n);
        self.len += 1;
    }

    /// 뒤에 넣는다. O(1).
    pub fn push_back(&mut self, elem: T) {
        let n = Self::alloc(elem);
        // SAFETY: push_front와 대칭.
        unsafe {
            (*n.as_ptr()).prev = self.tail;
            match self.tail {
                Some(t) => (*t.as_ptr()).next = Some(n),
                None => self.head = Some(n),
            }
        }
        self.tail = Some(n);
        self.len += 1;
    }

    /// 노드 `n`을 사슬에서 떼어 내 원소를 돌려준다. O(1).
    ///
    /// # Safety
    /// `n`은 이 리스트에 속한 살아 있는 노드여야 한다.
    unsafe fn unlink(&mut self, n: NonNull<Node<T>>) -> T {
        // SAFETY: 호출자 보장 + (I3). 소유권을 Box로 되찾는다.
        let node = unsafe { Box::from_raw(n.as_ptr()) };
        // SAFETY: 이웃 노드는 (I2)에 따라 유효하다.
        unsafe {
            match node.prev {
                Some(p) => (*p.as_ptr()).next = node.next,
                None => self.head = node.next,
            }
            match node.next {
                Some(q) => (*q.as_ptr()).prev = node.prev,
                None => self.tail = node.prev,
            }
        }
        self.len -= 1;
        node.elem
    }

    /// 앞에서 꺼낸다. O(1).
    pub fn pop_front(&mut self) -> Option<T> {
        // SAFETY: head는 이 리스트의 노드다.
        self.head.map(|h| unsafe { self.unlink(h) })
    }

    /// 뒤에서 꺼낸다. O(1).
    pub fn pop_back(&mut self) -> Option<T> {
        // SAFETY: tail은 이 리스트의 노드다.
        self.tail.map(|t| unsafe { self.unlink(t) })
    }

    /// 맨 앞 원소.
    pub fn front(&self) -> Option<&T> {
        // SAFETY: &self 동안 노드는 살아 있고 변경되지 않는다.
        self.head.map(|h| unsafe { &(*h.as_ptr()).elem })
    }

    /// 맨 뒤 원소.
    pub fn back(&self) -> Option<&T> {
        // SAFETY: front와 같다.
        self.tail.map(|t| unsafe { &(*t.as_ptr()).elem })
    }

    /// 앞에서 뒤로 반복자.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            cur: self.head,
            left: self.len,
            _b: PhantomData,
        }
    }

    /// 조건을 만족하는 원소를 모두 지운다. O(n).
    pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut keep: F) {
        let mut cur = self.head;
        while let Some(n) = cur {
            // SAFETY: n은 살아 있는 노드. 지우기 전에 next를
            // 읽어 두므로 해제된 노드를 다시 만지지 않는다.
            unsafe {
                cur = (*n.as_ptr()).next;
                if !keep(&(*n.as_ptr()).elem) {
                    self.unlink(n);
                }
            }
        }
    }

    /// 다른 리스트를 뒤에 이어 붙인다. O(1).
    pub fn append(&mut self, other: &mut DList<T>) {
        match (self.tail, other.head) {
            (_, None) => return,
            (None, _) => std::mem::swap(self, other),
            (Some(t), Some(h)) => {
                // SAFETY: 두 노드 모두 각 리스트의 유효한 끝 노드.
                unsafe {
                    (*t.as_ptr()).next = Some(h);
                    (*h.as_ptr()).prev = Some(t);
                }
                self.tail = other.tail;
                self.len += other.len;
                other.head = None;
                other.tail = None;
                other.len = 0;
            }
        }
    }

    /// 불변식 (I1), (I2)를 검사한다(테스트용). O(n).
    pub fn check(&self) -> bool {
        let mut count = 0;
        let mut prev: Ptr<T> = None;
        let mut cur = self.head;
        while let Some(n) = cur {
            // SAFETY: 읽기만 한다.
            unsafe {
                if (*n.as_ptr()).prev != prev {
                    return false;
                }
                prev = cur;
                cur = (*n.as_ptr()).next;
            }
            count += 1;
        }
        prev == self.tail && count == self.len
    }
}

impl<T> Drop for DList<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

/// 공유 반복자.
pub struct Iter<'a, T> {
    cur: Ptr<T>,
    left: usize,
    _b: PhantomData<&'a T>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.cur.map(|n| {
            self.left -= 1;
            // SAFETY: 'a 동안 리스트가 공유 대여되어 있다.
            unsafe {
                self.cur = (*n.as_ptr()).next;
                &(*n.as_ptr()).elem
            }
        })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

// SAFETY: DList<T>는 T를 독점 소유하므로 LinkedList와 같은 조건.
unsafe impl<T: Send> Send for DList<T> {}
unsafe impl<T: Sync> Sync for DList<T> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::collections::VecDeque;

    #[test]
    fn ends_and_append() {
        let mut a = DList::new();
        a.push_back(2);
        a.push_front(1);
        let mut b = DList::new();
        b.push_back(3);
        b.push_back(4);
        a.append(&mut b);
        assert!(a.check() && b.check() && b.is_empty());
        assert_eq!(a.iter().copied().collect::<Vec<_>>(), [1, 2, 3, 4]);
        a.retain(|&x| x % 2 == 0);
        assert!(a.check());
        assert_eq!((a.front(), a.back()), (Some(&2), Some(&4)));
    }

    #[test]
    fn random_vs_vecdeque() {
        let mut rng = XorShift(2024);
        let mut l = DList::new();
        let mut d = VecDeque::new();
        for step in 0..30_000 {
            let x = rng.below(100);
            match rng.below(6) {
                0 => {
                    l.push_front(x);
                    d.push_front(x);
                }
                1 | 2 => {
                    l.push_back(x);
                    d.push_back(x);
                }
                3 => assert_eq!(l.pop_front(), d.pop_front()),
                4 => assert_eq!(l.pop_back(), d.pop_back()),
                _ => {
                    l.retain(|&y| y != x);
                    d.retain(|&y| y != x);
                }
            }
            assert_eq!(l.len(), d.len());
            if step % 500 == 0 {
                assert!(l.check());
                assert!(l.iter().eq(d.iter()));
            }
        }
    }

    #[test]
    fn drops_every_node() {
        use std::rc::Rc;
        let t = Rc::new(());
        {
            let mut l = DList::new();
            for _ in 0..1000 {
                l.push_back(Rc::clone(&t));
            }
            l.pop_back();
        }
        assert_eq!(Rc::strong_count(&t), 1);
    }
}
