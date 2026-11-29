//! 원형 버퍼(ring buffer) 위의 덱. 용량은 항상 2의 거듭제곱이라
//! 나머지 연산 대신 비트 AND(`& mask`)로 감싼다.

/// 자라는 원형 덱. `head`는 첫 원소의 물리 위치.
pub struct RingDeque<T> {
    buf: Box<[Option<T>]>,
    head: usize,
    len: usize,
}

impl<T> RingDeque<T> {
    /// 빈 덱. 할당하지 않는다.
    pub fn new() -> Self {
        RingDeque {
            buf: Box::new([]),
            head: 0,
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

    /// 용량(2의 거듭제곱 또는 0). O(1).
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    fn mask(&self) -> usize {
        self.buf.len().wrapping_sub(1)
    }

    /// 논리 위치 i를 물리 위치로. 용량이 2^k라 AND로 충분하다.
    fn phys(&self, i: usize) -> usize {
        (self.head + i) & self.mask()
    }

    /// 두 배로 키우며 원소를 0번부터 다시 펼친다. O(n).
    fn grow(&mut self) {
        let cap = (self.buf.len() * 2).max(4);
        let mut nb: Vec<Option<T>> = Vec::with_capacity(cap);
        for i in 0..self.len {
            let p = self.phys(i);
            nb.push(self.buf[p].take());
        }
        nb.resize_with(cap, || None);
        self.buf = nb.into_boxed_slice();
        self.head = 0;
    }

    /// 뒤에 넣는다. 분할상환 O(1).
    pub fn push_back(&mut self, x: T) {
        if self.len == self.buf.len() {
            self.grow();
        }
        let p = self.phys(self.len);
        self.buf[p] = Some(x);
        self.len += 1;
    }

    /// 앞에 넣는다. 분할상환 O(1).
    pub fn push_front(&mut self, x: T) {
        if self.len == self.buf.len() {
            self.grow();
        }
        self.head = self.head.wrapping_sub(1) & self.mask();
        self.buf[self.head] = Some(x);
        self.len += 1;
    }

    /// 앞에서 꺼낸다. O(1).
    pub fn pop_front(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let x = self.buf[self.head].take();
        self.head = (self.head + 1) & self.mask();
        self.len -= 1;
        x
    }

    /// 뒤에서 꺼낸다. O(1).
    pub fn pop_back(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let p = self.phys(self.len);
        self.buf[p].take()
    }

    /// i번째(앞에서부터) 원소. O(1).
    pub fn get(&self, i: usize) -> Option<&T> {
        if i >= self.len {
            return None;
        }
        self.buf[self.phys(i)].as_ref()
    }

    /// 맨 앞. O(1).
    pub fn front(&self) -> Option<&T> {
        self.get(0)
    }

    /// 맨 뒤. O(1).
    pub fn back(&self) -> Option<&T> {
        self.len.checked_sub(1).and_then(|i| self.get(i))
    }
}

impl<T> Default for RingDeque<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// 고정 용량 링 버퍼. 가득 차면 가장 오래된 값을 덮어쓴다
/// (로그·센서 기록용). 모든 연산 최악 O(1).
pub struct Overwriting<T> {
    buf: Vec<Option<T>>,
    head: usize,
    len: usize,
}

impl<T> Overwriting<T> {
    /// 용량 `cap`(> 0)짜리 버퍼.
    pub fn with_capacity(cap: usize) -> Self {
        assert!(cap > 0, "용량은 1 이상");
        let mut buf = Vec::with_capacity(cap);
        buf.resize_with(cap, || None);
        Overwriting {
            buf,
            head: 0,
            len: 0,
        }
    }

    /// 넣는다. 가득 찼으면 밀려난 가장 오래된 값을 돌려준다.
    pub fn push(&mut self, x: T) -> Option<T> {
        let cap = self.buf.len();
        if self.len < cap {
            let p = (self.head + self.len) % cap;
            self.buf[p] = Some(x);
            self.len += 1;
            None
        } else {
            let old = self.buf[self.head].replace(x);
            self.head = (self.head + 1) % cap;
            old
        }
    }

    /// 가장 오래된 값을 꺼낸다.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let x = self.buf[self.head].take();
        self.head = (self.head + 1) % self.buf.len();
        self.len -= 1;
        x
    }

    /// 원소 수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::VecDeque;

    #[test]
    fn wraparound_edges() {
        let mut d = RingDeque::new();
        assert_eq!(d.pop_front(), None);
        assert_eq!(d.pop_back(), None);
        d.push_front(1);
        assert_eq!(d.capacity(), 4);
        d.push_front(0);
        d.push_back(2);
        d.push_back(3);
        assert_eq!(d.capacity(), 4);
        d.push_back(4);
        assert_eq!(d.capacity(), 8);
        let v: Vec<_> = (0..d.len()).map(|i| *d.get(i).unwrap()).collect();
        assert_eq!(v, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn random_against_vecdeque() {
        let mut rng = Rng::new(2024);
        let mut d = RingDeque::new();
        let mut v = VecDeque::new();
        for _ in 0..200_000 {
            match rng.below(6) {
                0 | 1 => {
                    let x = rng.next();
                    d.push_back(x);
                    v.push_back(x);
                }
                2 => {
                    let x = rng.next();
                    d.push_front(x);
                    v.push_front(x);
                }
                3 => assert_eq!(d.pop_front(), v.pop_front()),
                4 => assert_eq!(d.pop_back(), v.pop_back()),
                _ => {
                    let i = rng.below(v.len() as u64 + 1) as usize;
                    assert_eq!(d.get(i), v.get(i));
                }
            }
            assert_eq!(d.len(), v.len());
            assert_eq!(d.front(), v.front());
            assert_eq!(d.back(), v.back());
        }
    }

    #[test]
    fn overwriting_random() {
        let mut rng = Rng::new(8);
        for cap in 1..6 {
            let mut r = Overwriting::with_capacity(cap);
            let mut v: VecDeque<u64> = VecDeque::new();
            for _ in 0..5_000 {
                if rng.below(3) > 0 {
                    let x = rng.next();
                    let ev =
                        if v.len() == cap { v.pop_front() } else { None };
                    v.push_back(x);
                    assert_eq!(r.push(x), ev);
                } else {
                    assert_eq!(r.pop(), v.pop_front());
                }
                assert_eq!(r.len(), v.len());
            }
        }
    }
}
