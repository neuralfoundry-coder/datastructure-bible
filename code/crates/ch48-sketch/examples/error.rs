//! 지프 스트림에서 세 스케치의 평균 절대 오차 비교.
use ch48_sketch::{zipf_stream, CountMin, CountSketch, SpaceSaving};
use std::collections::HashMap;

fn main() {
    let s = zipf_stream(100_000, 1.1, 1_000_000, 42);
    let mut ex: HashMap<u32, u64> = HashMap::new();
    for &x in &s {
        *ex.entry(x).or_insert(0) += 1;
    }
    let (w, d) = (1024, 4);
    let mut cm = CountMin::new(w, d, 1);
    let mut cu = CountMin::new(w, d, 1).conservative();
    let mut cs = CountSketch::new(w, d + 1, 1);
    let mut ss = SpaceSaving::new(w);
    for &x in &s {
        cm.add(&x, 1);
        cu.add(&x, 1);
        cs.add(&x, 1);
        ss.add(x);
    }
    let mut top: Vec<_> = ex.iter().collect();
    top.sort_by(|a, b| b.1.cmp(a.1));
    println!("상위 원소  실제     CM       CU       CS       SS");
    for (x, &f) in top.iter().take(5) {
        println!(
            "{x:>7} {f:>8} {:>8} {:>8} {:>8} {:>8}",
            cm.estimate(*x),
            cu.estimate(*x),
            cs.estimate(*x),
            ss.estimate(*x)
        );
    }
    let mae = |g: &dyn Fn(u32) -> f64| {
        ex.iter()
            .map(|(&x, &f)| (g(x) - f as f64).abs())
            .sum::<f64>()
            / ex.len() as f64
    };
    println!("서로 다른 원소 {}개, 평균 절대 오차:", ex.len());
    println!("  CM {:.1}", mae(&|x| cm.estimate(&x) as f64));
    println!("  CU {:.1}", mae(&|x| cu.estimate(&x) as f64));
    println!("  CS {:.1}", mae(&|x| cs.estimate(&x) as f64));
}
