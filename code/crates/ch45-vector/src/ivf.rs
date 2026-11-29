//! k-평균과 IVF(역 파일) 색인.

use crate::util::{l2, Cand, Rng};

/// 로이드(Lloyd) k-평균. 초기 중심은 무작위 표본. O(iter * n k d).
pub fn kmeans(
    data: &[Vec<f32>],
    k: usize,
    iters: usize,
    rng: &mut Rng,
) -> Vec<Vec<f32>> {
    assert!(k >= 1 && data.len() >= k);
    let d = data[0].len();
    let mut cent: Vec<Vec<f32>> = (0..k)
        .map(|_| data[rng.below(data.len())].clone())
        .collect();
    for _ in 0..iters {
        let mut sum = vec![vec![0.0f64; d]; k];
        let mut cnt = vec![0usize; k];
        for v in data {
            let c = nearest(&cent, v);
            cnt[c] += 1;
            for (s, x) in sum[c].iter_mut().zip(v) {
                *s += *x as f64;
            }
        }
        for c in 0..k {
            if cnt[c] == 0 {
                // 빈 군집은 무작위 점으로 다시 띄운다.
                cent[c] = data[rng.below(data.len())].clone();
            } else {
                for j in 0..d {
                    cent[c][j] = (sum[c][j] / cnt[c] as f64) as f32;
                }
            }
        }
    }
    cent
}

/// 가장 가까운 중심 번호. O(k d).
pub fn nearest(cent: &[Vec<f32>], v: &[f32]) -> usize {
    let mut best = (f32::INFINITY, 0);
    for (i, c) in cent.iter().enumerate() {
        let d = l2(c, v);
        if d < best.0 {
            best = (d, i);
        }
    }
    best.1
}

/// IVF-Flat: 거친 양자화기(중심 nlist 개)와 중심별 목록.
pub struct Ivf {
    pub cent: Vec<Vec<f32>>,
    lists: Vec<Vec<u32>>,
    data: Vec<Vec<f32>>,
}

impl Ivf {
    pub fn build(data: Vec<Vec<f32>>, nlist: usize, seed: u64) -> Self {
        let mut rng = Rng(seed | 1);
        let cent = kmeans(&data, nlist, 10, &mut rng);
        let mut lists = vec![Vec::new(); nlist];
        for (i, v) in data.iter().enumerate() {
            lists[nearest(&cent, v)].push(i as u32);
        }
        Ivf { cent, lists, data }
    }

    /// 목록 크기(균형 확인용).
    pub fn list_sizes(&self) -> Vec<usize> {
        self.lists.iter().map(|l| l.len()).collect()
    }

    /// 질의에 가까운 중심 `nprobe` 개의 목록만 훑는다.
    /// 비용 O(nlist d + (n nprobe / nlist) d).
    pub fn search(&self, q: &[f32], k: usize, nprobe: usize) -> Vec<Cand> {
        let mut order: Vec<Cand> = self
            .cent
            .iter()
            .enumerate()
            .map(|(i, c)| Cand(l2(c, q), i as u32))
            .collect();
        order.sort();
        let mut res: Vec<Cand> = Vec::new();
        for c in order.iter().take(nprobe) {
            for &id in &self.lists[c.1 as usize] {
                res.push(Cand(l2(&self.data[id as usize], q), id));
            }
        }
        res.sort();
        res.truncate(k);
        res
    }
}
