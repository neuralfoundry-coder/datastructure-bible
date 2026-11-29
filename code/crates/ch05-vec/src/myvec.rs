//! 표준 `Vec`의 핵심을 따라 만든 동적 배열.
use std::alloc::{self, Layout};
use std::ops::{Deref, DerefMut};
use std::ptr::{self, NonNull};

/// 연속 메모리에 원소를 담는 동적 배열.
///
/// 불변식: (I1) `cap > 0`이면 `ptr`은 `Layout::array::<T>(cap)`로
/// 할당된 블록이다. (I2) `ptr[0..len]`만 초기화되어 있다.
/// (I3) `len <= cap`. ZST는 지원하지 않는다.
pub struct MyVec<T> {
    ptr: NonNull<T>,
    cap: usize,
    len: usize,
}

// SAFETY: MyVec<T>는 T들을 독점 소유하므로 Vec<T>와 같은 조건.
unsafe impl<T: Send> Send for MyVec<T> {}
unsafe impl<T: Sync> Sync for MyVec<T> {}

impl<T> Default for MyVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> MyVec<T> {
    /// 할당 없는 빈 벡터. O(1).
    pub fn new() -> Self {
        assert!(std::mem::size_of::<T>() != 0, "ZST 미지원");
        MyVec {
            ptr: NonNull::dangling(),
            cap: 0,
            len: 0,
        }
    }

    /// 용량을 미리 잡는다. O(1).
    pub fn with_capacity(cap: usize) -> Self {
        let mut v = Self::new();
        if cap > 0 {
            v.realloc_to(cap);
        }
        v
    }

    /// 원소 수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지 여부.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 재할당 없이 담을 수 있는 원소 수.
    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// 용량을 `new_cap`으로 바꾼다(`new_cap >= len`).
    fn realloc_to(&mut self, new_cap: usize) {
        debug_assert!(new_cap >= self.len && new_cap > 0);
        let new_layout = Layout::array::<T>(new_cap).expect("용량 넘침");
        assert!(new_layout.size() <= isize::MAX as usize);
        let raw = if self.cap == 0 {
            // SAFETY: 크기 0이 아닌 layout.
            unsafe { alloc::alloc(new_layout) }
        } else {
            let old = Layout::array::<T>(self.cap).unwrap();
            // SAFETY: (I1) ptr은 old로 할당되었고 새 크기는 0이
            // 아니며 isize::MAX 이하다. 앞 len개는 그대로 옮겨진다.
            unsafe {
                alloc::realloc(
                    self.ptr.as_ptr() as *mut u8,
                    old,
                    new_layout.size(),
                )
            }
        };
        self.ptr = match NonNull::new(raw as *mut T) {
            Some(p) => p,
            None => alloc::handle_alloc_error(new_layout),
        };
        self.cap = new_cap;
    }

