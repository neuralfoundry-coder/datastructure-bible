//! 압축 CSR: 정렬된 이웃 목록을 간격(gap)으로 바꾸고 가변 길이
//! 정수(LEB128 varint)로 저장한다. 웹 그래프 압축의 기본 기법이다.

use crate::csr::Csr;
use crate::Graph;

/// `x`를 7비트씩 끊어 바이트열 끝에 붙인다. 최상위 비트 1은
/// "다음 바이트가 이어진다"는 뜻이다.
pub fn put_varint(out: &mut Vec<u8>, mut x: u64) {
    while x >= 0x80 {
        out.push((x as u8 & 0x7f) | 0x80);
        x >>= 7;
    }
    out.push(x as u8);
}

/// `buf[*pos..]`에서 varint 하나를 읽고 `pos`를 옮긴다.
/// 손상된 입력(10바이트 초과, 버퍼 끝)에는 `None`을 돌려준다.
pub fn get_varint(buf: &[u8], pos: &mut usize) -> Option<u64> {
    let mut x = 0u64;
    for shift in (0..64).step_by(7) {
        let b = *buf.get(*pos)?;
        *pos += 1;
        x |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Some(x);
        }
    }
    None
}

/// 부호 있는 정수를 작은 자연수로: 0, -1, 1, -2, ... → 0, 1, 2, 3.
pub fn zigzag(x: i64) -> u64 {
    ((x << 1) ^ (x >> 63)) as u64
}

pub fn unzigzag(z: u64) -> i64 {
    (z >> 1) as i64 ^ -((z & 1) as i64)
}

/// 간격 + varint로 압축한 CSR.
///
/// 정점 `u`의 정렬된 이웃 `v0 < v1 < ...`을
/// `zigzag(v0 - u), v1 - v0 - 1, v2 - v1 - 1, ...`로 저장한다.
/// 이웃이 번호상 가까울수록(지역성) 바이트 수가 줄어든다.
/// 이웃 나열은 O(차수), `has_edge`도 순차 복호라 O(차수)다.
pub struct CompressedCsr {
    offsets: Vec<usize>,
    degree: Vec<u32>,
    data: Vec<u8>,
}

impl CompressedCsr {
    pub fn from_csr(g: &Csr) -> Self {
        let n = g.vertex_count();
        let mut offsets = Vec::with_capacity(n + 1);
        let mut degree = Vec::with_capacity(n);
        let mut data = Vec::new();
        for u in 0..n {
            offsets.push(data.len());
            let row = g.row(u);
            degree.push(row.len() as u32);
            let mut prev: Option<u32> = None;
            for &v in row {
                match prev {
                    None => {
                        let d = i64::from(v) - u as i64;
                        put_varint(&mut data, zigzag(d));
                    }
                    Some(p) => put_varint(&mut data, u64::from(v - p - 1)),
                }
                prev = Some(v);
            }
        }
        offsets.push(data.len());
        Self {
            offsets,
            degree,
            data,
        }
    }

    /// 압축 데이터와 색인이 쓰는 바이트 수.
    pub fn bytes(&self) -> usize {
        self.data.len() + self.offsets.len() * 8 + self.degree.len() * 4
    }

    /// 이웃 데이터만의 바이트 수(간선당 비트 계산용).
    pub fn payload_bytes(&self) -> usize {
        self.data.len()
    }
}

impl Graph for CompressedCsr {
    fn vertex_count(&self) -> usize {
        self.degree.len()
    }

    fn neighbors(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        let mut pos = self.offsets[u];
        let mut left = self.degree[u];
        let mut prev: Option<i64> = None;
        std::iter::from_fn(move || {
            if left == 0 {
                return None;
            }
            left -= 1;
            let raw = get_varint(&self.data, &mut pos)?;
            let v = match prev {
                None => u as i64 + unzigzag(raw),
                Some(p) => p + 1 + raw as i64,
            };
            prev = Some(v);
            Some(v as usize)
        })
    }

    fn out_degree(&self, u: usize) -> usize {
        self.degree[u] as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_roundtrip_and_sizes() {
        for (x, len) in [(0u64, 1), (127, 1), (128, 2), (16383, 2)] {
            let mut b = Vec::new();
            put_varint(&mut b, x);
            assert_eq!(b.len(), len);
            let mut p = 0;
            assert_eq!(get_varint(&b, &mut p), Some(x));
        }
        let mut b = Vec::new();
        put_varint(&mut b, u64::MAX);
        assert_eq!(b.len(), 10);
        let mut p = 0;
        assert_eq!(get_varint(&b, &mut p), Some(u64::MAX));
    }

    #[test]
    fn corrupted_varint_is_rejected() {
        let mut p = 0;
        assert_eq!(get_varint(&[0x80, 0x80], &mut p), None);
        let mut p = 0;
        assert_eq!(get_varint(&[0xff; 11], &mut p), None);
    }

    #[test]
    fn zigzag_roundtrip() {
        for x in [0i64, -1, 1, -2, 2, i64::MIN, i64::MAX] {
            assert_eq!(unzigzag(zigzag(x)), x);
        }
        assert_eq!(zigzag(-1), 1);
        assert_eq!(zigzag(1), 2);
    }

    #[test]
    fn locality_makes_it_small() {
        // 각 정점이 번호가 가까운 이웃 10개를 갖는 "지역적" 그래프
        let n = 10_000;
        let mut e = Vec::new();
        for u in 0..n {
            for k in 1..=10 {
                e.push((u, (u + k) % n));
            }
        }
        let g = Csr::from_edges(n, &e);
        let c = CompressedCsr::from_csr(&g);
        let bits_per_edge = c.payload_bytes() as f64 * 8.0 / e.len() as f64;
        // CSR의 32비트 대비 4분의 1 이하
        assert!(bits_per_edge <= 8.5, "{bits_per_edge}");
        assert!(c.bytes() < g.bytes());
    }
}
