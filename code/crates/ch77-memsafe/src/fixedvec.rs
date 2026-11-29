//! 고정 용량 벡터: unsafe 내부, 안전한 바깥.
//!
//! 안전 불변식(모든 메서드가 지킨다):
//!   (I1) buf[0..len] 의 칸은 모두 초기화되어 있다.
//!   (I2) buf[len..N] 의 칸은 초기화되지 않았다고 본다.
//!   (I3) len <= N.
//! 바깥 API는 이 불변식을 깰 방법을 주지 않으므로, 이 모듈 밖의
//! 어떤 안전한 코드도 미정의 동작을 일으킬 수 없다.

use std::mem::MaybeUninit;

pub struct FixedVec<T, const N: usize> {
    buf: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> Default for FixedVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> FixedVec<T, N> {
    pub fn new() -> Self {
        FixedVec {
            buf: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 가득 차면 값을 돌려준다(버퍼 넘침 대신 오류). O(1).
    pub fn push(&mut self, v: T) -> Result<(), T> {
        if self.len == N {
            return Err(v);
        }
        self.buf[self.len].write(v); // 경계 검사된 색인
        self.len += 1; // (I1): 방금 초기화한 칸까지 포함
        Ok(())
    }

    /// O(1).
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: (I1)에 의해 옛 len-1 칸은 초기화되어 있었다.
        // len을 먼저 줄였으므로 이 값은 다시 읽히지 않는다(I2):
        // 이중 해제가 생기지 않는다.
        Some(unsafe { self.buf[self.len].assume_init_read() })
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: (I1) 앞 len 칸은 초기화된 T 이고, MaybeUninit<T>는
        // T와 같은 배치를 갖는다.
        unsafe {
            std::slice::from_raw_parts(self.buf.as_ptr().cast(), self.len)
        }
    }

    /// 경계 검사된 접근. 범위 밖이면 None.
    pub fn get(&self, i: usize) -> Option<&T> {
        self.as_slice().get(i)
    }
}

impl<T, const N: usize> Drop for FixedVec<T, N> {
    fn drop(&mut self) {
        // pop이 초기화된 원소를 하나씩 꺼내 버린다.
        // 원소의 drop이 패닉해도 나머지는 새지만(누수) 미정의 동작은
        // 없다. 누수는 Rust에서 "안전"하다.
        while self.pop().is_some() {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn overflow_is_an_error_not_a_write() {
        let mut v: FixedVec<u8, 2> = FixedVec::new();
        assert!(v.push(1).is_ok() && v.push(2).is_ok());
        assert_eq!(v.push(3), Err(3));
        assert_eq!(v.get(2), None);
        assert_eq!(v.as_slice(), &[1, 2]);
        let z: FixedVec<u8, 0> = FixedVec::new();
        assert!(z.is_empty() && z.get(0).is_none());
    }

    #[test]
    fn drops_exactly_once() {
        struct D(Rc<Cell<u32>>);
        impl Drop for D {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        let c = Rc::new(Cell::new(0));
        {
            let mut v: FixedVec<D, 8> = FixedVec::new();
            for _ in 0..5 {
                assert!(v.push(D(c.clone())).is_ok());
            }
            drop(v.pop());
            assert_eq!(c.get(), 1);
        }
        assert_eq!(c.get(), 5);
    }

    #[test]
    fn random_vs_vec() {
        let mut v: FixedVec<String, 16> = FixedVec::new();
        let mut m: Vec<String> = Vec::new();
        let mut x = 7u64;
        for i in 0..20_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            if x % 3 == 0 {
                assert_eq!(v.pop(), m.pop());
            } else {
                let s = i.to_string();
                let r = v.push(s.clone());
                if m.len() < 16 {
                    m.push(s);
                    assert!(r.is_ok());
                } else {
                    assert_eq!(r, Err(s));
                }
            }
            assert_eq!(v.as_slice(), m.as_slice());
        }
    }
}
