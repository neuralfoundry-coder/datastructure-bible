//! 라딕스 힙(radix heap, Ahuja·Mehlhorn·Orlin·Tarjan 1990).
//! 단조(monotone) 우선순위 큐: 넣는 키는 마지막으로 꺼낸 키
//! 이상이어야 한다. 다익스트라가 바로 이 성질을 만족한다.

/// 단조성을 어긴 push.
#[derive(Debug, PartialEq, Eq)]
pub struct NotMonotone {
    /// 넣으려던 키.
    pub key: u64,
    /// 마지막으로 꺼낸 키.
    pub last: u64,
}

/// u64 키를 쓰는 라딕스 힙. 버킷 65개.
///
/// 버킷 i(i >= 1)에는 `key ^ last`의 최상위 비트가 i-1인 원소가
/// 들어간다. 원소는 버킷 번호가 줄어드는 방향으로만 움직이므로
/// 원소 하나가 평생 최대 65번 옮겨진다.
///
/// - push: O(1)
/// - pop: 상각 O(log C) (C = 키의 최대 범위, 여기서는 64비트)
pub struct RadixHeap<V> {
    last: u64,
    buckets: Vec<Vec<(u64, V)>>,
    len: usize,
}

fn bucket(key: u64, last: u64) -> usize {
    (64 - (key ^ last).leading_zeros()) as usize
}

impl<V> Default for RadixHeap<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> RadixHeap<V> {
    /// 빈 힙.
    pub fn new() -> Self {
        RadixHeap {
            last: 0,
            buckets: (0..65).map(|_| Vec::new()).collect(),
            len: 0,
        }
    }

    /// 원소 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 넣는다. 키가 마지막으로 꺼낸 키보다 작으면 거부한다.
    pub fn push(&mut self, key: u64, v: V) -> Result<(), NotMonotone> {
        if key < self.last {
            return Err(NotMonotone {
                key,
                last: self.last,
            });
        }
        self.buckets[bucket(key, self.last)].push((key, v));
        self.len += 1;
        Ok(())
    }

    /// 최솟값을 꺼낸다.
    pub fn pop(&mut self) -> Option<(u64, V)> {
        if self.len == 0 {
            return None;
        }
        if self.buckets[0].is_empty() {
            // 비어 있지 않은 첫 버킷을 찾아 그 최솟값을 새 기준으로
            // 삼고, 버킷 원소를 모두 더 낮은 버킷으로 재분배한다.
            let i = (1..65).find(|&i| !self.buckets[i].is_empty())?;
            let items = std::mem::take(&mut self.buckets[i]);
            self.last = items.iter().map(|p| p.0).min().unwrap();
            for (k, v) in items {
                let b = bucket(k, self.last);
                debug_assert!(b < i);
                self.buckets[b].push((k, v));
            }
        }
        self.len -= 1;
        self.buckets[0].pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    #[test]
    fn monotone_random_against_std() {
        let mut rng = Rng(17);
        let mut r = RadixHeap::new();
        let mut s = BinaryHeap::new();
        let mut last = 0u64;
        for i in 0..100_000u64 {
            if rng.next() % 3 != 0 {
                // 범위를 섞어 여러 버킷을 쓰게 한다.
                let span = 1u64 << (rng.next() % 40);
                let k = last + rng.next() % span;
                r.push(k, i).unwrap();
                s.push(Reverse((k, i)));
            } else {
                let a = r.pop().map(|p| p.0);
                let b = s.pop().map(|Reverse(p)| p.0);
                assert_eq!(a, b);
                if let Some(k) = a {
                    last = k;
                }
            }
            assert_eq!(r.len(), s.len());
        }
    }

    #[test]
    fn rejects_non_monotone() {
        let mut r = RadixHeap::new();
        r.push(10, ()).unwrap();
        r.push(u64::MAX, ()).unwrap();
        assert_eq!(r.pop().map(|p| p.0), Some(10));
        assert_eq!(r.push(3, ()), Err(NotMonotone { key: 3, last: 10 }));
        assert_eq!(r.pop().map(|p| p.0), Some(u64::MAX));
        assert!(r.pop().is_none());
    }
}
