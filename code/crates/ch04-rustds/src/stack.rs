//! `Box`로 만든 단일 연결 스택. 노드는 정확히 한 소유자를 가진다.

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}

/// 소유권만으로 만든 LIFO 스택.
pub struct Stack<T> {
    head: Link<T>,
    len: usize,
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Stack<T> {
    /// 빈 스택. O(1).
    pub fn new() -> Self {
        Stack { head: None, len: 0 }
    }

    /// 원소 개수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지 여부. O(1).
    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    /// 맨 위에 넣는다. O(1).
    pub fn push(&mut self, elem: T) {
        // take()로 head를 잠시 None으로 바꿔 소유권을 꺼낸다.
        let next = self.head.take();
        self.head = Some(Box::new(Node { elem, next }));
        self.len += 1;
    }

    /// 맨 위를 꺼낸다. O(1).
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.len -= 1;
            node.elem
        })
    }

    /// 맨 위를 빌려 본다. O(1).
    pub fn peek(&self) -> Option<&T> {
        self.head.as_deref().map(|n| &n.elem)
    }

    /// 맨 위를 가변으로 빌린다. O(1).
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_deref_mut().map(|n| &mut n.elem)
    }

    /// 위에서 아래로 공유 반복자. 전체 O(n).
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }

    /// 위에서 아래로 가변 반복자. 전체 O(n).
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            next: self.head.as_deref_mut(),
        }
    }
}

/// 재귀 소멸을 피하는 반복적 Drop. 길이 n에 스택 O(1).
impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}

/// 공유 반복자: 수명 'a 동안 스택을 빌린다.
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.elem
        })
    }
}

/// 가변 반복자: 각 원소를 한 번씩만 내준다.
pub struct IterMut<'a, T> {
    next: Option<&'a mut Node<T>>,
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;
    fn next(&mut self) -> Option<&'a mut T> {
        self.next.take().map(|node| {
            self.next = node.next.as_deref_mut();
            &mut node.elem
        })
    }
}

/// 소비 반복자.
pub struct IntoIter<T>(Stack<T>);

impl<T> Iterator for IntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.pop()
    }
}

impl<T> IntoIterator for Stack<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;
    fn into_iter(self) -> IntoIter<T> {
        IntoIter(self)
    }
}

impl<T> FromIterator<T> for Stack<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let mut s = Stack::new();
        for x in it {
            s.push(x);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn basics() {
        let mut s = Stack::new();
        assert_eq!(s.pop(), None);
        s.push(1);
        s.push(2);
        assert_eq!(s.peek(), Some(&2));
        *s.peek_mut().unwrap() = 20;
        assert_eq!(s.iter().copied().collect::<Vec<_>>(), [20, 1]);
        for x in s.iter_mut() {
            *x += 1;
        }
        assert_eq!(s.pop(), Some(21));
        assert_eq!(s.pop(), Some(2));
        assert!(s.is_empty());
    }

    #[test]
    fn long_drop_does_not_overflow() {
        let s: Stack<u32> = (0..1_000_000).collect();
        assert_eq!(s.len(), 1_000_000);
        drop(s);
    }

    #[test]
    fn random_ops_match_vec() {
        let mut rng = XorShift(0x9e37_79b9_7f4a_7c15);
        let mut s = Stack::new();
        let mut v = Vec::new();
        for _ in 0..20_000 {
            match rng.below(3) {
                0 | 1 => {
                    let x = rng.next();
                    s.push(x);
                    v.push(x);
                }
                _ => assert_eq!(s.pop(), v.pop()),
            }
            assert_eq!(s.len(), v.len());
            assert_eq!(s.peek(), v.last());
        }
        let rev: Vec<u64> = v.iter().rev().copied().collect();
        assert_eq!(s.into_iter().collect::<Vec<_>>(), rev);
    }
}
