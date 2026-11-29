//! 무작위 순서로 삽입한 BST 의 높이 실험.
use crate::{Bst, XorShift};

/// 1..=n 을 무작위 순서로 넣은 BST 높이를 trials 번 재서
/// (평균, 최댓값)을 돌려준다.
pub fn random_bst_height(
    n: usize,
    trials: usize,
    seed: u64,
) -> (f64, isize) {
    let mut rng = XorShift(seed);
    let mut sum = 0isize;
    let mut worst = 0;
    for _ in 0..trials {
        let mut keys: Vec<usize> = (1..=n).collect();
        rng.shuffle(&mut keys);
        let mut t = Bst::new();
        for k in keys {
            t.insert(k, ());
        }
        let h = t.height();
        sum += h;
        worst = worst.max(h);
    }
    (sum as f64 / trials as f64, worst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_is_logarithmic() {
        for n in [1_000usize, 10_000] {
            let (avg, worst) = random_bst_height(n, 20, 7);
            let ln = (n as f64).ln();
            // 이론: 평균 높이 ≈ 4.311 ln n - 1.953 ln ln n
            let theory = 4.311 * ln - 1.953 * ln.ln();
            assert!(avg < theory + 3.0, "avg {avg} theory {theory}");
            assert!(avg > 2.0 * ln, "too short?");
            assert!((worst as f64) < 3.0 * theory);
        }
    }
}
