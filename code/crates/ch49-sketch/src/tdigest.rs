//! t-다이제스트(t-digest): 꼬리를 정밀하게 보는 분위수 스케치.

/// 평균과 무게를 가진 중심(centroid).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Centroid {
    pub mean: f64,
    pub count: f64,
}

/// 병합형 t-다이제스트. 압축 계수 `delta`가 클수록 정확하고 크다.
///
/// 중심 크기 한도: 4·n·q(1-q)/delta (q는 중심의 분위).
/// add는 분할 상환 O(log δ), quantile은 O(δ).
#[derive(Clone, Debug)]
pub struct TDigest {
    delta: f64,
    cents: Vec<Centroid>,
    buf: Vec<Centroid>,
    total: f64,
    min: f64,
    max: f64,
}

impl TDigest {
    pub fn new(delta: f64) -> Self {
        assert!(delta >= 10.0);
        TDigest {
            delta,
            cents: Vec::new(),
            buf: Vec::new(),
            total: 0.0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
        }
    }

    /// 값 하나를 넣는다. NaN은 거부한다.
    pub fn add(&mut self, x: f64) {
        assert!(!x.is_nan(), "NaN은 넣을 수 없다");
        self.min = self.min.min(x);
        self.max = self.max.max(x);
        self.total += 1.0;
        self.buf.push(Centroid {
            mean: x,
            count: 1.0,
        });
        if self.buf.len() as f64 >= 5.0 * self.delta {
            self.compress();
        }
    }

    /// 버퍼와 중심을 정렬해 한도 안에서 이웃끼리 합친다.
    pub fn compress(&mut self) {
        if self.buf.is_empty() {
            return;
        }
        let mut all = std::mem::take(&mut self.cents);
        all.append(&mut self.buf);
        all.sort_by(|a, b| a.mean.total_cmp(&b.mean));
        let n = self.total;
        let mut out: Vec<Centroid> = Vec::new();
        let mut cur = all[0];
        let mut before = 0.0;
        for &c in &all[1..] {
            let w = cur.count + c.count;
            let q = (before + w / 2.0) / n;
            let limit = 4.0 * n * q * (1.0 - q) / self.delta;
            if w <= limit {
                cur.mean += (c.mean - cur.mean) * c.count / w;
                cur.count = w;
            } else {
                before += cur.count;
                out.push(cur);
                cur = c;
            }
        }
        out.push(cur);
        self.cents = out;
    }

    /// 지금까지 넣은 개수.
    pub fn count(&self) -> f64 {
        self.total
    }

    /// 압축 뒤 중심 목록.
    pub fn centroids(&mut self) -> &[Centroid] {
        self.compress();
        &self.cents
    }

    /// q 분위수(0 ≤ q ≤ 1) 추정. 비어 있으면 None.
    pub fn quantile(&mut self, q: f64) -> Option<f64> {
        self.compress();
        if self.cents.is_empty() {
            return None;
        }
        let q = q.clamp(0.0, 1.0);
        let target = q * self.total;
        let c = &self.cents;
        let mut cum = 0.0;
        let mut prev_center = 0.0;
        let mut prev_mean = self.min;
        for ci in c {
            let center = cum + ci.count / 2.0;
            if target < center {
                let span = center - prev_center;
                let t = if span > 0.0 {
                    (target - prev_center) / span
                } else {
                    0.0
                };
                return Some(prev_mean + t * (ci.mean - prev_mean));
            }
            prev_center = center;
            prev_mean = ci.mean;
            cum += ci.count;
        }
        let span = self.total - prev_center;
        let t = if span > 0.0 {
            (target - prev_center) / span
        } else {
            1.0
        };
        Some(prev_mean + t * (self.max - prev_mean))
    }

    /// 다른 다이제스트를 합친다(분산 집계).
    pub fn merge(&mut self, other: &TDigest) {
        let mut o = other.clone();
        o.compress();
        self.buf.extend_from_slice(&o.cents);
        self.total += o.total;
        self.min = self.min.min(o.min);
        self.max = self.max.max(o.max);
        self.compress();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mix64;

    fn data(n: usize, seed: u64, skew: bool) -> Vec<f64> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s = mix64(s);
                let u = (s >> 11) as f64 / (1u64 << 53) as f64;
                if skew {
                    -(1.0 - u).ln() * 10.0 // 지수분포(응답 시간 흉내)
                } else {
                    u
                }
            })
            .collect()
    }

    fn rank_err(sorted: &[f64], v: f64, q: f64) -> f64 {
        let r = sorted.partition_point(|&x| x < v) as f64;
        (r / sorted.len() as f64 - q).abs()
    }

    #[test]
    fn empty_and_single() {
        let mut t = TDigest::new(100.0);
        assert_eq!(t.quantile(0.5), None);
        t.add(3.0);
        assert_eq!(t.quantile(0.5), Some(3.0));
    }

    #[test]
    fn quantiles_match_sorted() {
        for skew in [false, true] {
            let xs = data(50_000, 9, skew);
            let mut t = TDigest::new(100.0);
            for &x in &xs {
                t.add(x);
            }
            let mut s = xs.clone();
            s.sort_by(f64::total_cmp);
            for q in [0.001, 0.01, 0.1, 0.5, 0.9, 0.99, 0.999] {
                let v = t.quantile(q).unwrap();
                let e = rank_err(&s, v, q);
                // 꼬리일수록 오차가 작아야 한다
                let tol = if q < 0.02 || q > 0.98 { 0.002 } else { 0.01 };
                assert!(e < tol, "skew={skew} q={q} e={e}");
            }
            assert!(t.centroids().len() < 1000);
        }
    }

    #[test]
    fn merge_of_parts() {
        let xs = data(40_000, 5, true);
        let mut parts: Vec<TDigest> =
            (0..4).map(|_| TDigest::new(100.0)).collect();
        for (i, &x) in xs.iter().enumerate() {
            parts[i % 4].add(x);
        }
        let mut all = TDigest::new(100.0);
        for p in &parts {
            all.merge(p);
        }
        assert_eq!(all.count(), 40_000.0);
        let mut s = xs.clone();
        s.sort_by(f64::total_cmp);
        for q in [0.01, 0.5, 0.99] {
            let v = all.quantile(q).unwrap();
            assert!(rank_err(&s, v, q) < 0.01);
        }
    }
}
