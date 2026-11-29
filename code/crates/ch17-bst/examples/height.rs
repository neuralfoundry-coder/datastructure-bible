//! 무작위 BST 높이 실험: cargo run --release --example height
use ch17_bst::height::random_bst_height;

fn main() {
    println!(
        "{:>9} {:>8} {:>6} {:>8} {:>6}",
        "n", "평균", "최대", "4.311ln", "log2"
    );
    for e in [10u32, 12, 14, 16, 18] {
        let n = 1usize << e;
        let (avg, worst) = random_bst_height(n, 20, 42);
        let ln = (n as f64).ln();
        let th = 4.311 * ln - 1.953 * ln.ln();
        println!("{n:>9} {avg:>8.1} {worst:>6} {th:>8.1} {e:>6}");
    }
}
