//! 원소당 비트 수와 해시 개수에 따른 실측 거짓 양성률.
use ch46_bloom::hash::XorShift;
use ch46_bloom::{false_positive_rate, BlockedBloom, BloomFilter};

fn main() {
    let n = 100_000;
    println!("비트/원소  k  이론      표준      블록형");
    for bpe in [4usize, 8, 10, 16] {
        let m = n * bpe;
        let k = ((bpe as f64) * std::f64::consts::LN_2).round() as u32;
        let mut f = BloomFilter::new(m, k, 1);
        let mut b = BlockedBloom::new(m / 512, k, 1);
        let mut rng = XorShift(2024);
        for _ in 0..n {
            let x = rng.next_u64();
            f.insert(&x);
            b.insert(&x);
        }
        let (mut fa, mut fb, t) = (0, 0, 1_000_000);
        for _ in 0..t {
            let y = rng.next_u64();
            fa += f.contains(&y) as u32;
            fb += b.contains(&y) as u32;
        }
        println!(
            "{bpe:>8} {k:>2}  {:.4}%  {:.4}%  {:.4}%",
            100.0 * false_positive_rate(m, n, k),
            100.0 * fa as f64 / t as f64,
            100.0 * fb as f64 / t as f64
        );
    }
}
