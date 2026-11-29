//! 단조 덱(monotonic deque)으로 구하는 슬라이딩 윈도 최댓값.
use crate::ring::RingDeque;

/// 길이 `k` 창마다 최댓값. 덱에는 값이 감소하는 순서로 인덱스를
/// 둔다. 각 인덱스는 한 번 들어가고 한 번 나오므로 O(n).
/// `k == 0`이면 빈 결과.
pub fn window_max<T: Ord + Clone>(a: &[T], k: usize) -> Vec<T> {
    if k == 0 || k > a.len() {
        return Vec::new();
    }
    let mut dq: RingDeque<usize> = RingDeque::new();
    let mut out = Vec::with_capacity(a.len() - k + 1);
    for i in 0..a.len() {
        // 창 밖으로 나간 앞쪽 인덱스를 버린다.
        if dq.front().is_some_and(|&f| f + k <= i) {
            dq.pop_front();
        }
        // 새 값보다 작거나 같은 뒤쪽은 영영 최댓값이 못 된다.
        while dq.back().is_some_and(|&b| a[b] <= a[i]) {
            dq.pop_back();
        }
        dq.push_back(i);
        if i + 1 >= k {
            out.push(a[*dq.front().unwrap()].clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn example() {
        let a = [1, 3, -1, -3, 5, 3, 6, 7];
        assert_eq!(window_max(&a, 3), vec![3, 3, 5, 5, 6, 7]);
        assert!(window_max(&a, 0).is_empty());
        assert!(window_max(&a, 9).is_empty());
        assert_eq!(window_max(&a, 8), vec![7]);
    }

    #[test]
    fn random_against_naive() {
        let mut rng = Rng::new(31);
        for _ in 0..500 {
            let n = rng.below(80) as usize;
            let a: Vec<u64> = (0..n).map(|_| rng.below(20)).collect();
            let k = rng.below(n as u64 + 2) as usize;
            let want: Vec<u64> = if k == 0 || k > n {
                vec![]
            } else {
                a.windows(k).map(|w| *w.iter().max().unwrap()).collect()
            };
            assert_eq!(window_max(&a, k), want);
        }
    }
}
