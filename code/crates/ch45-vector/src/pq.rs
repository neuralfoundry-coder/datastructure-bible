//! 곱 양자화(PQ, Jégou–Douze–Schmid 2011).

use crate::ivf::{kmeans, nearest};
use crate::util::{l2, Cand, Rng};

/// d 차원을 m 조각으로 나누고 조각마다 ks(<= 256) 개 중심을 둔다.
/// 벡터 하나는 m 바이트 부호가 된다.
pub struct Pq {
    m: usize,
    sub: usize,
    /// books[조각][중심] = sub 차원 벡터.
    books: Vec<Vec<Vec<f32>>>,
}

impl Pq {
    pub fn train(
        data: &[Vec<f32>],
        m: usize,
        ks: usize,
        seed: u64,
    ) -> Self {
        let d = data[0].len();
        assert!(d % m == 0 && (1..=256).contains(&ks));
        let sub = d / m;
        let mut rng = Rng(seed | 1);
        let books = (0..m)
            .map(|j| {
                let part: Vec<Vec<f32>> = data
                    .iter()
                    .map(|v| v[j * sub..(j + 1) * sub].to_vec())
                    .collect();
                kmeans(&part, ks, 15, &mut rng)
            })
            .collect();
        Pq { m, sub, books }
    }

    /// 부호화: 조각마다 가장 가까운 중심 번호. O(ks d).
    pub fn encode(&self, v: &[f32]) -> Vec<u8> {
        (0..self.m)
            .map(|j| {
                let s = &v[j * self.sub..(j + 1) * self.sub];
                nearest(&self.books[j], s) as u8
            })
            .collect()
    }

    /// 복원: 중심들을 이어 붙인다.
    pub fn decode(&self, code: &[u8]) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.m * self.sub);
        for (j, &c) in code.iter().enumerate() {
            out.extend_from_slice(&self.books[j][c as usize]);
        }
        out
    }

    /// 비대칭 거리(ADC) 표: table[j][c] = |q_j - 중심_jc|^2.
    /// 한 번 만들면 부호 하나의 거리는 덧셈 m 번이다.
    pub fn adc_table(&self, q: &[f32]) -> Vec<Vec<f32>> {
        (0..self.m)
            .map(|j| {
                let s = &q[j * self.sub..(j + 1) * self.sub];
                self.books[j].iter().map(|c| l2(c, s)).collect()
            })
            .collect()
    }

    pub fn adc(table: &[Vec<f32>], code: &[u8]) -> f32 {
        code.iter()
            .enumerate()
            .map(|(j, &c)| table[j][c as usize])
            .sum()
    }

    /// 부호 배열 전체를 ADC 로 훑어 상위 k 개.
    pub fn search(
        &self,
        codes: &[Vec<u8>],
        q: &[f32],
        k: usize,
    ) -> Vec<Cand> {
        let t = self.adc_table(q);
        let mut r: Vec<Cand> = codes
            .iter()
            .enumerate()
            .map(|(i, c)| Cand(Self::adc(&t, c), i as u32))
            .collect();
        r.sort();
        r.truncate(k);
        r
    }
}
