//! 범프 할당기(bump allocator): 힙 할당의 가장 단순한 모형.

use crate::layout::align_up;

/// 고정 크기 바이트 영역에서 앞으로만 잘라 주는 할당기.
///
/// 표현 불변식: `next <= buf.len()`. 개별 해제는 없고
/// `reset`으로 한꺼번에 비운다. `alloc`은 O(1).
pub struct Bump {
    buf: Vec<u8>,
    next: usize,
}

/// 할당된 구간(오프셋과 길이). 실제 포인터 대신 오프셋을
/// 돌려주므로 unsafe 없이 안전하게 쓸 수 있다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    /// 영역 안 시작 오프셋.
    pub off: usize,
    /// 바이트 수.
    pub len: usize,
}

impl Bump {
    /// `cap`바이트짜리 영역을 만든다. O(cap).
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: vec![0; cap],
            next: 0,
        }
    }

    /// 정렬을 지켜 `size`바이트를 잘라 준다. 모자라면 `None`.
    /// 넘침 검사를 위해 `checked_add`를 쓴다. O(1).
    pub fn alloc(&mut self, size: usize, align: usize) -> Option<Block> {
        let start = align_up(self.next, align);
        let end = start.checked_add(size)?;
        if end > self.buf.len() {
            return None;
        }
        self.next = end;
        Some(Block {
            off: start,
            len: size,
        })
    }

    /// 블록의 바이트를 빌린다.
    pub fn bytes_mut(&mut self, b: Block) -> &mut [u8] {
        &mut self.buf[b.off..b.off + b.len]
    }

    /// 사용한 바이트(패딩 포함).
    pub fn used(&self) -> usize {
        self.next
    }

    /// 전부 해제한다. O(1). 이전 블록은 더 이상 유효하지 않다.
    pub fn reset(&mut self) {
        self.next = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn blocks_aligned_and_disjoint() {
        let mut rng = XorShift(5);
        let mut a = Bump::with_capacity(1 << 16);
        let mut got: Vec<Block> = Vec::new();
        loop {
            let size = (rng.next() % 40) as usize;
            let align = 1usize << (rng.next() % 5);
            match a.alloc(size, align) {
                Some(b) => {
                    assert_eq!(b.off % align, 0);
                    if let Some(p) = got.last() {
                        assert!(p.off + p.len <= b.off);
                    }
                    got.push(b);
                }
                None => break,
            }
        }
        assert!(a.used() <= 1 << 16);
        assert!(got.len() > 100);
    }

    #[test]
    fn exhaustion_and_reset() {
        let mut a = Bump::with_capacity(16);
        assert!(a.alloc(8, 8).is_some());
        assert!(a.alloc(1, 1).is_some());
        assert!(a.alloc(8, 8).is_none());
        assert!(a.alloc(usize::MAX, 1).is_none());
        a.reset();
        let b = a.alloc(16, 16).unwrap();
        a.bytes_mut(b).fill(7);
        assert_eq!(a.used(), 16);
    }
}
