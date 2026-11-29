//! 단조 스택(monotonic stack) 응용.

/// 각 i에 대해 오른쪽에서 처음으로 더 큰 값의 위치.
/// 스택에는 "아직 답을 못 찾은" 인덱스가 값이 감소하는 순서로
/// 쌓인다. 각 인덱스는 한 번 들어가고 한 번 나오므로 O(n).
pub fn next_greater<T: Ord>(a: &[T]) -> Vec<Option<usize>> {
    let mut ans = vec![None; a.len()];
    let mut st: Vec<usize> = Vec::new();
    for i in 0..a.len() {
        while let Some(&j) = st.last() {
            if a[j] < a[i] {
                ans[j] = Some(i);
                st.pop();
            } else {
                break;
            }
        }
        st.push(i);
    }
    ans
}

/// 히스토그램에서 가장 큰 직사각형 넓이. O(n).
pub fn largest_rectangle(h: &[u64]) -> u64 {
    let mut st: Vec<usize> = Vec::new();
    let mut best = 0;
    for i in 0..=h.len() {
        let cur = if i == h.len() { 0 } else { h[i] };
        while let Some(&top) = st.last() {
            if h[top] <= cur {
                break;
            }
            st.pop();
            let left = st.last().map_or(0, |&l| l + 1);
            best = best.max(h[top] * (i - left) as u64);
        }
        st.push(i);
    }
    best
}

/// 주식 스팬: 오늘을 포함해 연속으로 오늘 이하였던 날 수. O(n).
pub fn stock_span(p: &[u32]) -> Vec<usize> {
    let mut st: Vec<usize> = Vec::new();
    let mut out = Vec::with_capacity(p.len());
    for i in 0..p.len() {
        while st.last().is_some_and(|&j| p[j] <= p[i]) {
            st.pop();
        }
        out.push(st.last().map_or(i + 1, |&j| i - j));
        st.push(i);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn examples() {
        let a = [2, 1, 2, 4, 3];
        assert_eq!(
            next_greater(&a),
            vec![Some(3), Some(2), Some(3), None, None]
        );
        assert_eq!(largest_rectangle(&[2, 1, 5, 6, 2, 3]), 10);
        assert_eq!(largest_rectangle(&[]), 0);
        assert_eq!(
            stock_span(&[100, 80, 60, 70, 60, 75, 85]),
            vec![1, 1, 1, 2, 1, 4, 6]
        );
    }

    #[test]
    fn random_against_naive() {
        let mut rng = Rng::new(42);
        for _ in 0..500 {
            let n = rng.below(60) as usize;
            let a: Vec<u64> = (0..n).map(|_| rng.below(10)).collect();
            let ng: Vec<Option<usize>> =
                (0..n).map(|i| (i + 1..n).find(|&j| a[j] > a[i])).collect();
            assert_eq!(next_greater(&a), ng);
            let mut best = 0;
            for l in 0..n {
                let mut m = u64::MAX;
                for r in l..n {
                    m = m.min(a[r]);
                    best = best.max(m * (r - l + 1) as u64);
                }
            }
            assert_eq!(largest_rectangle(&a), best);
            let p: Vec<u32> = a.iter().map(|&x| x as u32).collect();
            let sp: Vec<usize> = (0..n)
                .map(|i| {
                    (0..=i).rev().take_while(|&j| p[j] <= p[i]).count()
                })
                .collect();
            assert_eq!(stock_span(&p), sp);
        }
    }
}
