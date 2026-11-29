//! R*-트리 노드 분할(Beckmann 외 1990).

use crate::rect::Rect;

/// 항목들의 MBR.
pub fn mbr<E>(v: &[E], key: &impl Fn(&E) -> Rect) -> Rect {
    let mut r = key(&v[0]);
    for e in &v[1..] {
        r = r.union(&key(e));
    }
    r
}

/// 넘친 노드 `v`(길이 M+1)를 둘로 나눈다. 각 쪽은 `min` 개 이상.
///
/// 1) 축마다 min·max 좌표로 정렬한 모든 분배의 둘레 합이 가장
///    작은 축을 고르고, 2) 그 축에서 겹침 넓이가 가장 작은(같으면
///    넓이 합이 작은) 분배를 고른다. 비용 O(M log M).
pub fn rstar_split<E>(
    mut v: Vec<E>,
    min: usize,
    key: impl Fn(&E) -> Rect,
) -> (Vec<E>, Vec<E>) {
    let n = v.len();
    debug_assert!(n >= 2 * min);
    let sort = |v: &mut Vec<E>, axis: usize, by_max: bool| {
        v.sort_by(|a, b| {
            let (ra, rb) = (key(a), key(b));
            let (x, y) = if by_max {
                (ra.max[axis], rb.max[axis])
            } else {
                (ra.min[axis], rb.min[axis])
            };
            x.total_cmp(&y)
        })
    };
    // 1단계: 축 고르기(둘레 합 최소).
    let mut best_axis = 0;
    let mut best_margin = f64::INFINITY;
    for axis in 0..2 {
        let mut s = 0.0;
        for by_max in [false, true] {
            sort(&mut v, axis, by_max);
            for k in min..=n - min {
                s += mbr(&v[..k], &key).margin();
                s += mbr(&v[k..], &key).margin();
            }
        }
        if s < best_margin {
            best_margin = s;
            best_axis = axis;
        }
    }
    // 2단계: 그 축에서 분배 고르기(겹침 최소, 다음 넓이 최소).
    let mut best = (f64::INFINITY, f64::INFINITY, false, min);
    for by_max in [false, true] {
        sort(&mut v, best_axis, by_max);
        for k in min..=n - min {
            let (a, b) = (mbr(&v[..k], &key), mbr(&v[k..], &key));
            let cand = (a.overlap(&b), a.area() + b.area());
            if cand.0 < best.0 || (cand.0 == best.0 && cand.1 < best.1) {
                best = (cand.0, cand.1, by_max, k);
            }
        }
    }
    sort(&mut v, best_axis, best.2);
    let right = v.split_off(best.3);
    (v, right)
}
