//! 임베딩 저장소의 기본: 벡터를 int8로 양자화해 4배 줄이고,
//! 내적 기준 top-k를 힙으로 고른다. n개 벡터, 차원 d일 때
//! 질의 $O(n d + n log k)$.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// 대칭 int8 양자화: x ~= scale * q, q in [-127, 127].
pub struct QVec {
    pub scale: f32,
    pub q: Vec<i8>,
}

pub fn quantize(x: &[f32]) -> QVec {
    let m = x.iter().fold(0f32, |a, v| a.max(v.abs()));
    let scale = if m == 0.0 { 1.0 } else { m / 127.0 };
    let q = x.iter().map(|v| (v / scale).round() as i8).collect();
    QVec { scale, q }
}

pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// 질의도 양자화해 정수 내적 후 두 배율을 곱한다.
pub fn qdot(a: &QVec, b: &QVec) -> f32 {
    let s: i32 =
        a.q.iter()
            .zip(&b.q)
            .map(|(&x, &y)| x as i32 * y as i32)
            .sum();
    s as f32 * a.scale * b.scale
}

#[derive(PartialEq, PartialOrd)]
struct Scored(f32, usize);
impl Eq for Scored {}
impl Ord for Scored {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.partial_cmp(o).unwrap()
    }
}

/// 점수가 큰 k개의 (번호, 점수). 크기 k 최소 힙을 유지한다.
pub fn top_k(scores: impl Iterator<Item = f32>, k: usize) -> Vec<usize> {
    let mut h: BinaryHeap<Reverse<Scored>> = BinaryHeap::new();
    for (i, s) in scores.enumerate() {
        assert!(!s.is_nan(), "NaN 점수");
        h.push(Reverse(Scored(s, i)));
        if h.len() > k {
            h.pop();
        }
    }
    let mut v: Vec<Scored> = h.into_iter().map(|r| r.0).collect();
    v.sort_by(|a, b| b.cmp(a));
    v.into_iter().map(|s| s.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rnd(seed: &mut u64) -> f32 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((*seed >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }

    #[test]
    fn heap_topk_equals_sort() {
        let mut s = 1;
        let v: Vec<f32> = (0..1000).map(|_| rnd(&mut s)).collect();
        let mut idx: Vec<usize> = (0..1000).collect();
        idx.sort_by(|&a, &b| v[b].partial_cmp(&v[a]).unwrap());
        assert_eq!(top_k(v.iter().copied(), 10), idx[..10].to_vec());
        assert_eq!(top_k(v.iter().copied(), 0), Vec::<usize>::new());
        assert_eq!(top_k(v[..3].iter().copied(), 10).len(), 3);
    }

    #[test]
    fn int8_recall_is_high() {
        let (n, d, k) = (2000, 64, 10);
        let mut s = 5;
        let db: Vec<Vec<f32>> = (0..n)
            .map(|_| (0..d).map(|_| rnd(&mut s)).collect())
            .collect();
        let qdb: Vec<QVec> = db.iter().map(|x| quantize(x)).collect();
        let mut hit = 0;
        for _ in 0..20 {
            let q: Vec<f32> = (0..d).map(|_| rnd(&mut s)).collect();
            let qq = quantize(&q);
            let exact = top_k(db.iter().map(|x| dot(x, &q)), k);
            let approx = top_k(qdb.iter().map(|x| qdot(x, &qq)), k);
            hit += approx.iter().filter(|i| exact.contains(i)).count();
        }
        let recall = hit as f64 / (20 * k) as f64;
        assert!(recall >= 0.9, "recall {recall}");
    }
}