    /// 두 배 성장. 첫 할당은 4칸.
    fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 4 } else { 2 * self.cap };
        self.realloc_to(new_cap);
    }

    /// 최소 `additional`칸을 더 확보한다.
    pub fn reserve(&mut self, additional: usize) {
        let need = self.len.checked_add(additional).expect("넘침");
        if need > self.cap {
            self.realloc_to(need.max(2 * self.cap));
        }
    }

    /// 뒤에 추가. 분할상환 O(1).
    pub fn push(&mut self, v: T) {
        if self.len == self.cap {
            self.grow();
        }
        // SAFETY: len < cap, 칸 len은 미초기화(I2).
        unsafe { ptr::write(self.ptr.as_ptr().add(self.len), v) };
        self.len += 1;
    }

    /// 뒤에서 제거. O(1).
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: 칸 len(옛 len-1)은 초기화되어 있었다.
        Some(unsafe { ptr::read(self.ptr.as_ptr().add(self.len)) })
    }

    /// `index` 자리에 끼워 넣는다. O(len - index).
    pub fn insert(&mut self, index: usize, v: T) {
        assert!(index <= self.len, "insert 범위 밖");
        if self.len == self.cap {
            self.grow();
        }
        // SAFETY: index <= len < cap. [index, len)을 한 칸 뒤로
        // 겹쳐 복사(copy)하고, 비게 된 index 칸에 쓴다.
        unsafe {
            let p = self.ptr.as_ptr().add(index);
            ptr::copy(p, p.add(1), self.len - index);
            ptr::write(p, v);
        }
        self.len += 1;
    }

    /// `index` 원소를 빼고 뒤를 당긴다. O(len - index).
    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "remove 범위 밖");
        // SAFETY: index < len. 값을 읽어 낸 뒤 (index, len)을
        // 한 칸 앞으로 당긴다. 그 뒤 마지막 칸은 미초기화로 본다.
        unsafe {
            self.len -= 1;
            let p = self.ptr.as_ptr().add(index);
            let out = ptr::read(p);
            ptr::copy(p.add(1), p, self.len - index);
            out
        }
    }

    /// `index` 원소를 빼고 마지막 원소로 메운다. O(1).
    pub fn swap_remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "swap_remove 범위 밖");
        let last = self.len - 1;
        self.as_mut_slice().swap(index, last);
        self.pop().unwrap()
    }

    /// 길이를 줄인다. 남는 원소는 drop한다. O(len - n).
    pub fn truncate(&mut self, n: usize) {
        while self.len > n {
            drop(self.pop());
        }
    }

    /// 용량을 길이에 맞춘다.
    pub fn shrink_to_fit(&mut self) {
        if self.cap == self.len {
            return;
        }
        if self.len == 0 {
            self.free_buffer();
            self.ptr = NonNull::dangling();
            self.cap = 0;
        } else {
            self.realloc_to(self.len);
        }
    }

    fn free_buffer(&mut self) {
        if self.cap > 0 {
            let layout = Layout::array::<T>(self.cap).unwrap();
            // SAFETY: (I1) 같은 layout으로 할당한 블록.
            unsafe { alloc::dealloc(self.ptr.as_ptr() as *mut u8, layout) }
        }
    }

    /// 슬라이스로 본다.
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: (I2) 앞 len개 초기화. cap==0이면 dangling+0.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// 가변 슬라이스로 본다.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: as_slice와 같고, &mut self로 독점이 보장된다.
        unsafe {
            std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len)
        }
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        // SAFETY: 앞 len개를 제자리에서 drop한 뒤 버퍼를 푼다.
        unsafe {
            ptr::drop_in_place(self.as_mut_slice() as *mut [T]);
        }
        self.free_buffer();
    }
}

impl<T> Deref for MyVec<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T> DerefMut for MyVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T: Clone> Clone for MyVec<T> {
    fn clone(&self) -> Self {
        let mut v = MyVec::with_capacity(self.len);
        for x in self.iter() {
            v.push(x.clone());
        }
        v
    }
}

impl<T> FromIterator<T> for MyVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let it = it.into_iter();
        let mut v = MyVec::with_capacity(it.size_hint().0);
        for x in it {
            v.push(x);
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;
    use std::rc::Rc;

    #[test]
    fn growth_doubles() {
        let mut v = MyVec::new();
        assert_eq!(v.capacity(), 0);
        let mut caps = Vec::new();
        for i in 0..33 {
            v.push(i);
            if caps.last() != Some(&v.capacity()) {
                caps.push(v.capacity());
            }
        }
        assert_eq!(caps, [4, 8, 16, 32, 64]);
        v.shrink_to_fit();
        assert_eq!(v.capacity(), 33);
    }

    #[test]
    fn drops_are_balanced() {
        let t = Rc::new(());
        {
            let mut v: MyVec<Rc<()>> = MyVec::new();
            for _ in 0..100 {
                v.push(Rc::clone(&t));
            }
            v.remove(10);
            v.swap_remove(0);
            v.truncate(50);
            let w = v.clone();
            assert_eq!(Rc::strong_count(&t), 101);
            drop(w);
        }
        assert_eq!(Rc::strong_count(&t), 1);
    }

    #[test]
    fn random_ops_match_std_vec() {
        let mut rng = XorShift(0xdead_beef);
        let mut a: MyVec<u32> = MyVec::new();
        let mut b: Vec<u32> = Vec::new();
        for _ in 0..30_000 {
            let x = rng.next() as u32;
            let n = b.len() as u64;
            match rng.below(7) {
                0 | 1 => {
                    a.push(x);
                    b.push(x);
                }
                2 => assert_eq!(a.pop(), b.pop()),
                3 => {
                    let i = rng.below(n + 1) as usize;
                    a.insert(i, x);
                    b.insert(i, x);
                }
                4 if n > 0 => {
                    let i = rng.below(n) as usize;
                    assert_eq!(a.remove(i), b.remove(i));
                }
                5 if n > 0 => {
                    let i = rng.below(n) as usize;
                    assert_eq!(a.swap_remove(i), b.swap_remove(i));
                }
                6 if n > 0 => {
                    let i = rng.below(n) as usize;
                    a[i] = x;
                    b[i] = x;
                }
                _ => {}
            }
            assert_eq!(a.as_slice(), b.as_slice());
        }
        a.sort_unstable(); // Deref로 슬라이스 메서드를 그대로 쓴다
        b.sort_unstable();
        assert_eq!(&a[..], &b[..]);
    }
}
