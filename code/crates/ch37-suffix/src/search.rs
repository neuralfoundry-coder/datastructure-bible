//! 접미사 배열 위의 패턴 검색.

use std::cmp::Ordering;

/// 텍스트와 접미사 배열을 묶은 색인.
pub struct SuffixIndex<'a> {
    text: &'a [u8],
    sa: Vec<usize>,
}

impl<'a> SuffixIndex<'a> {
    /// SA-IS로 색인을 만든다. O(n).
    pub fn new(text: &'a [u8]) -> Self {
        let sa = crate::sais::suffix_array_bytes(text);
        SuffixIndex { text, sa }
    }

    pub fn sa(&self) -> &[usize] {
        &self.sa
    }

    /// 접미사 `p`의 앞 |pat| 글자와 `pat`을 비교한다.
    fn cmp_prefix(&self, p: usize, pat: &[u8]) -> Ordering {
        let suf = &self.text[p..];
        let k = suf.len().min(pat.len());
        suf[..k].cmp(&pat[..k]).then(if suf.len() < pat.len() {
            Ordering::Less
        } else {
            Ordering::Equal
        })
    }

    /// `pat`으로 시작하는 접미사들이 차지하는 SA 구간 [lo, hi).
    /// 이분 탐색 두 번, 비교마다 O(m)이므로 O(m log n).
    pub fn range(&self, pat: &[u8]) -> (usize, usize) {
        let lo = self.sa.partition_point(|&p| {
            self.cmp_prefix(p, pat) == Ordering::Less
        });
        let hi = self.sa.partition_point(|&p| {
            self.cmp_prefix(p, pat) != Ordering::Greater
        });
        (lo, hi)
    }

    /// 출현 횟수. O(m log n).
    pub fn count(&self, pat: &[u8]) -> usize {
        let (lo, hi) = self.range(pat);
        hi - lo
    }

    /// 출현 위치(오름차순). O(m log n + occ log occ).
    pub fn locate(&self, pat: &[u8]) -> Vec<usize> {
        let (lo, hi) = self.range(pat);
        let mut v = self.sa[lo..hi].to_vec();
        v.sort_unstable();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;

    fn naive_locate(t: &[u8], p: &[u8]) -> Vec<usize> {
        (0..=t.len().saturating_sub(p.len()))
            .filter(|&i| t.len() >= p.len() && &t[i..i + p.len()] == p)
            .collect()
    }

    #[test]
    fn basic() {
        let idx = SuffixIndex::new(b"abracadabra");
        assert_eq!(idx.locate(b"abra"), vec![0, 7]);
        assert_eq!(idx.count(b"a"), 5);
        assert_eq!(idx.count(b"zzz"), 0);
        assert_eq!(idx.count(b""), 11);
    }

    #[test]
    fn random_vs_naive() {
        let rng = Rng::new(4242);
        for _ in 0..300 {
            let t = rng.text(1 + rng.below(100) as usize, 3);
            let idx = SuffixIndex::new(&t);
            for _ in 0..20 {
                let p = rng.text(1 + rng.below(5) as usize, 3);
                assert_eq!(idx.locate(&p), naive_locate(&t, &p));
            }
        }
    }
}
