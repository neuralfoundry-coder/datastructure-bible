//! 행렬 전치: 순진한 이중 루프 vs 캐시 무시 재귀 분할.

/// 행 우선 `rows x cols` 행렬 `a`를 전치해 `b`(cols x rows)에 쓴다.
/// 읽기·쓰기 위치를 `touch(is_write, index)`로 알린다.
/// O(rows*cols). 미스는 행렬이 캐시보다 크면 원소당 약 1번.
pub fn naive<T: Copy, F: FnMut(bool, usize)>(
    a: &[T],
    b: &mut [T],
    rows: usize,
    cols: usize,
    mut touch: F,
) {
    for i in 0..rows {
        for j in 0..cols {
            touch(false, i * cols + j);
            touch(true, j * rows + i);
            b[j * rows + i] = a[i * cols + j];
        }
    }
}

/// 긴 변을 반으로 나누는 재귀 전치. 조각이 `base` 이하이면 직접.
/// 캐시 크기를 모르고도 미스가 O(1 + rows*cols/B)이다
/// (키 큰 캐시 가정 M = Ω(B^2)).
pub fn oblivious<T: Copy, F: FnMut(bool, usize)>(
    a: &[T],
    b: &mut [T],
    rows: usize,
    cols: usize,
    touch: &mut F,
) {
    rec(a, b, rows, cols, (0, rows), (0, cols), touch);
}

fn rec<T: Copy, F: FnMut(bool, usize)>(
    a: &[T],
    b: &mut [T],
    rows: usize,
    cols: usize,
    (r0, r1): (usize, usize),
    (c0, c1): (usize, usize),
    touch: &mut F,
) {
    let (dr, dc) = (r1 - r0, c1 - c0);
    if dr * dc <= 16 {
        for i in r0..r1 {
            for j in c0..c1 {
                touch(false, i * cols + j);
                touch(true, j * rows + i);
                b[j * rows + i] = a[i * cols + j];
            }
        }
    } else if dr >= dc {
        let m = r0 + dr / 2;
        rec(a, b, rows, cols, (r0, m), (c0, c1), touch);
        rec(a, b, rows, cols, (m, r1), (c0, c1), touch);
    } else {
        let m = c0 + dc / 2;
        rec(a, b, rows, cols, (r0, r1), (c0, m), touch);
        rec(a, b, rows, cols, (r0, r1), (m, c1), touch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cachesim::CacheSim;
    use crate::Rng;

    #[test]
    fn same_result_random_shapes() {
        let mut r = Rng::new(3);
        for _ in 0..100 {
            let rows = r.below(40) as usize;
            let cols = r.below(40) as usize;
            let a: Vec<u32> =
                (0..rows * cols).map(|_| r.next_u64() as u32).collect();
            let mut b1 = vec![0; rows * cols];
            let mut b2 = vec![0; rows * cols];
            naive(&a, &mut b1, rows, cols, |_, _| {});
            oblivious(&a, &mut b2, rows, cols, &mut |_, _| {});
            assert_eq!(b1, b2);
            for i in 0..rows {
                for j in 0..cols {
                    assert_eq!(b1[j * rows + i], a[i * cols + j]);
                }
            }
        }
    }

    #[test]
    fn oblivious_fewer_misses() {
        let n = 512;
        let a: Vec<u64> = (0..(n * n) as u64).collect();
        let mut b = vec![0u64; n * n];
        let base_b = n * n * 8; // b 배열의 가짜 시작 주소
        let mut c1 = CacheSim::new(16 * 1024, 64);
        naive(&a, &mut b, n, n, |w, i| {
            c1.access(if w { base_b } else { 0 } + i * 8);
        });
        let mut c2 = CacheSim::new(16 * 1024, 64);
        oblivious(&a, &mut b, n, n, &mut |w, i| {
            c2.access(if w { base_b } else { 0 } + i * 8);
        });
        println!("transpose misses naive={} rec={}", c1.misses, c2.misses);
        assert!(c2.misses * 3 < c1.misses);
    }
}
