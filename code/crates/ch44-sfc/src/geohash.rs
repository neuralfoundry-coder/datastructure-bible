//! 지오해시: 위도·경도를 번갈아 이분해 base32 문자열로 쓴다.

const B32: &[u8; 32] = b"0123456789bcdefghjkmnpqrstuvwxyz";

/// 길이 `len`(1..=12) 지오해시. 경도 비트가 먼저다. O(len).
pub fn encode(lat: f64, lon: f64, len: usize) -> String {
    assert!((1..=12).contains(&len));
    assert!((-90.0..=90.0).contains(&lat));
    assert!((-180.0..=180.0).contains(&lon));
    let (mut la, mut lo) = ((-90.0, 90.0), (-180.0, 180.0));
    let mut out = String::with_capacity(len);
    let (mut bits, mut ch, mut even) = (0, 0usize, true);
    while out.len() < len {
        let (iv, v) = if even { (&mut lo, lon) } else { (&mut la, lat) };
        let mid = (iv.0 + iv.1) / 2.0;
        ch <<= 1;
        if v >= mid {
            ch |= 1;
            iv.0 = mid;
        } else {
            iv.1 = mid;
        }
        even = !even;
        bits += 1;
        if bits == 5 {
            out.push(B32[ch] as char);
            bits = 0;
            ch = 0;
        }
    }
    out
}

/// 지오해시 칸의 경계 (위도 최소, 위도 최대, 경도 최소, 경도 최대).
/// 잘못된 문자가 있으면 `None`.
pub fn bounds(h: &str) -> Option<(f64, f64, f64, f64)> {
    let (mut la, mut lo) = ((-90.0, 90.0), (-180.0, 180.0));
    let mut even = true;
    for c in h.bytes() {
        let v = B32.iter().position(|&b| b == c)?;
        for i in (0..5).rev() {
            let iv = if even { &mut lo } else { &mut la };
            let mid = (iv.0 + iv.1) / 2.0;
            if (v >> i) & 1 == 1 {
                iv.0 = mid;
            } else {
                iv.1 = mid;
            }
            even = !even;
        }
    }
    Some((la.0, la.1, lo.0, lo.1))
}

/// 같은 길이의 이웃 칸(방향 dlat, dlon 은 -1, 0, 1). 극을 넘으면
/// `None`, 경도는 날짜변경선에서 감싼다.
pub fn neighbor(h: &str, dlat: i32, dlon: i32) -> Option<String> {
    let (a, b, c, d) = bounds(h)?;
    let lat = (a + b) / 2.0 + dlat as f64 * (b - a);
    let mut lon = (c + d) / 2.0 + dlon as f64 * (d - c);
    if !(-90.0..=90.0).contains(&lat) {
        return None;
    }
    if lon > 180.0 {
        lon -= 360.0;
    }
    if lon < -180.0 {
        lon += 360.0;
    }
    Some(encode(lat, lon, h.len()))
}
