//! 역순쌍(inversion) 세기: 좌표 압축 + 펜윅 트리, O(n log n).

use crate::fenwick::Fenwick;

/// `i < j`이고 `a[i] > a[j]`인 쌍의 수.
pub fn count_inversions<T: Ord>(a: &[T]) -> u64 {
    // 좌표 압축: 값을 순위 0..m으로 바꾼다 (같은 값은 같은 순위).
    let mut sorted: Vec<&T> = a.iter().collect();
    sorted.sort();
    sorted.dedup();
    let rank = |x: &T| sorted.binary_search(&x).unwrap();
    let mut f = Fenwick::<u64>::new(sorted.len());
    let mut inv = 0;
    for (seen, x) in a.iter().enumerate() {
        let r = rank(x);
        // 지금까지 본 값 중 x 이하인 것의 수를 빼면 x보다 큰 것의 수
        inv += seen as u64 - f.prefix(r + 1);
        f.add(r, 1);
    }
    inv
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeMap;

    /// 비교용: 표준 BTreeMap으로 "지금까지 본 값 중 x보다 큰 것"을 센다.
    fn with_btree(a: &[i64]) -> u64 {
        let mut m: BTreeMap<i64, u64> = BTreeMap::new();
        let mut inv = 0;
        for &x in a {
            inv += m.range(x + 1..).map(|(_, c)| c).sum::<u64>();
            *m.entry(x).or_insert(0) += 1;
        }
        inv
    }

    #[test]
    fn small_cases() {
        assert_eq!(count_inversions::<i32>(&[]), 0);
        assert_eq!(count_inversions(&[3, 1, 2]), 2);
        assert_eq!(count_inversions(&[5, 4, 3, 2, 1]), 10);
        assert_eq!(count_inversions(&[2, 2, 2]), 0);
        assert_eq!(count_inversions(&["b", "a"]), 1);
    }

    #[test]
    fn random_vs_btree() {
        let mut rng = Rng::new(60);
        for _ in 0..200 {
            let n = rng.below(80);
            let a: Vec<i64> = (0..n).map(|_| rng.signed(20)).collect();
            assert_eq!(count_inversions(&a), with_btree(&a));
        }
    }
}
