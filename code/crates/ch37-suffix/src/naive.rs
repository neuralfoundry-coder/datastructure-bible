//! 기준 구현: 모든 접미사를 만들어 사전순으로 정렬한다.

/// 접미사 시작 위치를 사전순으로 정렬해 돌려준다.
///
/// 비교 한 번이 O(n)이므로 전체 O(n^2 log n). 테스트 기준용이다.
pub fn suffix_array<T: Ord>(s: &[T]) -> Vec<usize> {
    let mut sa: Vec<usize> = (0..s.len()).collect();
    sa.sort_by(|&a, &b| s[a..].cmp(&s[b..]));
    sa
}

/// 이웃한 접미사의 최장 공통 접두사 길이를 직접 센다. O(n^2).
pub fn lcp_array<T: Eq>(s: &[T], sa: &[usize]) -> Vec<usize> {
    let mut lcp = vec![0; sa.len()];
    for i in 1..sa.len() {
        let (a, b) = (&s[sa[i - 1]..], &s[sa[i]..]);
        lcp[i] = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    }
    lcp
}
