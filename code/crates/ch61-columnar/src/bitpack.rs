//! 고정 폭 비트 패킹. 값마다 `width`비트만 써서 `u64` 단어에 잇는다.

/// `v`를 담는 데 필요한 최소 비트 수(0이면 0비트).
pub fn bit_width(v: u64) -> u32 {
    64 - v.leading_zeros()
}

/// 비트 단위로 이어 쓰는 버퍼.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BitPacked {
    words: Vec<u64>,
    width: u32,
    len: usize,
}

impl BitPacked {
    /// 모든 값을 `width`비트로 압축한다. O(n).
    ///
    /// # Panics
    /// 값이 `width`비트를 넘거나 `width > 64`이면 패닉한다.
    pub fn pack(values: &[u64], width: u32) -> Self {
        assert!(width <= 64);
        let total = values.len() * width as usize;
        let mut words = vec![0u64; total.div_ceil(64)];
        for (i, &v) in values.iter().enumerate() {
            assert!(width == 64 || v >> width == 0, "값이 폭을 넘음");
            if width == 0 {
                continue;
            }
            let bit = i * width as usize;
            let (w, off) = (bit / 64, (bit % 64) as u32);
            words[w] |= v << off;
            if off + width > 64 {
                // 단어 경계를 넘는 값: 남은 상위 비트를 다음 단어에.
                words[w + 1] |= v >> (64 - off);
            }
        }
        BitPacked {
            words,
            width,
            len: values.len(),
        }
    }

    /// 최댓값에 맞춰 폭을 고른다.
    pub fn pack_auto(values: &[u64]) -> Self {
        let max = values.iter().copied().max().unwrap_or(0);
        Self::pack(values, bit_width(max))
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    /// 압축된 크기(바이트).
    pub fn size_bytes(&self) -> usize {
        self.words.len() * 8
    }

    /// i번째 값을 읽는다. O(1) 임의 접근.
    pub fn get(&self, i: usize) -> u64 {
        assert!(i < self.len);
        if self.width == 0 {
            return 0;
        }
        let bit = i * self.width as usize;
        let (w, off) = (bit / 64, (bit % 64) as u32);
        let mask = if self.width == 64 {
            u64::MAX
        } else {
            (1u64 << self.width) - 1
        };
        let mut v = self.words[w] >> off;
        if off + self.width > 64 {
            v |= self.words[w + 1] << (64 - off);
        }
        v & mask
    }

    /// 전부 풀어낸다. O(n).
    pub fn unpack(&self) -> Vec<u64> {
        (0..self.len).map(|i| self.get(i)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn widths() {
        assert_eq!(bit_width(0), 0);
        assert_eq!(bit_width(1), 1);
        assert_eq!(bit_width(255), 8);
        assert_eq!(bit_width(256), 9);
        assert_eq!(bit_width(u64::MAX), 64);
    }

    #[test]
    fn edge_widths_roundtrip() {
        for w in [0u32, 1, 3, 7, 31, 33, 63, 64] {
            let max = if w == 64 { u64::MAX } else { (1 << w) - 1 };
            let v: Vec<u64> =
                (0..100).map(|i| max.saturating_sub(i % 2)).collect();
            assert_eq!(BitPacked::pack(&v, w).unpack(), v);
        }
        assert!(BitPacked::pack(&[], 5).is_empty());
    }

    #[test]
    fn random_against_vec() {
        let mut r = Rng(7);
        for _ in 0..300 {
            let w = r.below(65) as u32;
            let n = r.below(200) as usize;
            let v: Vec<u64> = (0..n)
                .map(|_| if w == 0 { 0 } else { r.next() >> (64 - w) })
                .collect();
            let p = BitPacked::pack(&v, w);
            assert_eq!(p.unpack(), v);
            assert!(p.size_bytes() <= (n * w as usize).div_ceil(64) * 8);
        }
    }

    #[test]
    #[should_panic]
    fn overflow_value_panics() {
        BitPacked::pack(&[8], 3);
    }
}
