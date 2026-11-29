//! 스택 ADT: 배열 표현과 연결 표현.

/// 스택(stack) 추상 자료형. 후입선출(LIFO).
///
/// 공리: `push(x)` 뒤의 `pop()`은 `Some(x)`이고 스택은 원래대로
/// 돌아온다. 빈 스택의 `pop()`과 `peek()`은 `None`이다.
pub trait Stack<T> {
    /// 빈 스택.
    fn new() -> Self;
    /// 맨 위에 넣는다.
    fn push(&mut self, x: T);
    /// 맨 위를 꺼낸다.
    fn pop(&mut self) -> Option<T>;
    /// 맨 위를 들여다본다.
    fn peek(&self) -> Option<&T>;
    /// 원소 개수.
    fn len(&self) -> usize;
    /// 비었는지.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// `Vec`으로 표현한 스택. `push`는 분할상환 O(1), 나머지 O(1).
#[derive(Debug, Default)]
pub struct VecStack<T>(Vec<T>);

impl<T> Stack<T> for VecStack<T> {
    fn new() -> Self {
        Self(Vec::new())
    }
    fn push(&mut self, x: T) {
        self.0.push(x);
    }
    fn pop(&mut self) -> Option<T> {
        self.0.pop()
    }
    fn peek(&self) -> Option<&T> {
        self.0.last()
    }
    fn len(&self) -> usize {
        self.0.len()
    }
}

struct Node<T> {
    val: T,
    next: Option<Box<Node<T>>>,
}

/// 단일 연결 리스트로 표현한 스택. 모든 연산 최악 O(1).
///
/// 표현 불변식: `len`은 `head`에서 닿는 노드 수와 같다.
pub struct LinkedStack<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> Stack<T> for LinkedStack<T> {
    fn new() -> Self {
        Self { head: None, len: 0 }
    }
    fn push(&mut self, x: T) {
        let next = self.head.take();
        self.head = Some(Box::new(Node { val: x, next }));
        self.len += 1;
    }
    fn pop(&mut self) -> Option<T> {
        self.head.take().map(|n| {
            self.head = n.next;
            self.len -= 1;
            n.val
        })
    }
    fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|n| &n.val)
    }
    fn len(&self) -> usize {
        self.len
    }
}

impl<T> Drop for LinkedStack<T> {
    /// 반복으로 해제한다. 기본 재귀 해제는 긴 리스트에서
    /// 호출 스택을 넘칠 수 있다(2장 참고). O(n).
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut n) = cur {
            cur = n.next.take();
        }
    }
}

/// 괄호 짝 검사: 어떤 스택 구현이든 받는다. O(n).
pub fn balanced<S: Stack<char>>(s: &str) -> bool {
    let mut st = S::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => st.push(c),
            ')' | ']' | '}' => {
                let want = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if st.pop() != Some(want) {
                    return false;
                }
            }
            _ => {}
        }
    }
    st.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    fn agrees_with_vec<S: Stack<u64>>(seed: u64) {
        let mut rng = XorShift(seed);
        let mut mine = S::new();
        let mut model: Vec<u64> = Vec::new();
        for _ in 0..10_000 {
            if rng.below(5) < 3 {
                let x = rng.next();
                mine.push(x);
                model.push(x);
            } else {
                assert_eq!(mine.pop(), model.pop());
            }
            assert_eq!(mine.peek(), model.last());
            assert_eq!(mine.len(), model.len());
        }
    }

    #[test]
    fn vec_stack_matches_model() {
        agrees_with_vec::<VecStack<u64>>(7);
    }

    #[test]
    fn linked_stack_matches_model() {
        agrees_with_vec::<LinkedStack<u64>>(11);
    }

    #[test]
    fn empty_pop_is_none() {
        let mut s: LinkedStack<i32> = Stack::new();
        assert_eq!(s.pop(), None);
        assert_eq!(s.peek(), None);
    }

    #[test]
    fn brackets() {
        assert!(balanced::<VecStack<char>>("{[()()]}"));
        assert!(!balanced::<LinkedStack<char>>("([)]"));
        assert!(!balanced::<VecStack<char>>("(("));
        assert!(balanced::<LinkedStack<char>>(""));
    }

    #[test]
    fn long_linked_stack_drops() {
        let mut s: LinkedStack<u32> = Stack::new();
        for i in 0..1_000_000 {
            s.push(i);
        }
        drop(s);
    }
}
