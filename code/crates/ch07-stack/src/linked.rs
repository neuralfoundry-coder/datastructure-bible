//! 연결 리스트 기반 스택. 재할당이 없어 최악 O(1)이다.

struct Node<T> {
    val: T,
    next: Link<T>,
}

type Link<T> = Option<Box<Node<T>>>;

/// 연결 스택. 머리가 곧 스택의 맨 위다.
pub struct LinkedStack<T> {
    head: Link<T>,
    len: usize,
}

impl<T> LinkedStack<T> {
    /// 빈 스택. O(1).
    pub fn new() -> Self {
        LinkedStack { head: None, len: 0 }
    }

    /// 넣는다. 최악 O(1)(할당 1회).
    pub fn push(&mut self, val: T) {
        let next = self.head.take();
        self.head = Some(Box::new(Node { val, next }));
        self.len += 1;
    }

    /// 꺼낸다. 최악 O(1).
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|n| {
            self.head = n.next;
            self.len -= 1;
            n.val
        })
    }

    /// 맨 위. O(1).
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|n| &n.val)
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가. O(1).
    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }
}

impl<T> Default for LinkedStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for LinkedStack<T> {
    /// 기본 Drop은 노드를 재귀로 해제해 긴 스택에서 호출 스택이
    /// 넘친다. 반복문으로 하나씩 끊는다. O(n).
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
    use crate::Rng;

    #[test]
    fn random_against_vec() {
        let mut rng = Rng::new(3);
        let mut s = LinkedStack::new();
        let mut v = Vec::new();
        for _ in 0..50_000 {
            if rng.below(5) < 3 {
                let x = rng.next();
                s.push(x);
                v.push(x);
            } else {
                assert_eq!(s.pop(), v.pop());
            }
            assert_eq!(s.peek(), v.last());
            assert_eq!(s.len(), v.len());
        }
    }

    #[test]
    fn long_drop_no_overflow() {
        let mut s = LinkedStack::new();
        for i in 0..1_000_000u32 {
            s.push(i);
        }
        drop(s);
    }
}
