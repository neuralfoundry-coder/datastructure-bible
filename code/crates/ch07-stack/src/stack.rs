//! 배열 기반 스택. 저장소를 직접 두 배로 키워 분할상환 O(1)을 보인다.

/// 배열 스택. 칸은 `Option<T>`로 두어 unsafe 없이 구현한다.
pub struct ArrayStack<T> {
    buf: Box<[Option<T>]>,
    len: usize,
}

impl<T> ArrayStack<T> {
    /// 빈 스택. 할당하지 않는다. O(1).
    pub fn new() -> Self {
        ArrayStack {
            buf: Box::new([]),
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

    /// 현재 용량. O(1).
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    fn grow(&mut self) {
        let new_cap = (self.buf.len() * 2).max(4);
        let mut nb: Vec<Option<T>> = Vec::with_capacity(new_cap);
        for slot in self.buf.iter_mut() {
            nb.push(slot.take());
        }
        nb.resize_with(new_cap, || None);
        self.buf = nb.into_boxed_slice();
    }

    /// 맨 위에 넣는다. 분할상환 O(1), 최악 O(n)(재할당 때).
    pub fn push(&mut self, x: T) {
        if self.len == self.buf.len() {
            self.grow();
        }
        self.buf[self.len] = Some(x);
        self.len += 1;
    }

    /// 맨 위를 꺼낸다. 비었으면 `None`. O(1).
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        self.buf[self.len].take()
    }

    /// 맨 위를 들여다본다. O(1).
    pub fn peek(&self) -> Option<&T> {
        if self.len == 0 {
            None
        } else {
            self.buf[self.len - 1].as_ref()
        }
    }
}

impl<T> Default for ArrayStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// 상한이 있는 스택. 넘치면 값을 돌려주며 거절한다(DoS 방어).
pub struct BoundedStack<T> {
    inner: ArrayStack<T>,
    limit: usize,
}

impl<T> BoundedStack<T> {
    /// 최대 `limit`개까지 담는 스택.
    pub fn with_limit(limit: usize) -> Self {
        BoundedStack {
            inner: ArrayStack::new(),
            limit,
        }
    }

    /// 꽉 찼으면 `Err(x)`로 돌려준다. O(1) 분할상환.
    pub fn try_push(&mut self, x: T) -> Result<(), T> {
        if self.inner.len() >= self.limit {
            return Err(x);
        }
        self.inner.push(x);
        Ok(())
    }

    /// 맨 위를 꺼낸다. O(1).
    pub fn pop(&mut self) -> Option<T> {
        self.inner.pop()
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// 비었는가. O(1).
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

/// 최솟값을 O(1)에 알려 주는 스택. 각 칸에 "여기까지의 최솟값"을
/// 함께 저장한다.
pub struct MinStack<T: Ord + Clone> {
    items: ArrayStack<(T, T)>,
}

impl<T: Ord + Clone> MinStack<T> {
    /// 빈 최소 스택.
    pub fn new() -> Self {
        MinStack {
            items: ArrayStack::new(),
        }
    }

    /// 넣는다. O(1) 분할상환.
    pub fn push(&mut self, x: T) {
        let m = match self.items.peek() {
            Some((_, m)) if *m < x => m.clone(),
            _ => x.clone(),
        };
        self.items.push((x, m));
    }

    /// 꺼낸다. O(1).
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop().map(|(x, _)| x)
    }

    /// 현재 최솟값. O(1).
    pub fn min(&self) -> Option<&T> {
        self.items.peek().map(|(_, m)| m)
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 비었는가. O(1).
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T: Ord + Clone> Default for MinStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn empty_edges() {
        let mut s: ArrayStack<i32> = ArrayStack::new();
        assert!(s.is_empty());
        assert_eq!(s.pop(), None);
        assert_eq!(s.peek(), None);
        assert_eq!(s.capacity(), 0);
        s.push(1);
        assert_eq!(s.capacity(), 4);
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn random_against_vec() {
        let mut rng = Rng::new(7);
        let mut s = ArrayStack::new();
        let mut v = Vec::new();
        for _ in 0..100_000 {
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
    }

    #[test]
    fn bounded_rejects() {
        let mut b = BoundedStack::with_limit(2);
        assert!(b.try_push(1).is_ok());
        assert!(b.try_push(2).is_ok());
        assert_eq!(b.try_push(3), Err(3));
        assert_eq!(b.pop(), Some(2));
        assert!(b.try_push(4).is_ok());
        assert_eq!(b.len(), 2);
    }

    #[test]
    fn min_stack_random() {
        let mut rng = Rng::new(99);
        let mut s = MinStack::new();
        let mut v: Vec<u64> = Vec::new();
        for _ in 0..20_000 {
            if rng.below(2) == 0 {
                let x = rng.below(1000);
                s.push(x);
                v.push(x);
            } else {
                assert_eq!(s.pop(), v.pop());
            }
            assert_eq!(s.min(), v.iter().min());
        }
    }

    #[test]
    fn drops_every_element() {
        use std::rc::Rc;
        let tok = Rc::new(());
        {
            let mut s = ArrayStack::new();
            for _ in 0..100 {
                s.push(Rc::clone(&tok));
            }
            s.pop();
        }
        assert_eq!(Rc::strong_count(&tok), 1);
    }
}
