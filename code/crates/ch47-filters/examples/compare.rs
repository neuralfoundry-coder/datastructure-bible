//! 네 필터의 원소당 비트 수와 실측 거짓 양성률.
use ch47_filters::hash::XorShift;
use ch47_filters::{CuckooFilter, QuotientFilter, Ribbon8, Xor8};

fn main() {
    let n = 1 << 20;
    let mut r = XorShift(7);
    let ks: Vec<u64> = (0..n).map(|_| r.next_u64()).collect();
    let probes: Vec<u64> = (0..1_000_000).map(|_| r.next_u64()).collect();
    let rate = |q: &dyn Fn(&u64) -> bool| {
        probes.iter().filter(|y| q(y)).count() as f64 / probes.len() as f64
    };
    let x = Xor8::build(&ks);
    let rb = Ribbon8::build(&ks, 0.08);
    let nc = n * 95 / 100; // 적재율 95%
    let mut cf = CuckooFilter::new(n, 1);
    for k in &ks[..nc] {
        cf.insert(k).unwrap();
    }
    let nq = n * 9 / 10; // 적재율 90%
    let mut qf = QuotientFilter::new(20, 8, 1);
    for k in &ks[..nq] {
        qf.insert(k);
    }
    let bpe = |bits: f64| bits / n as f64;
    println!("필터        비트/원소  거짓 양성률");
    let cfb = n as f64 * 16.0 / nc as f64;
    println!(
        "쿠쿠(16b)   {:>8.2}  {:.5}%",
        cfb,
        100.0 * rate(&|y| cf.contains(y))
    );
    println!(
        "쿼션트(r8)  {:>8.2}  {:.5}%",
        n as f64 * 11.0 / nq as f64,
        100.0 * rate(&|y| qf.contains(y))
    );
    println!(
        "XOR8        {:>8.2}  {:.5}%",
        bpe(x.size_in_bytes() as f64 * 8.0),
        100.0 * rate(&|y| x.contains(y))
    );
    println!(
        "리본8       {:>8.2}  {:.5}%",
        bpe(rb.size_in_bytes() as f64 * 8.0),
        100.0 * rate(&|y| rb.contains(y))
    );
}
