//! 접두사 배가(prefix doubling): 길이 k 순위로 길이 2k 순위를 만든다.

/// 맨버–마이어스식 배가 알고리즘. 라운드마다 정렬하므로 O(n log^2 n).
///
/// 라운드 k에서 접미사 i의 키는 (rank[i], rank[i+k])이며, 범위를
/// 벗어나면 가장 작은 값(0)을 쓴다. 모든 순위가 달라지면 멈춘다.
pub fn suffix_array<T: Ord + Copy>(s: &[T]) -> Vec<usize> {
    let n = s.len();
    if n == 0 {
        return Vec::new();
    }
    let mut sa: Vec<usize> = (0..n).collect();
    // 첫 순위: 문자 자체의 순서(1부터, 0은 "끝 너머"용)
    sa.sort_by_key(|&i| s[i]);
    let mut rank = vec![0usize; n];
    let mut r = 1;
    for w in 0..n {
        if w > 0 && s[sa[w]] != s[sa[w - 1]] {
            r += 1;
        }
        rank[sa[w]] = r;
    }
    let mut k = 1;
    let mut tmp = vec![0usize; n];
    while r < n {
        let key = |i: usize| {
            let second = if i + k < n { rank[i + k] } else { 0 };
            (rank[i], second)
        };
        sa.sort_by_key(|&i| key(i));
        r = 1;
        tmp[sa[0]] = 1;
        for w in 1..n {
            if key(sa[w]) != key(sa[w - 1]) {
                r += 1;
            }
            tmp[sa[w]] = r;
        }
        std::mem::swap(&mut rank, &mut tmp);
        k *= 2;
    }
    sa
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{naive, testutil::Rng};

    #[test]
    fn banana() {
        assert_eq!(suffix_array(b"banana"), vec![5, 3, 1, 0, 4, 2]);
        assert!(suffix_array::<u8>(b"").is_empty());
        assert_eq!(suffix_array(b"aaaa"), vec![3, 2, 1, 0]);
    }

    #[test]
    fn random_vs_naive() {
        let rng = Rng::new(0x9e37_79b9);
        for _ in 0..300 {
            let n = rng.below(60) as usize;
            let sigma = 1 + rng.below(4) as u8;
            let t = rng.text(n, sigma);
            assert_eq!(suffix_array(&t), naive::suffix_array(&t));
        }
    }
}
