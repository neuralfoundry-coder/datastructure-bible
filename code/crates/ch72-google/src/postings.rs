//! 역색인 게시 목록(posting list) 압축. 정렬된 문서 번호를
//! 차분(gap)으로 바꾸고 7비트씩 가변 길이로 쓴다(varint).
//! 인코딩·디코딩 $O(n)$, 교집합은 갤럽(지수) 탐색 $O(m log(n/m))$.

/// 정렬된(엄격히 증가) 문서 번호를 압축한다.
pub fn encode(docs: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(docs.len());
    let mut prev = 0u32;
    for (i, &d) in docs.iter().enumerate() {
        assert!(i == 0 || d > prev, "엄격히 증가해야 한다");
        let mut gap = d - if i == 0 { 0 } else { prev };
        loop {
            let byte = (gap & 0x7f) as u8;
            gap >>= 7;
            if gap == 0 {
                out.push(byte);
                break;
            }
            out.push(byte | 0x80); // 계속 비트
        }
        prev = d;
    }
    out
}

/// 손상된 입력이면 None(무한 루프·넘침 없이 거부).
pub fn decode(bytes: &[u8]) -> Option<Vec<u32>> {
    let mut out = Vec::new();
    let (mut cur, mut shift, mut acc) = (0u64, 0u32, 0u64);
    for &b in bytes {
        if shift > 28 {
            return None;
        }
        acc |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            if !out.is_empty() && acc == 0 {
                return None;
            }
            cur += acc;
            if cur > u32::MAX as u64 {
                return None;
            }
            out.push(cur as u32);
            acc = 0;
            shift = 0;
        } else {
            shift += 7;
        }
    }
    (shift == 0).then_some(out)
}

/// 짧은 목록의 각 원소를 긴 목록에서 지수 탐색으로 찾는다.
pub fn intersect(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (s, l) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let mut out = Vec::new();
    let mut lo = 0;
    for &x in s {
        // 불변식: l[..lo]는 모두 x보다 작다.
        let mut bound = 1;
        while lo + bound < l.len() && l[lo + bound] < x {
            bound *= 2;
        }
        let end = (lo + bound + 1).min(l.len());
        match l[lo..end].binary_search(&x) {
            Ok(i) => {
                out.push(x);
                lo += i + 1;
            }
            Err(i) => lo += i,
        }
        if lo >= l.len() {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn rand_set(seed: &mut u64, n: usize, max: u32) -> Vec<u32> {
        let mut s = BTreeSet::new();
        for _ in 0..n {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            s.insert((*seed >> 33) as u32 % max);
        }
        s.into_iter().collect()
    }

    #[test]
    fn roundtrip_and_compression() {
        let mut sd = 3;
        for n in [0, 1, 10, 1000] {
            let d = rand_set(&mut sd, n, 1 << 20);
            let e = encode(&d);
            assert_eq!(decode(&e).unwrap(), d);
        }
        let dense: Vec<u32> = (0..10_000).map(|i| i * 3).collect();
        assert_eq!(encode(&dense).len(), 10_000); // 차분 3 = 1바이트
        assert_eq!(decode(&encode(&[u32::MAX])).unwrap(), vec![u32::MAX]);
    }

    #[test]
    fn rejects_corrupt_input() {
        assert_eq!(decode(&[0x80]), None); // 끝나지 않은 수
        assert_eq!(decode(&[0xff; 6]), None); // 너무 긴 수
        assert_eq!(decode(&[5, 0]), None); // 차분 0 = 중복
    }

    #[test]
    fn intersect_matches_btreeset() {
        let mut sd = 11;
        for (n, m) in [(0, 10), (5, 1000), (100, 100), (2000, 30)] {
            let a = rand_set(&mut sd, n, 5000);
            let b = rand_set(&mut sd, m, 5000);
            let sa: BTreeSet<_> = a.iter().copied().collect();
            let sb: BTreeSet<_> = b.iter().copied().collect();
            let want: Vec<u32> = sa.intersection(&sb).copied().collect();
            assert_eq!(intersect(&a, &b), want);
        }
    }
}
