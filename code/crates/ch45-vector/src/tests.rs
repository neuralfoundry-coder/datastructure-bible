use super::*;
use util::{brute_knn, l2, recall, Rng};

/// 군집이 있는 데이터(실제 임베딩처럼 고르지 않다).
fn clustered(n: usize, d: usize, seed: u64) -> Vec<Vec<f32>> {
    let mut r = Rng(seed);
    let centers: Vec<Vec<f32>> = (0..20)
        .map(|_| (0..d).map(|_| r.unit() as f32 * 10.0).collect())
        .collect();
    (0..n)
        .map(|_| {
            let c = &centers[r.below(20)];
            c.iter().map(|x| x + r.unit() as f32 - 0.5).collect()
        })
        .collect()
}

#[test]
fn hnsw_recall_and_edge_cases() {
    let mut h = hnsw::Hnsw::new(8, 64, 3);
    assert!(h.search(&[0.0; 16], 5, 10).is_empty());
    let data = clustered(3000, 16, 11);
    for v in &data {
        h.insert(v.clone());
    }
    let sizes = h.layer_sizes();
    assert_eq!(sizes[0], 3000);
    assert!(sizes.windows(2).all(|w| w[0] >= w[1]));
    let mut r = Rng(5);
    let mut tot = 0.0;
    for _ in 0..100 {
        let q = &data[r.below(data.len())];
        let q: Vec<f32> = q.iter().map(|x| x + 0.1).collect();
        let ex = brute_knn(&data, &q, 10);
        tot += recall(&h.search(&q, 10, 80), &ex);
    }
    assert!(tot / 100.0 > 0.9, "recall {}", tot / 100.0);
}

#[test]
fn hnsw_finds_itself() {
    let data = clustered(500, 8, 2);
    let mut h = hnsw::Hnsw::new(6, 40, 9);
    for v in &data {
        h.insert(v.clone());
    }
    let mut ok = 0;
    for (i, v) in data.iter().enumerate() {
        if h.search(v, 1, 32)[0].1 == i as u32 {
            ok += 1;
        }
    }
    assert!(ok >= 495, "{ok}");
}

#[test]
fn ivf_full_probe_is_exact() {
    let data = clustered(2000, 12, 4);
    let ivf = ivf::Ivf::build(data.clone(), 32, 1);
    assert_eq!(ivf.list_sizes().iter().sum::<usize>(), 2000);
    let mut r = Rng(8);
    let mut part = 0.0;
    for _ in 0..50 {
        let q: Vec<f32> = (0..12).map(|_| r.unit() as f32 * 10.0).collect();
        let ex = brute_knn(&data, &q, 10);
        let ds = |v: &[util::Cand]| -> Vec<f32> {
            v.iter().map(|c| c.0).collect()
        };
        assert_eq!(ds(&ivf.search(&q, 10, 32)), ds(&ex));
        part += recall(&ivf.search(&q, 10, 4), &ex);
    }
    assert!(part / 50.0 > 0.5);
}

#[test]
fn pq_adc_equals_distance_to_reconstruction() {
    let data = clustered(2000, 16, 6);
    let pq = pq::Pq::train(&data, 4, 64, 2);
    let codes: Vec<Vec<u8>> = data.iter().map(|v| pq.encode(v)).collect();
    let q = &data[17];
    let t = pq.adc_table(q);
    for c in codes.iter().take(100) {
        let a = pq::Pq::adc(&t, c);
        let b = l2(q, &pq.decode(c));
        assert!((a - b).abs() < 1e-3 * (1.0 + b));
    }
    // 부호 4 바이트(원본 64 바이트)로도 상위 결과가 꽤 맞는다.
    let ex = brute_knn(&data, q, 10);
    assert!(recall(&pq.search(&codes, q, 50), &ex) >= 0.7);
}

#[test]
fn pq_more_subspaces_less_error() {
    let data = clustered(1500, 16, 10);
    let err = |m: usize| {
        let pq = pq::Pq::train(&data, m, 32, 3);
        data.iter()
            .map(|v| l2(v, &pq.decode(&pq.encode(v))) as f64)
            .sum::<f64>()
    };
    let (e2, e8) = (err(2), err(8));
    assert!(e8 < e2, "{e8} vs {e2}");
}
