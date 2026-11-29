//! 비트 단위 쓰기·읽기. 최상위 비트부터 채운다.

#[derive(Debug, Clone, Default)]
pub struct BitWriter {
    buf: Vec<u8>,
    nbits: usize,
}

impl BitWriter {
    /// `v`의 하위 `n`비트(n ≤ 64)를 최상위 쪽부터 쓴다.
    pub fn write(&mut self, v: u64, n: u32) {
        for i in (0..n).rev() {
            let bit = (v >> i) & 1;
            if self.nbits % 8 == 0 {
                self.buf.push(0);
            }
            if bit == 1 {
                let last = self.buf.len() - 1;
                self.buf[last] |= 0x80 >> (self.nbits % 8);
            }
            self.nbits += 1;
        }
    }

    pub fn bit_len(&self) -> usize {
        self.nbits
    }

    pub fn into_bytes(self) -> (Vec<u8>, usize) {
        (self.buf, self.nbits)
    }
}

#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    buf: &'a [u8],
    pos: usize,
    end: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(buf: &'a [u8], nbits: usize) -> Self {
        BitReader {
            buf,
            pos: 0,
            end: nbits.min(buf.len() * 8),
        }
    }

    /// `n`비트를 읽는다. 남은 비트가 모자라면 `None`.
    pub fn read(&mut self, n: u32) -> Option<u64> {
        if self.pos + n as usize > self.end {
            return None;
        }
        let mut v = 0u64;
        for _ in 0..n {
            let b = (self.buf[self.pos / 8] >> (7 - self.pos % 8)) & 1;
            v = (v << 1) | b as u64;
            self.pos += 1;
        }
        Some(v)
    }

    pub fn remaining(&self) -> usize {
        self.end - self.pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut w = BitWriter::default();
        w.write(0b101, 3);
        w.write(u64::MAX, 64);
        w.write(0, 1);
        let (b, n) = w.into_bytes();
        assert_eq!(n, 68);
        let mut r = BitReader::new(&b, n);
        assert_eq!(r.read(3), Some(0b101));
        assert_eq!(r.read(64), Some(u64::MAX));
        assert_eq!(r.read(1), Some(0));
        assert_eq!(r.read(1), None);
    }
}
