//! 성장 인수에 따른 재할당 횟수와 복사량을 세는 실험.

/// 성장 정책.
#[derive(Clone, Copy, Debug)]
pub enum Policy {
    /// 용량에 고정 칸 수를 더한다.
    Additive(usize),
    /// 용량에 인수를 곱한다(분자/분모).
    Factor(usize, usize),
}

/// 실험 결과.
#[derive(Debug, PartialEq, Eq)]
pub struct Stats {
    /// 재할당 횟수.
    pub reallocs: usize,
    /// 재할당 때 복사한 원소 총수.
    pub copies: usize,
    /// 마지막 용량.
    pub final_cap: usize,
}

/// `n`번 push할 때의 통계를 계산한다. O(n).
pub fn simulate(policy: Policy, n: usize) -> Stats {
    let (mut cap, mut len) = (0usize, 0usize);
    let (mut reallocs, mut copies) = (0, 0);
    for _ in 0..n {
        if len == cap {
            let next = match policy {
                Policy::Additive(k) => cap + k,
                Policy::Factor(p, q) => (cap * p / q).max(cap + 1),
            };
            reallocs += 1;
            copies += len;
            cap = next.max(4);
        }
        len += 1;
    }
    Stats {
        reallocs,
        copies,
        final_cap: cap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubling_copies_less_than_2n() {
        for n in [1usize, 10, 1000, 1 << 20] {
            let s = simulate(Policy::Factor(2, 1), n);
            assert!(s.copies < 2 * n.max(4), "n={n} {s:?}");
        }
    }

    #[test]
    fn additive_is_quadratic() {
        let s = simulate(Policy::Additive(16), 16_000);
        // 대략 n^2 / (2k) = 8,000,000
        assert!(s.copies > 7_000_000, "{s:?}");
    }

    #[test]
    fn print_table() {
        for p in [
            Policy::Additive(16),
            Policy::Factor(3, 2),
            Policy::Factor(2, 1),
        ] {
            let s = simulate(p, 1_000_000);
            println!("{p:?}: {s:?}");
        }
    }
}
