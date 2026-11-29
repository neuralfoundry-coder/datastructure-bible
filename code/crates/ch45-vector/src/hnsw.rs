//! HNSW(Malkov–Yashunin 2016/2018): 층마다 근접 그래프를 두고
//! 위층에서 크게 건너뛰고 아래층에서 촘촘히 찾는다.

use crate::util::{l2, Cand, Rng};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

pub struct Hnsw {
    m: usize,
    ef_c: usize,
    ml: f64,
    data: Vec<Vec<f32>>,
    /// links[노드][층] = 이웃 id 목록.
    links: Vec<Vec<Vec<u32>>>,
    entry: Option<u32>,
    top: usize,
    rng: Rng,
}

impl Hnsw {
    /// `m`: 층당 이웃 수(0층은 2m), `ef_c`: 구축 시 후보 폭.
    pub fn new(m: usize, ef_c: usize, seed: u64) -> Self {
        assert!(m >= 2);
        Hnsw {
            m,
            ef_c,
            ml: 1.0 / (m as f64).ln(),
            data: Vec::new(),
            links: Vec::new(),
            entry: None,
            top: 0,
            rng: Rng(seed | 1),
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn cap(&self, layer: usize) -> usize {
        if layer == 0 {
            2 * self.m
        } else {
            self.m
        }
    }

    /// 층 하나에서 탐욕 너비 탐색(논문 알고리즘 2). 가까운 순 `ef` 개.
    fn search_layer(
        &self,
        q: &[f32],
        eps: &[u32],
        ef: usize,
        layer: usize,
    ) -> Vec<Cand> {
        let mut seen: HashSet<u32> = eps.iter().copied().collect();
        // cands: 가까운 것부터 꺼내는 최소 힙, best: 먼 것이 위인 최대 힙.
        let mut cands = BinaryHeap::new();
        let mut best = BinaryHeap::new();
        for &e in eps {
            let c = Cand(l2(q, &self.data[e as usize]), e);
            cands.push(Reverse(c));
            best.push(c);
        }
        while let Some(Reverse(c)) = cands.pop() {
            let worst = best.peek().unwrap().0;
            if c.0 > worst && best.len() >= ef {
                break; // 더 가까워질 가능성이 없다.
            }
            for &nb in &self.links[c.1 as usize][layer] {
                if !seen.insert(nb) {
                    continue;
                }
                let d = l2(q, &self.data[nb as usize]);
                if best.len() < ef || d < best.peek().unwrap().0 {
                    cands.push(Reverse(Cand(d, nb)));
                    best.push(Cand(d, nb));
                    if best.len() > ef {
                        best.pop();
                    }
                }
            }
        }
        best.into_sorted_vec()
    }

    /// 이웃 고르기 휴리스틱(알고리즘 4): 후보 c 가 이미 고른 이웃보다
    /// q 에 더 가까울 때만 고른다. 군집 사이 다리를 남긴다.
    fn select(&self, cands: &[Cand], m: usize) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::with_capacity(m);
        for c in cands {
            if out.len() == m {
                break;
            }
            let v = &self.data[c.1 as usize];
            let ok =
                out.iter().all(|&r| l2(v, &self.data[r as usize]) > c.0);
            if ok {
                out.push(c.1);
            }
        }
        out
    }

    /// 삽입. 기대 O(log n) 층, 층마다 O(ef_c * m) 거리 계산.
    pub fn insert(&mut self, v: Vec<f32>) -> u32 {
        let id = self.data.len() as u32;
        let u = self.rng.unit().max(1e-12);
        let level = (-u.ln() * self.ml).floor() as usize;
        self.data.push(v);
        self.links.push(vec![Vec::new(); level + 1]);
        let Some(mut ep) = self.entry else {
            self.entry = Some(id);
            self.top = level;
            return id;
        };
        let q = self.data[id as usize].clone();
        // 1) 새 노드 층보다 위에서는 가장 가까운 하나만 따라 내려간다.
        for l in (level + 1..=self.top).rev() {
            ep = self.search_layer(&q, &[ep], 1, l)[0].1;
        }
        // 2) 겹치는 층마다 이웃을 골라 양방향으로 잇는다.
        let mut eps = vec![ep];
        for l in (0..=level.min(self.top)).rev() {
            let w = self.search_layer(&q, &eps, self.ef_c, l);
            let nbrs = self.select(&w, self.m);
            for &n in &nbrs {
                self.links[n as usize][l].push(id);
                if self.links[n as usize][l].len() > self.cap(l) {
                    self.shrink(n, l);
                }
            }
            self.links[id as usize][l] = nbrs;
            eps = w.iter().map(|c| c.1).collect();
        }
        if level > self.top {
            self.top = level;
            self.entry = Some(id);
        }
        id
    }

    /// 이웃이 넘친 노드 n 의 l 층 목록을 휴리스틱으로 다시 고른다.
    fn shrink(&mut self, n: u32, l: usize) {
        let base = &self.data[n as usize];
        let mut c: Vec<Cand> = self.links[n as usize][l]
            .iter()
            .map(|&x| Cand(l2(base, &self.data[x as usize]), x))
            .collect();
        c.sort();
        let kept = self.select(&c, self.cap(l));
        self.links[n as usize][l] = kept;
    }

    /// k-NN 질의. `ef` >= k 가 클수록 재현율이 높고 느리다.
    pub fn search(&self, q: &[f32], k: usize, ef: usize) -> Vec<Cand> {
        let Some(mut ep) = self.entry else {
            return Vec::new();
        };
        for l in (1..=self.top).rev() {
            ep = self.search_layer(q, &[ep], 1, l)[0].1;
        }
        let mut w = self.search_layer(q, &[ep], ef.max(k), 0);
        w.truncate(k);
        w
    }

    /// 층별 노드 수(그림·실험용).
    pub fn layer_sizes(&self) -> Vec<usize> {
        let mut s = vec![0; self.top + 1];
        for l in &self.links {
            for x in s.iter_mut().take(l.len()) {
                *x += 1;
            }
        }
        s
    }
}
