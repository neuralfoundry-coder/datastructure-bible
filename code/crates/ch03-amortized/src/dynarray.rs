//! 성장 정책을 고를 수 있는 동적 배열.

use std::alloc::{self, Layout};
use std::ptr::{self, NonNull};

/// 용량을 늘리고 줄이는 규칙.
#[derive(Clone, Copy, Debug)]
pub enum Growth {
    /// 가득 차면 용량에 `add`를 더한다. 분할상환 O(n).
    Additive(usize),
    /// 가득 차면 용량에 `num/den`을 곱한다(> 1). 분할상환 O(1).
    Factor(usize, usize),
}

/// 원소 복사(이동) 횟수 등 실제 비용을 세는 동적 배열.
///
/// 표현 불변식: `len <= cap`; `ptr`에서 `[0, len)` 칸은 초기화된
/// `T`이고 `[len, cap)` 칸은 초기화되지 않았다. `cap == 0`이거나
/// `T`가 크기 0이면 `ptr`은 매달린(dangling) 포인터다.
pub struct DynArray<T> {
    ptr: NonNull<T>,
    cap: usize,
    len: usize,
    growth: Growth,
    shrink: bool,
    /// 재할당 때 옮긴 원소 수의 누계.
    pub moves: u64,
    /// 재할당 횟수.
    pub reallocs: u64,
}

impl<T> DynArray<T> {
    /// 빈 배열. 할당하지 않는다. O(1).
    pub fn new(growth: Growth, shrink: bool) -> Self {
        if let Growth::Factor(n, d) = growth {
            assert!(d > 0 && n > d, "factor must exceed 1");
        }
        if let Growth::Additive(a) = growth {
            assert!(a > 0);
        }
        Self {
            ptr: NonNull::dangling(),
            cap: if size_of::<T>() == 0 { usize::MAX } else { 0 },
            len: 0,
            growth,
            shrink,
            moves: 0,
            reallocs: 0,
        }
    }

    /// 원소 개수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 현재 용량.
    pub fn capacity(&self) -> usize {
        self.cap
    }

    fn next_cap(&self) -> usize {
        let c = match self.growth {
            Growth::Additive(a) => self.cap.checked_add(a),
            Growth::Factor(n, d) => self.cap.checked_mul(n).map(|x| x / d),
        }
        .expect("capacity overflow");
        c.max(self.cap + 1).max(4)
    }

    /// 용량을 `new_cap`(>= len)으로 바꾼다. 원소 `len`개를 옮긴다.
    fn realloc(&mut self, new_cap: usize) {
        debug_assert!(new_cap >= self.len && size_of::<T>() != 0);
        let new_ptr = if new_cap == 0 {
            NonNull::dangling()
        } else {
            let lay = Layout::array::<T>(new_cap).expect("too big");
            // SAFETY: lay의 크기가 0이 아니다(new_cap > 0, T는 ZST 아님).
            let p = unsafe { alloc::alloc(lay) } as *mut T;
            match NonNull::new(p) {
                Some(p) => p,
                None => alloc::handle_alloc_error(lay),
            }
        };
        if self.cap > 0 {
            // SAFETY: 옛 버퍼의 앞 len칸은 초기화되어 있고 새 버퍼는
            // 최소 len칸이며 두 버퍼는 겹치지 않는다. 비트 복사 뒤
            // 옛 칸은 다시 읽지 않으므로 이중 해제가 없다.
            unsafe {
                ptr::copy_nonoverlapping(
                    self.ptr.as_ptr(),
                    new_ptr.as_ptr(),
                    self.len,
                );
                let old = Layout::array::<T>(self.cap).unwrap();
                alloc::dealloc(self.ptr.as_ptr() as *mut u8, old);
            }
        }
        self.moves += self.len as u64;
        self.reallocs += 1;
        self.ptr = new_ptr;
        self.cap = new_cap;
    }

    /// 끝에 넣는다. 배율 성장이면 분할상환 O(1), 최악 O(n).
    pub fn push(&mut self, x: T) {
        if self.len == self.cap {
            let c = self.next_cap();
            self.realloc(c);
        }
        // SAFETY: len < cap이므로 len번 칸은 할당 안에 있고 비어 있다.
        unsafe { ptr::write(self.ptr.as_ptr().add(self.len), x) };
        self.len += 1;
    }

