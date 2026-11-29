//! 정렬된 포스팅 리스트의 교집합.

/// 두 포인터 병합. O(|a| + |b|).
pub fn merge(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                out.push(a[i]);
                i += 1;
                j += 1;
            }
        }
    }
    out
}

/// `v[lo..]`에서 `x` 이상인 첫 위치를 지수 탐색 + 이분 탐색으로
/// 찾는다. 답까지의 거리가 d 이면 O(log d).
pub fn gallop(v: &[u32], lo: usize, x: u32) -> usize {
    let mut step = 1;
    let mut hi = lo;
    while hi < v.len() && v[hi] < x {
        hi = lo + step;
        step *= 2;
    }
    let start = lo + step / 4; // 직전 탐침 이후는 x 이상일 수 있다
    let end = hi.min(v.len());
    let start = start.min(end);
    start + v[start..end].partition_point(|&y| y < x)
}

/// 짧은 쪽을 기준으로 긴 쪽을 갤로핑한다.
/// O(|짧은| · log(|긴| / |짧은|)) — 길이 차가 클 때 유리하다.
pub fn galloping(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (s, l) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let (mut j, mut out) = (0, Vec::new());
    for &x in s {
        j = gallop(l, j, x);
        if j == l.len() {
            break;
        }
        if l[j] == x {
            out.push(x);
        }
    }
    out
}

/// 여러 리스트의 교집합: 짧은 것부터 차례로 줄여 간다(SvS).
pub fn intersect_all(lists: &[&[u32]]) -> Vec<u32> {
    let mut sorted: Vec<&[u32]> = lists.to_vec();
    sorted.sort_by_key(|l| l.len());
    let Some((first, rest)) = sorted.split_first() else {
        return Vec::new();
    };
    let mut acc = first.to_vec();
    for l in rest {
        if acc.is_empty() {
            break;
        }
        acc = galloping(&acc, l);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;
    use std::collections::BTreeSet;

    #[test]
    fn gallop_positions() {
        let v = [1, 3, 5, 7, 9, 11, 13];
        for x in 0..15 {
            for lo in 0..=v.len() {
                let want = lo + v[lo..].partition_point(|&y| y < x);
                assert_eq!(gallop(&v, lo, x), want, "x={x} lo={lo}");
            }
        }
    }

    #[test]
    fn random_vs_btreeset() {
        let rng = Rng::new(42);
        for _ in 0..500 {
            let a = rng.sorted_set(rng.below(300) as usize, 1000);
            let b = rng.sorted_set(rng.below(30) as usize, 1000);
            let c = rng.sorted_set(rng.below(600) as usize, 1000);
            let sa: BTreeSet<u32> = a.iter().copied().collect();
            let sb: BTreeSet<u32> = b.iter().copied().collect();
            let sc: BTreeSet<u32> = c.iter().copied().collect();
            let ab: Vec<u32> = sa.intersection(&sb).copied().collect();
            assert_eq!(merge(&a, &b), ab);
            assert_eq!(galloping(&a, &b), ab);
            let abc: Vec<u32> =
                ab.iter().filter(|x| sc.contains(x)).copied().collect();
            assert_eq!(intersect_all(&[&a, &b, &c]), abc);
        }
    }
}
