//! 30장: 펜윅 트리(이진 인덱스 트리).
//!
//! - [`fenwick`]: 점 갱신·접두 합, O(n) 만들기, 접두 합 이진 탐색
//! - [`range`]: 구간 갱신·점 질의, 구간 갱신·구간 질의(두 개의 BIT)
//! - [`fenwick2d`]: 2차원 펜윅 트리
//! - [`inversions`]: 펜윅 트리로 역순쌍 세기

pub mod fenwick;
pub mod fenwick2d;
pub mod inversions;
pub mod range;

/// 최하위 1비트 `x & -x`. `x = 12 (1100b)`이면 `4 (100b)`.
#[inline]
pub fn lsb(x: usize) -> usize {
    x & x.wrapping_neg()
}

/// 테스트용 xorshift 난수 생성기.
#[cfg(test)]
pub(crate) struct Rng(u64);

#[cfg(test)]
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn signed(&mut self, m: i64) -> i64 {
        (self.next() % (2 * m as u64 + 1)) as i64 - m
    }
}

#[cfg(test)]
mod tests {
    use super::lsb;

    #[test]
    fn lsb_examples() {
        assert_eq!(lsb(12), 4);
        assert_eq!(lsb(1), 1);
        assert_eq!(lsb(8), 8);
        assert_eq!(lsb(0), 0);
        for x in 1..1000usize {
            assert_eq!(lsb(x), 1 << x.trailing_zeros());
        }
    }
}
