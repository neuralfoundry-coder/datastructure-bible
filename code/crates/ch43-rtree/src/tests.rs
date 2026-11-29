use super::*;
use crate::tree::Node;

/// 의존성 없는 xorshift64* 난수.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn f(&mut self, hi: f64) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 * hi
    }
    fn rect(&mut self) -> Rect {
        let (x, y) = (self.f(1000.0), self.f(1000.0));
        Rect::new(x, y, x + self.f(20.0), y + self.f(20.0))
    }
}

/// 모든 잎의 깊이가 같고, 부모 MBR 이 자식을 정확히 덮는지 확인.
fn check<T>(t: &RTree<T>) {
    fn go<T>(n: &Node<T>, d: usize, leaf_d: &mut Option<usize>) -> usize {
        match n {
            Node::Leaf(v) => {
                assert_eq!(*leaf_d.get_or_insert(d), d);
                v.len()
            }
            Node::Inner(v) => {
                let mut c = 0;
                for (r, ch) in v {
                    assert_eq!(*r, ch.rect());
                    c += go(ch, d + 1, leaf_d);
                }
                c
            }
        }
    }
    assert_eq!(go(&t.root, 0, &mut None), t.len());
}

fn sorted(mut v: Vec<u32>) -> Vec<u32> {
    v.sort();
    v
}

#[test]
fn empty_and_single() {
    let mut t: RTree<u32> = RTree::new(4);
    assert!(t.search(&Rect::new(0.0, 0.0, 1.0, 1.0)).is_empty());
    assert!(t.nearest([0.0, 0.0], 3).is_empty());
    t.insert(Rect::point(1.0, 1.0), 7);
    assert_eq!(t.search(&Rect::point(1.0, 1.0)), vec![&7]);
    assert_eq!(t.remove(&Rect::point(1.0, 1.0), |_| true), Some(7));
    assert!(t.is_empty());
}

#[test]
fn random_ops_match_brute_force() {
    let mut rng = Rng(0x1234_5678);
    let mut t = RTree::new(6);
    let mut naive: Vec<(Rect, u32)> = Vec::new();
    for step in 0..4000u32 {
        if rng.next() % 4 != 0 || naive.is_empty() {
            let r = rng.rect();
            t.insert(r, step);
            naive.push((r, step));
        } else {
            let i = (rng.next() as usize) % naive.len();
            let (r, id) = naive.swap_remove(i);
            assert_eq!(t.remove(&r, |&v| v == id), Some(id));
        }
        if step % 97 == 0 {
            check(&t);
            let q = rng.rect();
            let q =
                Rect::new(q.min[0], q.min[1], q.max[0] + 80.0, q.max[1]);
            let got = sorted(t.search(&q).into_iter().copied().collect());
            let want = sorted(
                naive
                    .iter()
                    .filter(|(r, _)| r.intersects(&q))
                    .map(|e| e.1)
                    .collect(),
            );
            assert_eq!(got, want);
        }
    }
    check(&t);
}

#[test]
fn knn_matches_brute_force() {
    let mut rng = Rng(42);
    let items: Vec<(Rect, u32)> =
        (0..3000).map(|i| (rng.rect(), i)).collect();
    let t = bulk_load(items.clone(), 16);
    check(&t);
    for _ in 0..50 {
        let p = [rng.f(1000.0), rng.f(1000.0)];
        let got: Vec<f64> = t.nearest(p, 10).iter().map(|e| e.0).collect();
        let mut all: Vec<f64> =
            items.iter().map(|(r, _)| r.min_dist2(p)).collect();
        all.sort_by(f64::total_cmp);
        assert_eq!(got, all[..10].to_vec());
    }
}

#[test]
fn bulk_load_is_shallow_and_correct() {
    let mut rng = Rng(7);
    let items: Vec<(Rect, u32)> =
        (0..10_000).map(|i| (rng.rect(), i)).collect();
    let t = bulk_load(items.clone(), 32);
    check(&t);
    // 10000 / 32 = 313 잎 -> 10 -> 1: 높이 3.
    assert_eq!(t.height(), 3);
    let q = Rect::new(100.0, 100.0, 300.0, 250.0);
    let got = sorted(t.search(&q).into_iter().copied().collect());
    let want = sorted(
        items
            .iter()
            .filter(|e| e.0.intersects(&q))
            .map(|e| e.1)
            .collect(),
    );
    assert_eq!(got, want);
}

#[test]
fn duplicate_points() {
    let mut t = RTree::new(4);
    for i in 0..100u32 {
        t.insert(Rect::point(5.0, 5.0), i);
    }
    check(&t);
    assert_eq!(t.search(&Rect::point(5.0, 5.0)).len(), 100);
    for i in 0..100u32 {
        assert_eq!(t.remove(&Rect::point(5.0, 5.0), |&v| v == i), Some(i));
    }
    assert!(t.is_empty());
}
