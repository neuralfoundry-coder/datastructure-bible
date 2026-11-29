//! 정적 비트 벡터 위의 랭크·셀렉트 사전.
//!
//! 512비트(워드 8개)마다 누적 1 개수를 저장한다. 추가 공간은
//! 원래 비트의 64/512 = 12.5%이다.

const WORDS_PER_BLOCK: usize = 8;

/// 읽기 전용 비트 벡터와 랭크 색인.
pub struct RankSelect {
    words: Vec<u64>,
    len: usize,
    /// blocks[j] = 블록 j 앞까지의 1 개수.
    blocks: Vec<u64>,
    ones: usize,
}

impl RankSelect {
    /// 비트 벡터에서 색인을 만든다. O(n / 64).
    pub fn new(words: Vec<u64>, len: usize) -> Self {
        assert!(len <= words.len() * 64);
        let mut words = words;
        words.truncate(len.div_ceil(64));
        if len % 64 != 0 {
            let last = words.len() - 1;
            words[last] &= (1u64 << (len % 64)) - 1; // 꼬리 비트 정리
        }
        let mut blocks = Vec::new();
        let mut acc = 0u64;
        for (i, w) in words.iter().enumerate() {
            if i % WORDS_PER_BLOCK == 0 {
                blocks.push(acc);
            }
            acc += w.count_ones() as u64;
        }
        blocks.push(acc);
        RankSelect {
            words,
            len,
            blocks,
            ones: acc as usize,
        }
    }

    /// `bools`에서 만든다.
    pub fn from_bools(bits: &[bool]) -> Self {
        let mut w = vec![0u64; bits.len().div_ceil(64)];
        for (i, &b) in bits.iter().enumerate() {
            if b {
                w[i / 64] |= 1 << (i % 64);
            }
        }
        Self::new(w, bits.len())
    }

    /// 비트 수.
    pub fn len(&self) -> usize {
        self.len
    }

    /// 비었는지 본다.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// i번째 비트. O(1).
    pub fn get(&self, i: usize) -> bool {
        assert!(i < self.len);
        self.words[i / 64] >> (i % 64) & 1 == 1
    }

    /// rank1(i): 위치 `0..i` 의 1 개수. O(1)(워드 최대 7개 + popcnt).
    pub fn rank1(&self, i: usize) -> usize {
        assert!(i <= self.len);
        let w = i / 64;
        let b = w / WORDS_PER_BLOCK;
        let mut r = self.blocks[b] as usize;
        for k in b * WORDS_PER_BLOCK..w {
            r += self.words[k].count_ones() as usize;
        }
        if i % 64 != 0 {
            let mask = (1u64 << (i % 64)) - 1;
            r += (self.words[w] & mask).count_ones() as usize;
        }
        r
    }

    /// rank0(i) = i - rank1(i).
    pub fn rank0(&self, i: usize) -> usize {
        i - self.rank1(i)
    }

    /// select1(k): k번째(0부터) 1의 위치.
    /// 블록 이진 탐색 + 워드 순회로 O(log n).
    pub fn select1(&self, k: usize) -> Option<usize> {
        if k >= self.ones {
            return None;
        }
        // blocks[b] <= k < blocks[b+1] 인 마지막 b를 찾는다.
        let b = self.blocks.partition_point(|&c| c as usize <= k) - 1;
        let mut left = k - self.blocks[b] as usize;
        let mut w = b * WORDS_PER_BLOCK;
        loop {
            let c = self.words[w].count_ones() as usize;
            if left < c {
                let pos = crate::bits::select_in_word(
                    self.words[w],
                    left as u32,
                )?;
                return Some(w * 64 + pos as usize);
            }
            left -= c;
            w += 1;
        }
    }

    /// 1의 총개수.
    pub fn count_ones(&self) -> usize {
        self.ones
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShift;

    #[test]
    fn small_example() {
        // 위치: 0 1 2 3 4 5 6 7
        // 비트: 1 0 1 1 0 0 1 0
        let bits = [true, false, true, true, false, false, true, false];
        let rs = RankSelect::from_bools(&bits);
        assert_eq!(rs.rank1(0), 0);
        assert_eq!(rs.rank1(4), 3);
        assert_eq!(rs.rank0(8), 4);
        assert_eq!(rs.select1(0), Some(0));
        assert_eq!(rs.select1(3), Some(6));
        assert_eq!(rs.select1(4), None);
        assert!(RankSelect::from_bools(&[]).select1(0).is_none());
    }

    #[test]
    fn random_matches_naive() {
        let mut r = XorShift(12345);
        for n in [1usize, 63, 64, 65, 511, 512, 513, 3000] {
            let density = 1 + r.below(9);
            let bits: Vec<bool> =
                (0..n).map(|_| r.below(10) < density).collect();
            let rs = RankSelect::from_bools(&bits);
            let mut ones = Vec::new();
            let mut acc = 0;
            for i in 0..=n {
                assert_eq!(rs.rank1(i), acc, "rank1({i})");
                if i < n {
                    assert_eq!(rs.get(i), bits[i]);
                    if bits[i] {
                        ones.push(i);
                        acc += 1;
                    }
                }
            }
            for (k, &p) in ones.iter().enumerate() {
                assert_eq!(rs.select1(k), Some(p));
                assert_eq!(rs.rank1(p), k); // rank(select(k)) = k
            }
            assert_eq!(rs.select1(ones.len()), None);
        }
    }

    #[test]
    fn tail_bits_are_ignored() {
        let rs = RankSelect::new(vec![u64::MAX], 10);
        assert_eq!(rs.count_ones(), 10);
        assert_eq!(rs.rank1(10), 10);
    }
}
