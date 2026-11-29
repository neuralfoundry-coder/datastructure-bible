//! `unsafe`로 만든 고정 용량 링 버퍼(감사 대상).
//!
//! 안전 불변식(INV):
//! - INV1: `head < cap`(cap > 0일 때), `len <= cap`.
//! - INV2: 논리 위치 i(0 <= i < len)의 원소는 물리 칸
//!   `(head + i) % cap`에 있고, 그 칸만 초기화되어 있다.
//! - INV3: 나머지 칸은 초기화되지 않았으므로 읽거나 drop하지 않는다.
//!
//! 모든 `unsafe` 블록은 위 불변식만으로 정당화된다.

use std::mem::MaybeUninit;

/// 고정 용량 양끝 큐. 모든 연산 O(1).
pub struct RingBuf<T> {
    buf: Box<[MaybeUninit<T>]>,
    head: usize,
    len: usize,
}

impl<T> RingBuf<T> {
    /// 용량 `cap`인 빈 버퍼. O(cap) 할당.
    pub fn with_capacity(cap: usize) -> Self {
        let buf = (0..cap).map(|_| MaybeUninit::uninit()).collect();
        RingBuf {
            buf,
            head: 0,
            len: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 논리 위치 → 물리 칸. 호출자는 cap > 0을 보장한다.
    fn phys(&self, i: usize) -> usize {
        // head < cap, i <= cap 이므로 합은 넘치지 않는다.
        (self.head + i) % self.capacity()
    }

    /// 뒤에 넣는다. 가득 차면 값을 돌려준다. O(1).
    pub fn push_back(&mut self, v: T) -> Result<(), T> {
        if self.len == self.capacity() {
            return Err(v);
        }
        let p = self.phys(self.len);
        // INV2/INV3: 칸 p는 논리 위치 len, 즉 비어 있는 칸이다.
        self.buf[p].write(v);
        self.len += 1;
        Ok(())
    }

    /// 앞에 넣는다. O(1).
    pub fn push_front(&mut self, v: T) -> Result<(), T> {
        let cap = self.capacity();
        if self.len == cap {
            return Err(v);
        }
        self.head = (self.head + cap - 1) % cap;
        self.buf[self.head].write(v);
        self.len += 1;
        Ok(())
    }

    /// 앞에서 꺼낸다. O(1).
    pub fn pop_front(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let p = self.head;
        // SAFETY: len > 0 이므로 INV2에 의해 칸 p는 초기화됨.
        // 읽은 뒤 head를 옮겨 그 칸을 "빈 칸"으로 만든다(INV3).
        // 그래서 같은 값을 두 번 읽거나 drop하지 않는다.
        let v = unsafe { self.buf[p].assume_init_read() };
        self.head = (self.head + 1) % self.capacity();
        self.len -= 1;
        Some(v)
    }

    /// 뒤에서 꺼낸다. O(1).
    pub fn pop_back(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let p = self.phys(self.len - 1);
        self.len -= 1;
        // SAFETY: 칸 p는 옛 논리 위치 len-1, 초기화됨(INV2).
        // len을 먼저 줄였으므로 이후 빈 칸으로 취급된다.
        Some(unsafe { self.buf[p].assume_init_read() })
    }

    /// 논리 위치 i의 참조. O(1).
    pub fn get(&self, i: usize) -> Option<&T> {
        if i >= self.len {
            return None;
        }
        // SAFETY: i < len 이므로 INV2에 의해 초기화된 칸.
        // 반환 참조의 수명은 &self에 묶여 pop과 겹칠 수 없다.
        Some(unsafe { self.buf[self.phys(i)].assume_init_ref() })
    }

    /// 앞에서부터 차례로 돈다.
    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (0..self.len).map(move |i| self.get(i).unwrap())
    }
}

impl<T> Drop for RingBuf<T> {
    fn drop(&mut self) {
        // 남은 원소를 정확히 한 번씩 drop한다(INV2).
        while self.pop_front().is_some() {}
    }
}

// SAFETY: RingBuf<T>는 T를 소유할 뿐 공유 상태가 없다.
// Box<[MaybeUninit<T>]>는 이미 T의 Send/Sync를 따르므로
// 자동 구현으로 충분하다. 별도의 unsafe impl은 두지 않는다.
