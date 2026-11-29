use super::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

#[test]
fn morton_round_trip() {
    let mut r = Rng(1);
    for _ in 0..10_000 {
        let (x, y) = (r.next() as u32, (r.next() >> 7) as u32);
        let z = morton::encode(x, y);
        assert_eq!(z, morton::encode_naive(x, y));
        assert_eq!(morton::decode(z), (x, y));
    }
    assert_eq!(morton::encode(0b11, 0b01), 0b0111);
    assert_eq!(morton::encode(u32::MAX, u32::MAX), u64::MAX);
}

#[test]
fn hilbert_is_bijective_and_continuous() {
    for order in 1..=6 {
        let n = 1u64 << order;
        let mut seen = vec![false; (n * n) as usize];
        let mut prev = hilbert::d2xy(order, 0);
        assert_eq!(prev, (0, 0));
        for d in 0..n * n {
            let (x, y) = hilbert::d2xy(order, d);
            assert_eq!(hilbert::xy2d(order, x, y), d);
            assert!(!seen[(y as u64 * n + x as u64) as usize]);
            seen[(y as u64 * n + x as u64) as usize] = true;
            // 연속성: 이웃한 순번은 격자에서도 한 칸 거리다.
            let dist = prev.0.abs_diff(x) + prev.1.abs_diff(y);
            assert!(d == 0 || dist == 1);
            prev = (x, y);
        }
    }
}

#[test]
fn geohash_known_values() {
    // 지오해시 위키 문서의 예: 덴마크 예게스보르 근처.
    assert_eq!(geohash::encode(57.64911, 10.40744, 11), "u4pruydqqvj");
    let (a, b, c, d) = geohash::bounds("u4pruydqqvj").unwrap();
    assert!(a <= 57.64911 && 57.64911 <= b);
    assert!(c <= 10.40744 && 10.40744 <= d);
    assert!(geohash::bounds("u4pa").is_none()); // 'a' 는 없는 문자
}

#[test]
fn geohash_prefix_nesting_and_neighbors() {
    let mut r = Rng(9);
    for _ in 0..2000 {
        let lat = (r.next() % 17_000_000) as f64 / 1e5 - 85.0;
        let lon = (r.next() % 36_000_000) as f64 / 1e5 - 180.0;
        let h = geohash::encode(lat, lon, 9);
        for k in 1..9 {
            assert_eq!(&h[..k], geohash::encode(lat, lon, k));
        }
        let e = geohash::neighbor(&h, 0, 1).unwrap();
        let w = geohash::neighbor(&e, 0, -1).unwrap();
        assert_eq!(w, h);
    }
    assert!(geohash::neighbor("u", 1, 0).is_none()); // 북극 너머

    // 날짜변경선: 동쪽 끝 칸의 동쪽 이웃은 서쪽 끝 칸.
    let east = geohash::neighbor(&geohash::encode(0.1, 179.99, 5), 0, 1);
    assert_eq!(east.unwrap(), geohash::encode(0.1, -179.99, 5));
}

#[test]
fn zindex_matches_brute_force() {
    let mut r = Rng(77);
    let side = 1u64 << zindex::BITS;
    let pts: Vec<((u32, u32), usize)> = (0..20_000)
        .map(|i| (((r.next() % side) as u32, (r.next() % side) as u32), i))
        .collect();
    let idx = zindex::ZIndex::build(pts.clone());
    for _ in 0..200 {
        let x0 = (r.next() % side) as u32;
        let y0 = (r.next() % side) as u32;
        let x1 = (x0 + (r.next() % 3000) as u32).min(side as u32 - 1);
        let y1 = (y0 + (r.next() % 3000) as u32).min(side as u32 - 1);
        let mut want: Vec<usize> = pts
            .iter()
            .filter(|(p, _)| {
                x0 <= p.0 && p.0 <= x1 && y0 <= p.1 && p.1 <= y1
            })
            .map(|e| e.1)
            .collect();
        want.sort();
        for mr in [1, 4, 16, 64] {
            let (got, st) = idx.query((x0, y0), (x1, y1), mr);
            let mut got: Vec<usize> = got.into_iter().copied().collect();
            got.sort();
            assert_eq!(got, want);
            assert!(st.ranges <= mr.max(4) * 4);
        }
        let (got, one) = idx.query_one_range((x0, y0), (x1, y1));
        assert_eq!(got.len(), want.len());
        let (_, many) = idx.query((x0, y0), (x1, y1), 64);
        assert!(many.scanned <= one.scanned);
    }
}

#[test]
fn cover_full_and_point() {
    let m = (1u32 << zindex::BITS) - 1;
    assert_eq!(zindex::cover((0, 0), (m, m), 8), vec![(0, (1 << 32) - 1)]);
    let z = morton::encode(5, 9);
    assert_eq!(zindex::cover((5, 9), (5, 9), 64), vec![(z, z)]);
}
