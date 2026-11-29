//! 병렬 접두사 합(scan). GPU에서 스레드 하나가 원소 하나를 맡는
//! 단계별 알고리즘을, 여기서는 "단계마다 모든 원소를 동시에
//! 갱신한다"는 의미를 지키며 순차로 흉내 낸다.
use std::ops::Add;

/// 힐리스–스틸 포함(inclusive) 스캔. 단계 log2 n, 일 O(n log n).
/// 단계마다 새 배열에 쓰는 이중 버퍼가 GPU 구현과 같다.
pub fn hillis_steele<T: Copy + Add<Output = T>>(a: &[T]) -> Vec<T> {
    let mut cur = a.to_vec();
    let mut d = 1;
    while d < cur.len() {
        let prev = cur.clone(); // 이전 단계 값(동시 읽기)
        for i in d..cur.len() {
            cur[i] = prev[i - d] + prev[i];
        }
        d *= 2;
    }
    cur
}

/// 블렐록 배타(exclusive) 스캔. 일 O(n), 단계 2 log2 n.
/// 길이를 2의 거듭제곱으로 채운 뒤 상향(reduce)·하향(down-sweep).
pub fn blelloch<T: Copy + Add<Output = T>>(a: &[T], zero: T) -> Vec<T> {
    let n = a.len().next_power_of_two();
    let mut x = a.to_vec();
    x.resize(n, zero);
    let mut d = 1;
    while d < n {
        // 같은 단계의 갱신들은 서로 다른 칸을 쓰므로 동시 실행 가능
        for i in (0..n).step_by(2 * d) {
            x[i + 2 * d - 1] = x[i + d - 1] + x[i + 2 * d - 1];
        }
        d *= 2;
    }
    x[n - 1] = zero;
    while d > 1 {
        d /= 2;
        for i in (0..n).step_by(2 * d) {
            let t = x[i + d - 1];
            x[i + d - 1] = x[i + 2 * d - 1];
            x[i + 2 * d - 1] = x[i + 2 * d - 1] + t;
        }
    }
    x.truncate(a.len());
    x
}

/// 스레드 `p`개로 나눈 3단계 포함 스캔:
/// (1) 덩어리별 합 (2) 덩어리 합의 배타 스캔 (3) 덩어리별 스캔.
/// 일 O(n), 스팬 O(n/p + p).
pub fn parallel_scan(a: &[u64], p: usize) -> Vec<u64> {
    let p = p.max(1);
    let chunk = a.len().div_ceil(p).max(1);
    let sums: Vec<u64> = std::thread::scope(|s| {
        let hs: Vec<_> = a
            .chunks(chunk)
            .map(|c| {
                s.spawn(move || {
                    c.iter().fold(0u64, |x, y| x.wrapping_add(*y))
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut offs = Vec::with_capacity(sums.len());
    let mut acc = 0u64;
    for s in &sums {
        offs.push(acc);
        acc = acc.wrapping_add(*s);
    }
    let mut out = vec![0u64; a.len()];
    std::thread::scope(|s| {
        for ((src, dst), off) in
            a.chunks(chunk).zip(out.chunks_mut(chunk)).zip(offs)
        {
            s.spawn(move || {
                let mut acc = off;
                for (x, y) in src.iter().zip(dst) {
                    acc = acc.wrapping_add(*x);
                    *y = acc;
                }
            });
        }
    });
    out
}

/// 스트림 압축: 조건을 만족하는 원소만 순서대로 모은다.
/// 플래그의 배타 스캔이 곧 각 원소의 출력 위치다(GPU 필터의 핵심).
pub fn compact<T: Copy, F: Fn(&T) -> bool>(a: &[T], keep: F) -> Vec<T> {
    let flags: Vec<usize> = a.iter().map(|x| keep(x) as usize).collect();
    let pos = blelloch(&flags, 0);
    let total = match (pos.last(), flags.last()) {
        (Some(p), Some(f)) => p + f,
        _ => 0,
    };
    let mut out: Vec<Option<T>> = vec![None; total];
    // 원소마다 독립적인 흩뿌리기(scatter): 병렬로 해도 충돌 없다.
    for i in 0..a.len() {
        if flags[i] == 1 {
            out[pos[i]] = Some(a[i]);
        }
    }
    out.into_iter().map(|x| x.unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    fn seq_inclusive(a: &[u64]) -> Vec<u64> {
        let mut acc = 0u64;
        a.iter()
            .map(|x| {
                acc = acc.wrapping_add(*x);
                acc
            })
            .collect()
    }

    #[test]
    fn small_example() {
        let a = [3u64, 1, 7, 0, 4, 1, 6, 3];
        assert_eq!(hillis_steele(&a), vec![3, 4, 11, 11, 15, 16, 22, 25]);
        assert_eq!(blelloch(&a, 0), vec![0, 3, 4, 11, 11, 15, 16, 22]);
    }

    #[test]
    fn empty_and_one() {
        assert!(hillis_steele::<u64>(&[]).is_empty());
        assert!(blelloch::<u64>(&[], 0).is_empty());
        assert_eq!(blelloch(&[9u64], 0), vec![0]);
        assert!(parallel_scan(&[], 4).is_empty());
        assert!(compact(&[1, 2, 3], |_| false).is_empty());
    }

    #[test]
    fn random_against_sequential() {
        let mut r = Rng::new(12);
        for _ in 0..200 {
            let n = r.below(3000) as usize;
            let a: Vec<u64> = (0..n).map(|_| r.below(1000)).collect();
            let inc = seq_inclusive(&a);
            assert_eq!(hillis_steele(&a), inc);
            let exc = blelloch(&a, 0);
            for i in 0..n {
                assert_eq!(exc[i] + a[i], inc[i]);
            }
            let p = 1 + r.below(9) as usize;
            assert_eq!(parallel_scan(&a, p), inc);
            let want: Vec<u64> =
                a.iter().copied().filter(|x| x % 3 == 0).collect();
            assert_eq!(compact(&a, |x| x % 3 == 0), want);
        }
    }

    #[test]
    fn non_commutative_operator() {
        // 스캔은 결합법칙만 요구한다. 일차 함수 x -> a*x + b의
        // 합성은 결합적이지만 교환적이지 않다.
        #[derive(Clone, Copy, Debug, PartialEq)]
        struct Aff(u64, u64);
        impl Add for Aff {
            type Output = Aff;
            fn add(self, o: Aff) -> Aff {
                // 먼저 self, 다음 o를 적용
                let a = self.0.wrapping_mul(o.0);
                Aff(a, self.1.wrapping_mul(o.0).wrapping_add(o.1))
            }
        }
        let a: Vec<Aff> = (1..=20).map(|i| Aff(i, 2 * i + 1)).collect();
        let hs = hillis_steele(&a);
        let bl = blelloch(&a, Aff(1, 0)); // 항등원
        let mut acc = Aff(1, 0);
        for i in 0..a.len() {
            assert_eq!(bl[i], acc);
            acc = acc + a[i];
            assert_eq!(hs[i], acc);
        }
    }
}
