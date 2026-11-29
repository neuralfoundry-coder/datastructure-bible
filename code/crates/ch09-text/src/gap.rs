//! 갭 버퍼(gap buffer): 커서 자리에 빈칸을 모아 둔 배열.
use crate::TextBuffer;

/// `buf[..gs]`가 앞부분, `buf[ge..]`가 뒷부분, 그 사이가 갭.
pub struct GapBuffer {
    buf: Vec<u8>,
    gs: usize,
    ge: usize,
}

impl GapBuffer {
    /// 빈 버퍼.
    pub fn new() -> Self {
        GapBuffer {
            buf: vec![0; 16],
            gs: 0,
            ge: 16,
        }
    }

    fn gap(&self) -> usize {
        self.ge - self.gs
    }

    /// 갭을 `at`(논리 위치)으로 옮긴다. 이동 거리 d에 대해 O(d).
    fn move_gap(&mut self, at: usize) {
        if at < self.gs {
            let d = self.gs - at;
            self.buf.copy_within(at..self.gs, self.ge - d);
            self.gs = at;
            self.ge -= d;
        } else if at > self.gs {
            let d = at - self.gs;
            self.buf.copy_within(self.ge..self.ge + d, self.gs);
            self.gs += d;
            self.ge += d;
        }
    }

    /// 갭이 `need` 이상이 되도록 배열을 두 배씩 키운다.
    fn reserve(&mut self, need: usize) {
        if self.gap() >= need {
            return;
        }
        let old = self.buf.len();
        let mut cap = old.max(16);
        while cap - (old - self.gap()) < need {
            cap *= 2;
        }
        let tail = old - self.ge;
        self.buf.resize(cap, 0);
        self.buf.copy_within(self.ge..old, cap - tail);
        self.ge = cap - tail;
    }
}

impl Default for GapBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextBuffer for GapBuffer {
    /// 커서 근처 삽입은 O(|s|), 먼 곳은 O(이동 거리 + |s|).
    fn insert(&mut self, at: usize, s: &str) {
        self.move_gap(at);
        self.reserve(s.len());
        self.buf[self.gs..self.gs + s.len()].copy_from_slice(s.as_bytes());
        self.gs += s.len();
    }

    /// 갭을 `from`으로 옮긴 뒤 갭 끝을 늘리기만 한다.
    fn delete(&mut self, from: usize, to: usize) {
        self.move_gap(from);
        self.ge += to - from;
    }

    fn text(&self) -> String {
        let mut v = self.buf[..self.gs].to_vec();
        v.extend_from_slice(&self.buf[self.ge..]);
        String::from_utf8(v).expect("문자 경계에서만 편집한다")
    }

    fn len(&self) -> usize {
        self.buf.len() - self.gap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let mut g = GapBuffer::new();
        g.insert(0, "hello world");
        g.insert(5, ",");
        g.delete(0, 1);
        g.insert(0, "H");
        assert_eq!(g.text(), "Hello, world");
    }

    #[test]
    fn fuzz() {
        crate::fuzz_against_string(GapBuffer::new(), 1);
    }
}
