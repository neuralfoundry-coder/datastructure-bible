//! rank/select를 지원하는 비트 벡터.

/// 64비트 워드마다 앞쪽 1의 누적 개수를 저장한다.
/// 공간: n비트 + n/64 워드(교육용; 실전은 2단 블록으로 줄인다).
#[derive(Clone, Debug, Default)]
pub struct BitVec {
    words: Vec<u64>,
    cum: Vec<usize>,
    len: usize,
}

impl BitVec {
    /// 불리언 슬라이스로 만든다. O(n).
    pub fn new(bits: &[bool]) -> Self {
        let mut words = vec![0u64; bits.len().div_ceil(64)];
        for (i, &b) in bits.iter().enumerate() {
            if b {
                words[i / 64] |= 1 << (i % 64);
            }
        }
        let mut cum = Vec::with_capacity(words.len() + 1);
        let mut s = 0;
        for w in &words {
            cum.push(s);
            s += w.count_ones() as usize;
        }
        cum.push(s);
        BitVec {
            words,
            cum,
            len: bits.len(),
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// i번째 비트. O(1).
    pub fn get(&self, i: usize) -> bool {
        assert!(i < self.len, "범위 밖");
        self.words[i / 64] >> (i % 64) & 1 == 1
    }

    /// [0, i) 안의 1의 개수. O(1) (popcount 한 번).
    pub fn rank1(&self, i: usize) -> usize {
        assert!(i <= self.len, "범위 밖");
        let (w, b) = (i / 64, i % 64);
        let part = if b == 0 {
            0
        } else {
            (self.words[w] & ((1u64 << b) - 1)).count_ones() as usize
        };
        self.cum[w] + part
    }

    /// [0, i) 안의 0의 개수. O(1).
    pub fn rank0(&self, i: usize) -> usize {
        i - self.rank1(i)
    }

    /// k번째(0부터) 비트 `bit`의 위치. O(log n).
    pub fn select(&self, bit: bool, k: usize) -> Option<usize> {
        let r = |i: usize| if bit { self.rank1(i) } else { self.rank0(i) };
        if r(self.len) <= k {
            return None;
        }
        // r(i) > k 인 가장 작은 i 를 찾으면 답은 i - 1.
        let (mut lo, mut hi) = (0, self.len);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if r(mid + 1) > k {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        Some(lo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;

    #[test]
    fn random_vs_naive() {
        let rng = Rng::new(99);
        for _ in 0..200 {
            let n = rng.below(300) as usize;
            let bits: Vec<bool> =
                (0..n).map(|_| rng.below(3) == 0).collect();
            let bv = BitVec::new(&bits);
            for i in 0..=n {
                let want = bits[..i].iter().filter(|&&b| b).count();
                assert_eq!(bv.rank1(i), want);
            }
            let ones: Vec<usize> = (0..n).filter(|&i| bits[i]).collect();
            for (k, &p) in ones.iter().enumerate() {
                assert_eq!(bv.select(true, k), Some(p));
            }
            assert_eq!(bv.select(true, ones.len()), None);
        }
    }
}
