//! SA-IS(Nong, Zhang, Chan 2009): 유도 정렬로 O(n)에 접미사 배열을 만든다.

const NONE: usize = usize::MAX;

/// 바이트 문자열의 접미사 배열. O(n) 시간, O(n) 추가 공간.
pub fn suffix_array_bytes(s: &[u8]) -> Vec<usize> {
    let v: Vec<usize> = s.iter().map(|&c| c as usize).collect();
    sa_is(&v, 255)
}

/// 정수 문자열 `s`(모든 값 ≤ `upper`)의 접미사 배열.
///
/// 끝에 가상의 감시 문자(sentinel)가 있다고 보고 계산한다.
/// 재귀 한 단계마다 문제 크기가 절반 이하가 되므로 전체 O(n).
pub fn sa_is(s: &[usize], upper: usize) -> Vec<usize> {
    let n = s.len();
    match n {
        0 => return Vec::new(),
        1 => return vec![0],
        2 => {
            return if s[0] < s[1] { vec![0, 1] } else { vec![1, 0] };
        }
        _ => {}
    }
    // 1단계: S/L 형 분류. ls[i] = true 이면 S형(뒤 접미사보다 작다).
    let mut ls = vec![false; n];
    for i in (0..n - 1).rev() {
        ls[i] = if s[i] == s[i + 1] {
            ls[i + 1]
        } else {
            s[i] < s[i + 1]
        };
    }
    // 버킷 경계: sum_l[c] = 문자 c 버킷의 L형 시작,
    // sum_s[c] = 문자 c 버킷의 S형 시작.
    let mut sum_l = vec![0usize; upper + 1];
    let mut sum_s = vec![0usize; upper + 1];
    for i in 0..n {
        if !ls[i] {
            sum_s[s[i]] += 1;
        } else {
            sum_l[s[i] + 1] += 1;
        }
    }
    for c in 0..=upper {
        sum_s[c] += sum_l[c];
        if c < upper {
            sum_l[c + 1] += sum_s[c];
        }
    }
    // LMS(가장 왼쪽 S형) 위치 수집
    let mut lms_map = vec![NONE; n + 1];
    let mut lms = Vec::new();
    for i in 1..n {
        if !ls[i - 1] && ls[i] {
            lms_map[i] = lms.len();
            lms.push(i);
        }
    }
    let mut sa = vec![NONE; n];
    induce(s, &ls, &sum_l, &sum_s, &lms, &mut sa);

    let m = lms.len();
    if m > 0 {
        // 2단계: 정렬된 LMS 부분 문자열에 이름을 붙인다.
        let sorted: Vec<usize> =
            sa.iter().copied().filter(|&v| lms_map[v] != NONE).collect();
        let mut rec = vec![0usize; m];
        let mut name = 0;
        rec[lms_map[sorted[0]]] = 0;
        for i in 1..m {
            let (mut l, mut r) = (sorted[i - 1], sorted[i]);
            let end_of = |p: usize| {
                let k = lms_map[p] + 1;
                if k < m {
                    lms[k]
                } else {
                    n
                }
            };
            let (end_l, end_r) = (end_of(l), end_of(r));
            let mut same = end_l - l == end_r - r;
            if same {
                while l < end_l && s[l] == s[r] {
                    l += 1;
                    r += 1;
                }
                if l == n || r == n || s[l] != s[r] {
                    same = false;
                }
            }
            if !same {
                name += 1;
            }
            rec[lms_map[sorted[i]]] = name;
        }
        // 3단계: 이름이 겹치면 재귀로, 아니면 이름이 곧 순위다.
        let rec_sa = sa_is(&rec, name);
        let sorted_lms: Vec<usize> =
            rec_sa.iter().map(|&i| lms[i]).collect();
        induce(s, &ls, &sum_l, &sum_s, &sorted_lms, &mut sa);
    }
    sa
}

/// LMS 위치를 버킷 끝에 심고, L형을 왼쪽→오른쪽, S형을
/// 오른쪽→왼쪽으로 유도한다.
fn induce(
    s: &[usize],
    ls: &[bool],
    sum_l: &[usize],
    sum_s: &[usize],
    lms: &[usize],
    sa: &mut [usize],
) {
    let n = s.len();
    sa.fill(NONE);
    let mut buf = sum_s.to_vec();
    for &d in lms {
        if d == n {
            continue;
        }
        sa[buf[s[d]]] = d;
        buf[s[d]] += 1;
    }
    buf.copy_from_slice(sum_l);
    sa[buf[s[n - 1]]] = n - 1;
    buf[s[n - 1]] += 1;
    for i in 0..n {
        let v = sa[i];
        if v != NONE && v >= 1 && !ls[v - 1] {
            sa[buf[s[v - 1]]] = v - 1;
            buf[s[v - 1]] += 1;
        }
    }
    buf.copy_from_slice(sum_l);
    for i in (0..n).rev() {
        let v = sa[i];
        if v != NONE && v >= 1 && ls[v - 1] {
            // S형 문자는 뒤에 더 큰 문자가 있으므로 c+1 ≤ upper 이다.
            // 문자 c의 S형 버킷 끝 = 문자 c+1 버킷의 시작.
            let c = s[v - 1] + 1;
            buf[c] -= 1;
            sa[buf[c]] = v - 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{naive, testutil::Rng};

    #[test]
    fn small_cases() {
        assert_eq!(suffix_array_bytes(b"banana"), vec![5, 3, 1, 0, 4, 2]);
        assert_eq!(
            suffix_array_bytes(b"mississippi"),
            naive::suffix_array(b"mississippi")
        );
        assert!(suffix_array_bytes(b"").is_empty());
        assert_eq!(suffix_array_bytes(b"z"), vec![0]);
        assert_eq!(suffix_array_bytes(&[255, 255, 0]), vec![2, 1, 0]);
    }

    #[test]
    fn random_vs_naive() {
        let rng = Rng::new(12345);
        for _ in 0..2000 {
            let n = rng.below(80) as usize;
            let sigma = 1 + rng.below(5) as u8;
            let t = rng.text(n, sigma);
            assert_eq!(suffix_array_bytes(&t), naive::suffix_array(&t));
        }
    }

    #[test]
    fn periodic_and_long() {
        let t: Vec<u8> =
            b"abaab".iter().cycle().take(5000).copied().collect();
        assert_eq!(suffix_array_bytes(&t), naive::suffix_array(&t));
        let fib = {
            let (mut a, mut b) = (b"a".to_vec(), b"ab".to_vec());
            while b.len() < 3000 {
                let c = [b.clone(), a].concat();
                a = b;
                b = c;
            }
            b
        };
        assert_eq!(suffix_array_bytes(&fib), naive::suffix_array(&fib));
    }
}
