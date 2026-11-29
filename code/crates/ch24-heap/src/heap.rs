//! 배열로 표현한 이진 힙(binary heap).
//!
//! 색인 i의 부모는 (i - 1) / 2, 자식은 2i + 1과 2i + 2다.
//! 불변식(힙 성질): 모든 i > 0에 대해 a[parent(i)]가 a[i]보다
//! "앞선다"(최대 힙이면 크거나 같다). 비교 규칙은 `Compare`로
//! 바꿀 수 있어 최대 힙·최소 힙·사용자 정의 힙을 한 코드로 쓴다.

use std::cmp::Ordering;

/// 두 원소 중 무엇이 위(루트 쪽)에 와야 하는지 정한다.
pub trait Compare<T> {
    /// a가 b보다 위에 와야 하면 Greater.
    fn compare(&self, a: &T, b: &T) -> Ordering;
}

/// 큰 값이 위로 오는 규칙(최대 힙, std::BinaryHeap과 같다).
#[derive(Clone, Copy, Default, Debug)]
pub struct MaxFirst;
impl<T: Ord> Compare<T> for MaxFirst {
    fn compare(&self, a: &T, b: &T) -> Ordering {
        a.cmp(b)
    }
}

/// 작은 값이 위로 오는 규칙(최소 힙).
#[derive(Clone, Copy, Default, Debug)]
pub struct MinFirst;
impl<T: Ord> Compare<T> for MinFirst {
    fn compare(&self, a: &T, b: &T) -> Ordering {
        b.cmp(a)
    }
}

/// 클로저로 만든 규칙.
pub struct FnCompare<F>(pub F);
impl<T, F: Fn(&T, &T) -> Ordering> Compare<T> for FnCompare<F> {
    fn compare(&self, a: &T, b: &T) -> Ordering {
        (self.0)(a, b)
    }
}

/// 배열 기반 이진 힙.
pub struct Heap<T, C = MaxFirst> {
    data: Vec<T>,
    cmp: C,
    /// 지금까지 한 비교 횟수(실험용).
    comparisons: u64,
}

impl<T: Ord> Heap<T, MaxFirst> {
    /// 빈 최대 힙.
    pub fn new() -> Self {
        Heap::with_compare(MaxFirst)
    }
}

impl<T: Ord> Default for Heap<T, MaxFirst> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, C: Compare<T>> Heap<T, C> {
    /// 주어진 비교 규칙의 빈 힙.
    pub fn with_compare(cmp: C) -> Self {
        Heap {
            data: Vec::new(),
            cmp,
            comparisons: 0,
        }
    }

    /// 아래에서 위로 힙 만들기(Floyd 1964). O(n), 비교 2n회 이하.
    pub fn from_vec(data: Vec<T>, cmp: C) -> Self {
        let mut h = Heap {
            data,
            cmp,
            comparisons: 0,
        };
        let n = h.data.len();
        for i in (0..n / 2).rev() {
            h.sift_down(i, n);
        }
        h
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// 비었는지. O(1).
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// 지금까지의 비교 횟수.
    pub fn comparisons(&self) -> u64 {
        self.comparisons
    }

    /// 맨 위 원소. O(1).
    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    fn above(&mut self, i: usize, j: usize) -> bool {
        self.comparisons += 1;
        self.cmp.compare(&self.data[i], &self.data[j]) == Ordering::Greater
    }

    /// 위로 거르기(sift-up). O(log n).
    fn sift_up(&mut self, mut i: usize) {
        while i > 0 {
            let p = (i - 1) / 2;
            if !self.above(i, p) {
                break;
            }
            self.data.swap(i, p);
            i = p;
        }
    }

    /// 아래로 거르기(sift-down). 앞 `end`칸만 힙으로 본다. O(log n).
    fn sift_down(&mut self, mut i: usize, end: usize) {
        loop {
            let l = 2 * i + 1;
            if l >= end {
                break;
            }
            let r = l + 1;
            // 두 자식 중 위에 와야 할 쪽을 고른다.
            let c = if r < end && self.above(r, l) { r } else { l };
            if !self.above(c, i) {
                break;
            }
            self.data.swap(i, c);
            i = c;
        }
    }

    /// 삽입. O(log n), 평균 비교는 상수 회.
    pub fn push(&mut self, x: T) {
        self.data.push(x);
        let last = self.data.len() - 1;
        self.sift_up(last);
    }

    /// 맨 위 원소를 꺼낸다. O(log n).
    pub fn pop(&mut self) -> Option<T> {
        let n = self.data.len();
        if n == 0 {
            return None;
        }
        self.data.swap(0, n - 1);
        let top = self.data.pop();
        let m = self.data.len();
        self.sift_down(0, m);
        top
    }

    /// 맨 위를 꺼내고 x를 넣는다(pop 다음 push보다 빠르다).
    /// 힙이 비었으면 x를 넣고 None. O(log n).
    pub fn replace_top(&mut self, x: T) -> Option<T> {
        if self.data.is_empty() {
            self.data.push(x);
            return None;
        }
        let top = std::mem::replace(&mut self.data[0], x);
        let n = self.data.len();
        self.sift_down(0, n);
        Some(top)
    }

    /// 힙 정렬: "아래"부터 "위" 순서(최대 힙이면 오름차순). O(n log n).
    pub fn into_sorted_vec(mut self) -> Vec<T> {
        let mut end = self.data.len();
        while end > 1 {
            end -= 1;
            self.data.swap(0, end);
            self.sift_down(0, end);
        }
        self.data
    }

    /// 힙 성질 검사(테스트용). O(n).
    pub fn is_valid(&self) -> bool {
        (1..self.data.len()).all(|i| {
            let p = (i - 1) / 2;
            self.cmp.compare(&self.data[i], &self.data[p])
                != Ordering::Greater
        })
    }

    /// 내부 배열을 그대로 본다(그림과 비교용).
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }
}
