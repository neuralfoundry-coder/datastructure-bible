//! 같은 키 집합, 두 접근 패턴(균등·지프)에서 후보 구조의 일을 잰다.
use ch76_design::hist::Histogram;
use ch76_design::set::{FrontCache, KeySet, LinearSet, SortedVecSet};
use ch76_design::zipf::{Rng, Zipf};

const N: usize = 100_000;
const Q: usize = 1_000_000;

fn run(s: &dyn KeySet, keys: &[u64], pick: &mut dyn FnMut() -> usize) {
    let mut h = Histogram::new();
    let start = s.probes();
    let mut before = start;
    for _ in 0..Q {
        assert!(s.contains(keys[pick()]));
        let now = s.probes();
        h.record(now - before);
        before = now;
    }
    println!(
        "  {:<13} 평균 {:>5.2}  p50 {:>2}  p99 {:>2}  max {:>3}  {:>5} KiB",
        s.name(),
        (s.probes() - start) as f64 / Q as f64,
        h.quantile(0.5).unwrap(),
        h.quantile(0.99).unwrap(),
        h.max(),
        s.bytes() / 1024
    );
}

fn main() {
    let mut rng = Rng::new(2026);
    let keys: Vec<u64> = (0..N).map(|_| rng.next_u64() >> 1).collect();
    let sv = SortedVecSet::from_keys(keys.clone());
    let mut lp = LinearSet::new(rng.next_u64(), 0.7);
    for &k in &keys {
        lp.insert(k);
    }
    let fc = FrontCache::new(SortedVecSet::from_keys(keys.clone()), 1024);
    let zipf = Zipf::new(N, 1.0);
    println!("키 {N}개, 조회 {Q}번, 지표 = 조회당 비교·탐사 수");
    for (label, z) in [("균등", false), ("지프 s=1.0", true)] {
        println!("[{label}]");
        let h0 = fc.hits();
        let sets: [&dyn KeySet; 3] = [&sv, &lp, &fc];
        for s in sets {
            let mut r = Rng::new(7);
            let mut pick = || {
                if z {
                    zipf.sample(&mut r)
                } else {
                    r.below(N as u64) as usize
                }
            };
            run(s, &keys, &mut pick);
        }
        println!(
            "  front-cache 적중률 {:.3}",
            (fc.hits() - h0) as f64 / Q as f64
        );
    }
    println!("지프 상위 1024키의 확률 질량 {:.3}", zipf.top_mass(1024));
}
