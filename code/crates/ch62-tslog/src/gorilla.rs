//! 페이스북 고릴라(VLDB 2015)식 시계열 압축.
//! 타임스탬프는 델타의 델타, 값은 앞 값과의 XOR로 부호화한다.
use crate::bits::{BitReader, BitWriter};

/// 압축된 (시각, 값) 블록. 시각은 초 단위 `i64`.
#[derive(Debug, Clone)]
pub struct Block {
    bytes: Vec<u8>,
    nbits: usize,
    count: usize,
}

/// 부호기 상태. 한 점 추가는 O(1).
#[derive(Debug, Default)]
pub struct Encoder {
    w: BitWriter,
    count: usize,
    t_prev: i64,
    delta_prev: i64,
    v_prev: u64,
    lead: u32,
    trail: u32,
}

impl Encoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 시각은 앞 점보다 크거나 같아야 한다(정렬된 입력).
    pub fn push(&mut self, t: i64, v: f64) {
        let bits = v.to_bits();
        if self.count == 0 {
            self.w.write(t as u64, 64);
            self.w.write(bits, 64);
            self.t_prev = t;
            self.v_prev = bits;
            self.lead = u32::MAX; // 아직 창이 없다.
            self.count = 1;
            return;
        }
        assert!(t >= self.t_prev, "시각이 거꾸로 감");
        let delta = t - self.t_prev;
        self.put_dod(delta - self.delta_prev);
        self.delta_prev = delta;
        self.t_prev = t;
        self.put_xor(bits);
        self.count += 1;
    }

    /// 델타의 델타를 접두 부호로 쓴다(논문 표를 2의 보수 범위로 맞춤).
    fn put_dod(&mut self, d: i64) {
        let w = &mut self.w;
        match d {
            0 => w.write(0b0, 1),
            -64..=63 => {
                w.write(0b10, 2);
                w.write(d as u64, 7);
            }
            -256..=255 => {
                w.write(0b110, 3);
                w.write(d as u64, 9);
            }
            -2048..=2047 => {
                w.write(0b1110, 4);
                w.write(d as u64, 12);
            }
            _ => {
                w.write(0b1111, 4);
                w.write(d as u64, 64);
            }
        }
    }

    fn put_xor(&mut self, bits: u64) {
        let x = bits ^ self.v_prev;
        self.v_prev = bits;
        if x == 0 {
            self.w.write(0, 1); // 같은 값: 1비트.
            return;
        }
        self.w.write(1, 1);
        // 선행 0은 5비트에 담기므로 31로 자른다.
        let lead = x.leading_zeros().min(31);
        let trail = x.trailing_zeros();
        if self.lead != u32::MAX && lead >= self.lead && trail >= self.trail
        {
            // 앞 창 안에 들어간다: 의미 비트만.
            self.w.write(0, 1);
            let n = 64 - self.lead - self.trail;
            self.w.write(x >> self.trail, n);
        } else {
            let n = 64 - lead - trail; // 1..=64
            self.w.write(1, 1);
            self.w.write(lead as u64, 5);
            self.w.write((n - 1) as u64, 6); // 64를 6비트에: n-1.
            self.w.write(x >> trail, n);
            self.lead = lead;
            self.trail = trail;
        }
    }

    pub fn finish(self) -> Block {
        let (bytes, nbits) = self.w.into_bytes();
        Block {
            bytes,
            nbits,
            count: self.count,
        }
    }
}

/// 부호 확장: 하위 `n`비트를 부호 있는 정수로.
fn sext(v: u64, n: u32) -> i64 {
    let s = 64 - n;
    ((v << s) as i64) >> s
}

impl Block {
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn size_bytes(&self) -> usize {
        self.bytes.len()
    }

    /// 전부 푼다. 손상된 블록이면 `None`. O(n).
    pub fn decode(&self) -> Option<Vec<(i64, f64)>> {
        let mut r = BitReader::new(&self.bytes, self.nbits);
        let mut out = Vec::new();
        if self.count == 0 {
            return Some(out);
        }
        let mut t = r.read(64)? as i64;
        let mut v = r.read(64)?;
        out.push((t, f64::from_bits(v)));
        let (mut delta, mut lead, mut trail) = (0i64, 0u32, 0u32);
        for _ in 1..self.count {
            let dod = if r.read(1)? == 0 {
                0
            } else if r.read(1)? == 0 {
                sext(r.read(7)?, 7)
            } else if r.read(1)? == 0 {
                sext(r.read(9)?, 9)
            } else if r.read(1)? == 0 {
                sext(r.read(12)?, 12)
            } else {
                r.read(64)? as i64
            };
            delta = delta.checked_add(dod)?;
            t = t.checked_add(delta)?;
            if r.read(1)? == 1 {
                if r.read(1)? == 1 {
                    lead = r.read(5)? as u32;
                    let n = r.read(6)? as u32 + 1;
                    if lead + n > 64 {
                        return None; // 손상된 창.
                    }
                    trail = 64 - lead - n;
                }
                let n = 64 - lead - trail;
                v ^= r.read(n)? << trail;
            }
            out.push((t, f64::from_bits(v)));
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    fn enc(pts: &[(i64, f64)]) -> Block {
        let mut e = Encoder::new();
        for &(t, v) in pts {
            e.push(t, v);
        }
        e.finish()
    }

    fn same(a: &[(i64, f64)], b: &[(i64, f64)]) -> bool {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| x.0 == y.0 && x.1.to_bits() == y.1.to_bits())
    }

    #[test]
    fn regular_series_is_tiny() {
        // 60초 간격, 값이 거의 안 변하는 게이지: 점당 2비트 남짓.
        let pts: Vec<(i64, f64)> = (0..120)
            .map(|i| {
                (1_700_000_000 + 60 * i, if i < 60 { 12.0 } else { 13.0 })
            })
            .collect();
        let b = enc(&pts);
        assert!(same(&b.decode().unwrap(), &pts));
        assert!(b.size_bytes() < 64, "{} 바이트", b.size_bytes());
    }

    #[test]
    fn special_values() {
        let pts = vec![
            (0, f64::NAN),
            (1, -0.0),
            (2, 0.0),
            (2, f64::INFINITY),
            (1_000_000, f64::MIN_POSITIVE),
            (i64::MAX / 2, -1.5),
        ];
        assert!(same(&enc(&pts).decode().unwrap(), &pts));
        assert!(enc(&[]).decode().unwrap().is_empty());
    }

    #[test]
    fn random_roundtrip() {
        let mut r = Rng(42);
        for _ in 0..300 {
            let n = r.below(200) as usize;
            let mut t = r.next() as i64 >> 20;
            let mut v = 100.0;
            let mut pts = Vec::new();
            for _ in 0..n {
                t += match r.below(4) {
                    0 => 10,
                    1 => r.below(100) as i64,
                    2 => r.below(5000) as i64,
                    _ => r.below(1 << 40) as i64,
                };
                v = match r.below(3) {
                    0 => v,
                    1 => v + (r.below(100) as f64) / 10.0,
                    _ => f64::from_bits(r.next()),
                };
                pts.push((t, v));
            }
            assert!(same(&enc(&pts).decode().unwrap(), &pts));
        }
    }

    #[test]
    fn truncated_block_is_rejected() {
        let pts: Vec<(i64, f64)> =
            (0..50).map(|i| (i * 7, i as f64 * 0.3)).collect();
        let mut b = enc(&pts);
        b.nbits /= 2;
        assert!(b.decode().is_none());
    }
}
