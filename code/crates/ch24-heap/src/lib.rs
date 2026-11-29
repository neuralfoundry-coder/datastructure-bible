//! 24장: 이진 힙.
//!
//! - `heap`: 비교 규칙을 바꿀 수 있는 배열 기반 이진 힙
//! - `apps`: 상위 k개, k-way 병합, 실시간 중앙값

pub mod apps;
pub mod heap;

pub use heap::{Compare, FnCompare, Heap, MaxFirst, MinFirst};

#[cfg(test)]
mod tests {
    use super::apps::*;
    use super::*;
    use std::collections::BinaryHeap;

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: u64) -> u64 {
            self.0 =
                self.0.wrapping_mul(6364136223846793005).wrapping_add(3);
            (self.0 >> 33) % n
        }
    }

    #[test]
    fn empty_and_tiny() {
        let mut h: Heap<i32> = Heap::new();
        assert_eq!(h.pop(), None);
        assert_eq!(h.peek(), None);
        assert_eq!(h.replace_top(4), None);
        assert_eq!(h.pop(), Some(4));
        let h = Heap::from_vec(Vec::<i32>::new(), MaxFirst);
        assert!(h.into_sorted_vec().is_empty());
    }

    #[test]
    fn random_ops_match_std() {
        let mut g = Lcg(11);
        let mut a: Heap<u64> = Heap::new();
        let mut b = BinaryHeap::new();
        for _ in 0..50_000 {
            match g.next(3) {
                0 | 1 => {
                    let x = g.next(1000);
                    a.push(x);
                    b.push(x);
                }
                _ => assert_eq!(a.pop(), b.pop()),
            }
            assert_eq!(a.peek(), b.peek());
            assert_eq!(a.len(), b.len());
        }
        assert!(a.is_valid());
    }

    #[test]
    fn heapify_is_linear() {
        for &n in &[1usize, 2, 3, 10, 1000, 100_000] {
            let mut g = Lcg(n as u64);
            let v: Vec<u64> = (0..n).map(|_| g.next(1 << 40)).collect();
            let h = Heap::from_vec(v.clone(), MaxFirst);
            assert!(h.is_valid());
            // Floyd 힙 만들기의 비교 수는 2n을 넘지 않는다.
            assert!(h.comparisons() <= 2 * n as u64, "{n}");
            let mut want = v;
            want.sort();
            assert_eq!(h.into_sorted_vec(), want);
        }
    }

    #[test]
    fn min_heap_and_closure() {
        let h = Heap::from_vec(vec![5, 1, 4, 2, 3], MinFirst);
        assert_eq!(h.peek(), Some(&1));
        let by_len = FnCompare(|a: &&str, b: &&str| b.len().cmp(&a.len()));
        let mut h = Heap::with_compare(by_len);
        for w in ["banana", "fig", "kiwi"] {
            h.push(w);
        }
        assert_eq!(h.pop(), Some("fig"));
    }

    #[test]
    fn apps_work() {
        let xs = [5, 9, 1, 7, 3, 9, 8];
        assert_eq!(top_k(&xs, 3), vec![9, 9, 8]);
        assert_eq!(top_k(&xs, 0), Vec::<i32>::new());
        assert_eq!(top_k(&xs, 99).len(), xs.len());
        let lists = vec![vec![1, 4, 9], vec![], vec![2, 3, 10], vec![5]];
        assert_eq!(merge_k(&lists), vec![1, 2, 3, 4, 5, 9, 10]);
        let mut g = Lcg(5);
        let mut m = RunningMedian::new();
        let mut seen = Vec::new();
        assert_eq!(m.median(), None);
        for _ in 0..2000 {
            let x = g.next(100) as i64 - 50;
            m.push(x);
            seen.push(x);
            seen.sort();
            assert_eq!(m.median(), Some(seen[(seen.len() - 1) / 2]));
        }
    }
}
