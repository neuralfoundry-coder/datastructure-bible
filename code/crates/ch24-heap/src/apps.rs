//! 힙의 응용: 상위 k개, k-way 병합, 실시간 중앙값.

use crate::heap::{FnCompare, Heap, MaxFirst, MinFirst};
use std::cmp::Reverse;

/// 큰 값 k개를 내림차순으로. 크기 k 최소 힙. O(n log k), 공간 O(k).
pub fn top_k<T: Ord + Clone>(xs: &[T], k: usize) -> Vec<T> {
    if k == 0 {
        return Vec::new();
    }
    let mut h = Heap::with_compare(MinFirst);
    for x in xs {
        if h.len() < k {
            h.push(x.clone());
        } else if h.peek().is_some_and(|m| x > m) {
            h.replace_top(x.clone());
        }
    }
    let mut v = h.into_sorted_vec(); // 최소 힙 정렬 = 내림차순
    v.truncate(k);
    v
}

/// 정렬된 리스트 k개를 하나로. O(N log k), N은 전체 원소 수.
pub fn merge_k<T: Ord + Clone>(lists: &[Vec<T>]) -> Vec<T> {
    // (값, 리스트 번호, 위치)를 작은 값 우선으로 꺼낸다.
    let cmp = FnCompare(|a: &(T, usize, usize), b: &(T, usize, usize)| {
        Reverse(a).cmp(&Reverse(b))
    });
    let mut h = Heap::with_compare(cmp);
    for (i, l) in lists.iter().enumerate() {
        if let Some(x) = l.first() {
            h.push((x.clone(), i, 0));
        }
    }
    let mut out = Vec::new();
    while let Some((x, i, j)) = h.pop() {
        out.push(x);
        if let Some(y) = lists[i].get(j + 1) {
            h.push((y.clone(), i, j + 1));
        }
    }
    out
}

/// 두 힙으로 실시간 중앙값을 유지한다. 삽입 O(log n), 조회 O(1).
pub struct RunningMedian {
    low: Heap<i64, MaxFirst>,  // 작은 절반(최대 힙)
    high: Heap<i64, MinFirst>, // 큰 절반(최소 힙)
}

impl Default for RunningMedian {
    fn default() -> Self {
        Self::new()
    }
}

impl RunningMedian {
    /// 빈 상태.
    pub fn new() -> Self {
        RunningMedian {
            low: Heap::with_compare(MaxFirst),
            high: Heap::with_compare(MinFirst),
        }
    }

    /// 값 하나를 넣는다. O(log n).
    pub fn push(&mut self, x: i64) {
        if self.low.peek().is_none_or(|&m| x <= m) {
            self.low.push(x);
        } else {
            self.high.push(x);
        }
        // 불변식: low.len() == high.len() 또는 high.len() + 1.
        if self.low.len() > self.high.len() + 1 {
            let v = self.low.pop().unwrap();
            self.high.push(v);
        } else if self.high.len() > self.low.len() {
            let v = self.high.pop().unwrap();
            self.low.push(v);
        }
    }

    /// 낮은 쪽 중앙값(원소 수가 짝수면 가운데 둘 중 작은 값).
    pub fn median(&self) -> Option<i64> {
        self.low.peek().copied()
    }
}
