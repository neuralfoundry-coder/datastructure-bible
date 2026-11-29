//! 카사이(Kasai et al. 2001) LCP 배열.

/// `lcp[i]` = 접미사 `sa[i-1]`과 `sa[i]`의 최장 공통 접두사 길이
/// (`lcp[0] = 0`). O(n) 시간.
///
/// 핵심 성질: 접미사 i의 h 값이 h이면 접미사 i+1의 값은 h-1 이상.
/// 그래서 h는 전체에서 최대 2n번만 움직인다.
pub fn kasai<T: Eq>(s: &[T], sa: &[usize]) -> Vec<usize> {
    let n = s.len();
    let mut rank = vec![0usize; n];
    for (i, &p) in sa.iter().enumerate() {
        rank[p] = i;
    }
    let mut lcp = vec![0usize; n];
    let mut h = 0usize;
    for i in 0..n {
        if rank[i] == 0 {
            h = 0;
            continue;
        }
        let j = sa[rank[i] - 1];
        while i + h < n && j + h < n && s[i + h] == s[j + h] {
            h += 1;
        }
        lcp[rank[i]] = h;
        h = h.saturating_sub(1);
    }
    lcp
}

/// LCP 배열로 서로 다른 부분 문자열 개수를 센다.
/// 답 = n(n+1)/2 - Σ lcp. O(n).
pub fn distinct_substrings(n: usize, lcp: &[usize]) -> usize {
    n * (n + 1) / 2 - lcp.iter().sum::<usize>()
}

/// 최장 반복 부분 문자열(두 번 이상 나타나는 가장 긴 것)의
/// (시작, 길이). 없으면 None.
pub fn longest_repeat(
    sa: &[usize],
    lcp: &[usize],
) -> Option<(usize, usize)> {
    let (i, &len) = lcp.iter().enumerate().max_by_key(|&(_, v)| *v)?;
    (len > 0).then(|| (sa[i], len))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{naive, sais, testutil::Rng};
    use std::collections::HashSet;

    #[test]
    fn banana() {
        let sa = sais::suffix_array_bytes(b"banana");
        assert_eq!(kasai(b"banana", &sa), vec![0, 1, 3, 0, 0, 2]);
        assert_eq!(
            longest_repeat(&sa, &kasai(b"banana", &sa)),
            Some((1, 3))
        );
    }

    #[test]
    fn random_vs_naive() {
        let rng = Rng::new(777);
        for _ in 0..500 {
            let n = rng.below(50) as usize;
            let t = rng.text(n, 1 + rng.below(3) as u8);
            let sa = sais::suffix_array_bytes(&t);
            let lcp = kasai(&t, &sa);
            assert_eq!(lcp, naive::lcp_array(&t, &sa));
            let mut set = HashSet::new();
            for i in 0..n {
                for j in i + 1..=n {
                    set.insert(&t[i..j]);
                }
            }
            assert_eq!(distinct_substrings(n, &lcp), set.len());
        }
    }
}
