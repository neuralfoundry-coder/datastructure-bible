//! 스택 두 개로 만든 큐. 분할상환 O(1)의 고전 예제이며,
//! 함수형 언어의 "뱅커스 큐"의 출발점이다.

/// `inbox`에 넣고 `outbox`에서 꺼낸다. outbox가 비면 inbox를
/// 통째로 뒤집어 옮긴다.
pub struct TwoStackQueue<T> {
    inbox: Vec<T>,
    outbox: Vec<T>,
}

impl<T> TwoStackQueue<T> {
    /// 빈 큐.
    pub fn new() -> Self {
        TwoStackQueue {
            inbox: Vec::new(),
            outbox: Vec::new(),
        }
    }

    /// 넣는다. 최악 O(1) 분할상환.
    pub fn enqueue(&mut self, x: T) {
        self.inbox.push(x);
    }

    /// 꺼낸다. 분할상환 O(1), 최악 O(n).
    /// 각 원소는 inbox→outbox로 정확히 한 번 옮겨진다.
    pub fn dequeue(&mut self) -> Option<T> {
        if self.outbox.is_empty() {
            while let Some(x) = self.inbox.pop() {
                self.outbox.push(x);
            }
        }
        self.outbox.pop()
    }

    /// 원소 수.
    pub fn len(&self) -> usize {
        self.inbox.len() + self.outbox.len()
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> Default for TwoStackQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::VecDeque;

    #[test]
    fn random_against_vecdeque() {
        let mut rng = Rng::new(17);
        let mut q = TwoStackQueue::new();
        let mut v = VecDeque::new();
        for _ in 0..100_000 {
            if rng.below(2) == 0 {
                let x = rng.next();
                q.enqueue(x);
                v.push_back(x);
            } else {
                assert_eq!(q.dequeue(), v.pop_front());
            }
            assert_eq!(q.len(), v.len());
        }
    }
}
