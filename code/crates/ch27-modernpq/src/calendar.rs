//! 캘린더 큐(calendar queue, R. Brown 1988).
//! 탁상 달력처럼 시간을 폭 `width`인 "날"로 나누고, 날 번호를
//! 버킷 수로 나눈 나머지로 버킷을 고른다. 한 바퀴 = 1년.

use std::collections::VecDeque;

/// 사건 시각이 u64인 캘린더 큐. 원소 수에 맞춰 버킷 수와 폭을
/// 다시 정한다. 사건 간격이 고르면 push/pop 기대 O(1).
///
/// 이산 사건 시뮬레이션처럼 새 사건의 시각이 마지막으로 꺼낸
/// 시각 이상이라고 가정한다(`push`가 검사한다).
pub struct CalendarQueue<V> {
    buckets: Vec<VecDeque<(u64, V)>>,
    width: u64,
    /// 지금 보고 있는 버킷.
    cur: usize,
    /// 지금 버킷이 덮는 구간의 끝(이 시각 미만만 올해 사건).
    top: u64,
    last: u64,
    len: usize,
    /// 분석용: 크기 조정 횟수.
    pub resizes: usize,
}

impl<V> Default for CalendarQueue<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> CalendarQueue<V> {
    /// 버킷 2개, 폭 1로 시작한다.
    pub fn new() -> Self {
        let mut q = CalendarQueue {
            buckets: Vec::new(),
            width: 1,
            cur: 0,
            top: 0,
            last: 0,
            len: 0,
            resizes: 0,
        };
        q.reset(2, 1);
        q
    }

    /// 원소 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn slot(&self, t: u64) -> usize {
        ((t / self.width) % self.buckets.len() as u64) as usize
    }

    fn reset(&mut self, nb: usize, width: u64) {
        self.buckets = (0..nb).map(|_| VecDeque::new()).collect();
        self.width = width.max(1);
        let day = self.last / self.width;
        self.cur = (day % nb as u64) as usize;
        self.top = (day + 1).saturating_mul(self.width);
    }

    fn insert_sorted(&mut self, t: u64, v: V) {
        let s = self.slot(t);
        let b = &mut self.buckets[s];
        // 같은 시각은 먼저 넣은 것이 먼저 나온다(FIFO).
        let pos = b.partition_point(|e| e.0 <= t);
        b.insert(pos, (t, v));
    }

    /// 사건을 넣는다. `t < 마지막으로 꺼낸 시각`이면 패닉한다.
    pub fn push(&mut self, t: u64, v: V) {
        assert!(t >= self.last, "과거 시각의 사건");
        self.insert_sorted(t, v);
        self.len += 1;
        if self.len > 2 * self.buckets.len() {
            self.resize(2 * self.buckets.len());
        }
    }

    /// 가장 이른 사건을 꺼낸다.
    pub fn pop(&mut self) -> Option<(u64, V)> {
        if self.len == 0 {
            return None;
        }
        let nb = self.buckets.len();
        let mut found = None;
        // 1년(버킷 한 바퀴) 동안 "올해" 사건을 찾는다.
        for _ in 0..nb {
            let front = self.buckets[self.cur].front().map(|e| e.0);
            if front.is_some_and(|t| t < self.top) {
                found = Some(self.cur);
                break;
            }
            self.cur = (self.cur + 1) % nb;
            self.top = self.top.saturating_add(self.width);
        }
        let s = match found {
            Some(s) => s,
            None => {
                // 1년 안에 없다: 모든 버킷의 맨 앞을 직접 비교한다.
                let s = (0..nb)
                    .filter(|&i| !self.buckets[i].is_empty())
                    .min_by_key(|&i| self.buckets[i][0].0)
                    .unwrap();
                let t = self.buckets[s][0].0;
                self.cur = s;
                self.top = (t / self.width + 1).saturating_mul(self.width);
                s
            }
        };
        let e = self.buckets[s].pop_front().unwrap();
        self.last = e.0;
        self.len -= 1;
        if nb > 2 && self.len < nb / 2 {
            self.resize(nb / 2);
        }
        Some(e)
    }

    /// 버킷 수를 바꾸고, 앞쪽 사건들의 평균 간격으로 폭을 정한다.
    fn resize(&mut self, nb: usize) {
        self.resizes += 1;
        let mut all: Vec<(u64, V)> = Vec::with_capacity(self.len);
        for b in &mut self.buckets {
            all.extend(b.drain(..));
        }
        // 안정 정렬: 같은 시각의 FIFO 순서를 지킨다.
        all.sort_by_key(|e| e.0);
        let k = all.len().min(25);
        let width = if k >= 2 {
            let gap = (all[k - 1].0 - all[0].0) / (k as u64 - 1);
            3 * gap
        } else {
            self.width
        };
        self.reset(nb, width);
        for (t, v) in all {
            self.insert_sorted(t, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::collections::BTreeMap;

    #[test]
    fn simulation_against_btreemap() {
        let mut rng = Rng(23);
        let mut q = CalendarQueue::new();
        let mut m: BTreeMap<(u64, u64), ()> = BTreeMap::new();
        let mut now = 0u64;
        for id in 0..100_000u64 {
            let r = rng.next();
            if r % 5 < 3 || m.is_empty() {
                // 가끔 아주 먼 미래 사건을 섞는다.
                let d = if r % 97 == 0 {
                    rng.next() % 10_000_000
                } else {
                    rng.next() % 1000
                };
                q.push(now + d, id);
                m.insert((now + d, id), ());
            } else {
                let got = q.pop().unwrap();
                let ((t, i), _) = m.pop_first().unwrap();
                assert_eq!(got, (t, i));
                now = t;
            }
            assert_eq!(q.len(), m.len());
        }
        while let Some(((t, i), _)) = m.pop_first() {
            assert_eq!(q.pop(), Some((t, i)));
        }
        assert!(q.pop().is_none());
        assert!(q.resizes > 0);
    }

    #[test]
    fn same_time_is_fifo() {
        let mut q = CalendarQueue::new();
        for i in 0..100 {
            q.push(7, i);
        }
        for i in 0..100 {
            assert_eq!(q.pop(), Some((7, i)));
        }
    }
}
