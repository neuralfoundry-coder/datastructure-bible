//! `NonNull`과 `std::alloc`으로 만든 고정 용량 원시 버퍼.
//! unsafe 코드의 안전 불변식을 주석으로 명시하는 연습이다.
use std::alloc::{self, Layout};
use std::ptr::{self, NonNull};

/// 고정 용량, 앞에서부터 채우는 버퍼.
///
/// 불변식:
/// (I1) `cap > 0`이고 `T`가 ZST가 아니면 `ptr`은
///      `Layout::array::<T>(cap)`로 할당된 블록의 시작이다.
/// (I2) `ptr[0..len]`은 초기화되어 있고 `ptr[len..cap]`은
///      초기화되어 있지 않다.
/// (I3) `len <= cap`.
pub struct RawBuf<T> {
    ptr: NonNull<T>,
    cap: usize,
    len: usize,
}

impl<T> RawBuf<T> {
    /// 용량 `cap`인 버퍼를 할당한다. O(1).
    pub fn with_capacity(cap: usize) -> Self {
        assert!(std::mem::size_of::<T>() != 0, "ZST 미지원");
        if cap == 0 {
            return RawBuf {
                ptr: NonNull::dangling(),
                cap: 0,
                len: 0,
            };
        }
        let layout = Layout::array::<T>(cap).expect("용량 넘침");
        // SAFETY: layout 크기는 0이 아니다(cap>0, T는 ZST 아님).
        let raw = unsafe { alloc::alloc(layout) } as *mut T;
        let ptr = match NonNull::new(raw) {
            Some(p) => p,
            None => alloc::handle_alloc_error(layout),
        };
        RawBuf { ptr, cap, len: 0 }
    }

    /// 원소 수. O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지 여부. O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 뒤에 넣는다. 가득 찼으면 값을 돌려준다. O(1).
    pub fn try_push(&mut self, v: T) -> Result<(), T> {
        if self.len == self.cap {
            return Err(v);
        }
        // SAFETY: len < cap이므로 칸 len은 할당 범위 안이고
        // (I2)에 따라 초기화되지 않은 칸이다. 덮어써도 drop이
        // 필요 없다.
        unsafe { ptr::write(self.ptr.as_ptr().add(self.len), v) };
        self.len += 1; // (I2) 유지
        Ok(())
    }

    /// 뒤에서 꺼낸다. O(1).
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        // 먼저 줄여 칸 len을 "미초기화"로 만든다.
        self.len -= 1;
        // SAFETY: 옛 len-1 칸은 (I2)에 따라 초기화되어 있었다.
        // read로 소유권을 꺼내고, 이제 그 칸은 미초기화로 본다.
        Some(unsafe { ptr::read(self.ptr.as_ptr().add(self.len)) })
    }

    /// 초기화된 부분을 슬라이스로 본다. O(1).
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: (I2) ptr[0..len]은 초기화되어 있고, &self가
        // 살아 있는 동안 가변 접근이 없다. cap==0이면 dangling
        // 포인터와 길이 0은 유효한 빈 슬라이스다.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl<T> Drop for RawBuf<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
        if self.cap > 0 {
            let layout = Layout::array::<T>(self.cap).unwrap();
            // SAFETY: (I1) 같은 layout으로 할당한 블록이다.
            unsafe { alloc::dealloc(self.ptr.as_ptr() as *mut u8, layout) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn push_pop_and_full() {
        let mut b = RawBuf::with_capacity(2);
        assert!(b.try_push(1).is_ok());
        assert!(b.try_push(2).is_ok());
        assert_eq!(b.try_push(3), Err(3));
        assert_eq!(b.as_slice(), &[1, 2]);
        assert_eq!(b.pop(), Some(2));
        assert_eq!(b.len(), 1);
        let z: RawBuf<u8> = RawBuf::with_capacity(0);
        assert!(z.as_slice().is_empty());
    }

    #[test]
    fn drop_runs_for_each_element() {
        let tracker = Rc::new(());
        {
            let mut b = RawBuf::with_capacity(8);
            for _ in 0..5 {
                b.try_push(Rc::clone(&tracker)).unwrap();
            }
            assert_eq!(Rc::strong_count(&tracker), 6);
        }
        assert_eq!(Rc::strong_count(&tracker), 1);
    }
}
