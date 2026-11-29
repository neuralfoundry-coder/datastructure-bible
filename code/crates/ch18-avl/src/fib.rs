//! 피보나치 트리: 높이 h 인 AVL 트리 중 노드가 가장 적은 것.
//!
//! N(h) = N(h-1) + N(h-2) + 1, N(0) = 0, N(1) = 1.

/// 높이 h 인 AVL 트리의 최소 노드 수. O(h).
pub fn min_nodes(h: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64); // N(0), N(1)
    if h == 0 {
        return 0;
    }
    for _ in 1..h {
        let c = a + b + 1;
        a = b;
        b = c;
    }
    b
}

/// 노드 n 개로 만들 수 있는 AVL 트리의 최대 높이. O(log n).
pub fn max_height(n: u64) -> u32 {
    let mut h = 0;
    while min_nodes(h + 1) <= n {
        h += 1;
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fib(k: u32) -> u64 {
        let (mut a, mut b) = (0u64, 1u64);
        for _ in 0..k {
            let c = a + b;
            a = b;
            b = c;
        }
        a
    }

    #[test]
    fn matches_fibonacci_identity() {
        // N(h) = F(h + 2) - 1
        for h in 0..60 {
            assert_eq!(min_nodes(h), fib(h + 2) - 1);
        }
    }

    #[test]
    fn height_bound_holds() {
        for n in 1..5000u64 {
            let h = max_height(n) as f64;
            assert!(h <= 1.4405 * ((n + 2) as f64).log2() - 0.3277);
        }
        assert_eq!(max_height(1_000_000), 28);
    }
}
