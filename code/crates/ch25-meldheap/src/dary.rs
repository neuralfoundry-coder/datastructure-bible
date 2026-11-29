//! d-진 힙(d-ary heap). 배열 하나에 완전 d-진 트리를 담는다.
//! 노드 i의 자식은 d*i+1 ..= d*i+d, 부모는 (i-1)/d.

use crate::MinQueue;

/// `D`개 자식을 가진 최소 힙.
///
/// - push: O(log_D n) 비교
/// - pop: O(D log_D n) 비교
/// - from_vec: O(n)
pub struct DaryHeap<T: Ord, const D: usize> {
    data: Vec<T>,
}

impl<T: Ord, const D: usize> Default for DaryHeap<T, D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord, const D: usize> DaryHeap<T, D> {
    /// 빈 힙. `D < 2`이면 패닉한다.
    pub fn new() -> Self {
        assert!(D >= 2, "D는 2 이상이어야 한다");
        Self { data: Vec::new() }
    }

    /// 벡터를 제자리에서 힙으로 만든다. O(n).
    pub fn from_vec(data: Vec<T>) -> Self {
        assert!(D >= 2, "D는 2 이상이어야 한다");
        let mut h = Self { data };
        let n = h.data.len();
        if n > 1 {
            // 마지막 내부 노드부터 뿌리까지 아래로 거른다.
            for i in (0..=(n - 2) / D).rev() {
                h.sift_down(i);
            }
        }
        h
    }

    fn sift_up(&mut self, mut i: usize) {
        while i > 0 {
            let p = (i - 1) / D;
            if self.data[i] < self.data[p] {
                self.data.swap(i, p);
                i = p;
            } else {
                break;
            }
        }
    }

    fn sift_down(&mut self, mut i: usize) {
        let n = self.data.len();
        loop {
            let first = D * i + 1;
            if first >= n {
                break;
            }
            let last = (first + D).min(n);
            // D개 자식 중 가장 작은 것을 찾는다: D-1번 비교.
            let mut m = first;
            for c in first + 1..last {
                if self.data[c] < self.data[m] {
                    m = c;
                }
            }
            if self.data[m] < self.data[i] {
                self.data.swap(m, i);
                i = m;
            } else {
                break;
            }
        }
    }
}

impl<T: Ord, const D: usize> MinQueue<T> for DaryHeap<T, D> {
    fn push(&mut self, x: T) {
        self.data.push(x);
        self.sift_up(self.data.len() - 1);
    }

    fn pop(&mut self) -> Option<T> {
        if self.data.is_empty() {
            return None;
        }
        // 마지막 원소를 뿌리로 옮기고 아래로 거른다.
        let top = self.data.swap_remove(0);
        if !self.data.is_empty() {
            self.sift_down(0);
        }
        Some(top)
    }

    fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    fn len(&self) -> usize {
        self.data.len()
    }
}
