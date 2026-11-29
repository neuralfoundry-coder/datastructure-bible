//! 두 영속 리스트로 만든 영속 큐(배치 큐, batched queue).

use crate::plist::List;

/// front에서 꺼내고 rear에 넣는다. front가 비면 rear를 뒤집는다.
///
/// 한 버전만 쓰면 분할 상환 O(1)이다. 같은 옛 버전에서 거듭
/// pop하면 뒤집기가 반복되어 최악 O(n)이 될 수 있다(본문 참고).
pub struct Queue<T> {
    front: List<T>,
    rear: List<T>,
}

impl<T> Clone for Queue<T> {
    fn clone(&self) -> Self {
        Queue {
            front: self.front.clone(),
            rear: self.rear.clone(),
        }
    }
}

impl<T: Clone> Default for Queue<T> {
    fn default() -> Self {
        Queue {
            front: List::new(),
            rear: List::new(),
        }
    }
}

impl<T: Clone> Queue<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.front.len() + self.rear.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 불변식: front가 비었으면 rear도 비었다.
    fn check(front: List<T>, rear: List<T>) -> Self {
        if front.is_empty() {
            Queue {
                front: rear.reversed(),
                rear: List::new(),
            }
        } else {
            Queue { front, rear }
        }
    }

    /// 뒤에 넣은 새 버전.
    pub fn push(&self, x: T) -> Self {
        Self::check(self.front.clone(), self.rear.push(x))
    }

    /// 맨 앞 원소.
    pub fn peek(&self) -> Option<&T> {
        self.front.peek()
    }

    /// 맨 앞을 뺀 새 버전.
    pub fn pop(&self) -> Option<Self> {
        let f = self.front.pop()?;
        Some(Self::check(f, self.rear.clone()))
    }

    /// 앞에서부터 원소를 모은다. O(n).
    pub fn to_vec(&self) -> Vec<T> {
        let mut v: Vec<T> = self.front.iter().cloned().collect();
        let mut r: Vec<T> = self.rear.iter().cloned().collect();
        r.reverse();
        v.extend(r);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::VecDeque;

    #[test]
    fn fifo_order() {
        let mut q = Queue::new();
        for i in 0..10 {
            q = q.push(i);
        }
        let mut out = vec![];
        while let Some(&x) = q.peek() {
            out.push(x);
            q = q.pop().unwrap();
        }
        assert_eq!(out, (0..10).collect::<Vec<_>>());
        assert!(q.pop().is_none());
    }

    #[test]
    fn random_versions_vs_vecdeque() {
        let mut rng = Rng(5);
        let mut vers: Vec<(Queue<u64>, VecDeque<u64>)> =
            vec![(Queue::new(), VecDeque::new())];
        for _ in 0..3000 {
            let i = rng.below(vers.len() as u64) as usize;
            let (q, d) = (vers[i].0.clone(), vers[i].1.clone());
            if rng.below(2) == 0 && !d.is_empty() {
                let mut d2 = d.clone();
                let x = d2.pop_front();
                assert_eq!(q.peek().copied(), x);
                vers.push((q.pop().unwrap(), d2));
            } else {
                let x = rng.below(1000);
                let mut d2 = d.clone();
                d2.push_back(x);
                vers.push((q.push(x), d2));
            }
        }
        for (q, d) in &vers {
            assert_eq!(q.to_vec(), d.iter().copied().collect::<Vec<_>>());
        }
    }
}