    /// 끝에서 꺼낸다. `shrink`가 켜져 있으면 1/4 이하로 줄 때
    /// 용량을 절반으로 줄인다. 분할상환 O(1).
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: 옛 len-1번 칸은 초기화되어 있었고, len을 먼저
        // 줄였으므로 이 값은 다시 읽히거나 해제되지 않는다.
        let x = unsafe { ptr::read(self.ptr.as_ptr().add(self.len)) };
        if self.shrink
            && size_of::<T>() != 0
            && self.cap > 4
            && self.len <= self.cap / 4
        {
            self.realloc(self.cap / 2);
        }
        Some(x)
    }

    /// 읽기 전용 슬라이스로 본다. O(1).
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: ptr은 정렬되어 있고 널이 아니며 앞 len칸은
        // 초기화되어 있다. len == 0이면 매달린 포인터도 허용된다.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// 경계를 검사하는 접근. O(1).
    pub fn get(&self, i: usize) -> Option<&T> {
        self.as_slice().get(i)
    }
}

impl<T> Drop for DynArray<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
        if self.cap > 0 && size_of::<T>() != 0 {
            let lay = Layout::array::<T>(self.cap).unwrap();
            // SAFETY: 원소는 모두 꺼내 해제했고, 버퍼는 같은
            // 레이아웃으로 할당된 것이다.
            unsafe { alloc::dealloc(self.ptr.as_ptr() as *mut u8, lay) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::rc::Rc;

    #[test]
    fn random_ops_match_vec() {
        for (seed, g, s) in [
            (1, Growth::Factor(2, 1), false),
            (2, Growth::Factor(3, 2), true),
            (3, Growth::Additive(8), true),
        ] {
            let mut rng = XorShift(seed);
            let mut a = DynArray::new(g, s);
            let mut v: Vec<String> = Vec::new();
            for _ in 0..20_000 {
                if rng.next() % 3 != 0 {
                    let x = rng.next().to_string();
                    a.push(x.clone());
                    v.push(x);
                } else {
                    assert_eq!(a.pop(), v.pop());
                }
                assert_eq!(a.as_slice(), &v[..]);
                assert!(a.len() <= a.capacity());
            }
        }
    }

    #[test]
    fn doubling_moves_below_n() {
        let n = 1_000_000;
        let mut a = DynArray::new(Growth::Factor(2, 1), false);
        for i in 0..n {
            a.push(i);
        }
        // 4 + 8 + ... + 2^19 = 2^20 - 4 < 2n
        assert!(a.moves < 2 * n as u64, "moves = {}", a.moves);
        assert!(a.reallocs <= 20);
    }

    #[test]
    fn additive_moves_quadratic() {
        let n = 10_000u64;
        let mut a = DynArray::new(Growth::Additive(10), false);
        for i in 0..n {
            a.push(i);
        }
        // 대략 n^2 / (2*10) 번 옮긴다.
        assert!(a.moves > n * n / 25);
    }

    #[test]
    fn no_thrash_at_boundary() {
        let mut a = DynArray::new(Growth::Factor(2, 1), true);
        for i in 0..64 {
            a.push(i);
        }
        let r = a.reallocs;
        for i in 0..1000 {
            a.push(i);
            a.pop();
        }
        assert!(a.reallocs - r <= 1);
    }

    #[test]
    fn drops_every_element_once() {
        let rc = Rc::new(());
        {
            let mut a = DynArray::new(Growth::Factor(2, 1), true);
            for _ in 0..1000 {
                a.push(rc.clone());
            }
            for _ in 0..500 {
                a.pop();
            }
            assert_eq!(Rc::strong_count(&rc), 501);
        }
        assert_eq!(Rc::strong_count(&rc), 1);
    }

    #[test]
    fn zero_sized_and_empty() {
        let mut a: DynArray<()> = DynArray::new(Growth::Factor(2, 1), true);
        assert_eq!(a.pop(), None);
        for _ in 0..100 {
            a.push(());
        }
        assert_eq!(a.len(), 100);
        assert_eq!(a.reallocs, 0);
        assert_eq!(a.get(100), None);
    }
}
