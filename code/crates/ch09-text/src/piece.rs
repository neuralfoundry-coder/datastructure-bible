//! 피스 테이블(piece table): 원본은 그대로 두고, 추가분은 덧붙이기
//! 전용 버퍼에 쌓으며, 문서는 "조각" 목록으로 나타낸다.
use crate::TextBuffer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Src {
    Orig,
    Add,
}

#[derive(Clone, Copy, Debug)]
struct Piece {
    src: Src,
    start: usize,
    len: usize,
}

/// 조각 목록을 `Vec`으로 둔 단순 피스 테이블. 조각 수 p에 대해
/// 편집 O(p). 실전(VS Code)은 조각을 균형 트리에 둔다.
pub struct PieceTable {
    orig: String,
    add: String,
    pieces: Vec<Piece>,
    len: usize,
}

impl PieceTable {
    /// 원본 문서로 시작한다. 원본은 복사 후 다시 건드리지 않는다.
    pub fn new(orig: &str) -> Self {
        let pieces = if orig.is_empty() {
            vec![]
        } else {
            vec![Piece {
                src: Src::Orig,
                start: 0,
                len: orig.len(),
            }]
        };
        PieceTable {
            orig: orig.to_string(),
            add: String::new(),
            pieces,
            len: orig.len(),
        }
    }

    /// 조각 수(디버깅·분석용).
    pub fn piece_count(&self) -> usize {
        self.pieces.len()
    }

    fn bytes(&self, p: &Piece) -> &str {
        let s = match p.src {
            Src::Orig => &self.orig,
            Src::Add => &self.add,
        };
        &s[p.start..p.start + p.len]
    }

    /// 논리 위치 `at`에서 조각을 둘로 자르고, 경계의 조각 인덱스를
    /// 돌려준다. O(p).
    fn split_at(&mut self, at: usize) -> usize {
        let mut off = 0;
        for i in 0..self.pieces.len() {
            let p = self.pieces[i];
            if at == off {
                return i;
            }
            if at < off + p.len {
                let k = at - off;
                let left = Piece { len: k, ..p };
                let right = Piece {
                    start: p.start + k,
                    len: p.len - k,
                    ..p
                };
                self.pieces[i] = left;
                self.pieces.insert(i + 1, right);
                return i + 1;
            }
            off += p.len;
        }
        self.pieces.len()
    }
}

impl TextBuffer for PieceTable {
    fn insert(&mut self, at: usize, s: &str) {
        if s.is_empty() {
            return;
        }
        let start = self.add.len();
        self.add.push_str(s);
        let i = self.split_at(at);
        // 바로 앞 조각이 add 버퍼의 끝과 이어지면 늘리기만 한다
        // (연속 타이핑이 조각을 폭증시키지 않게).
        if i > 0 {
            let prev = &mut self.pieces[i - 1];
            if prev.src == Src::Add && prev.start + prev.len == start {
                prev.len += s.len();
                self.len += s.len();
                return;
            }
        }
        let np = Piece {
            src: Src::Add,
            start,
            len: s.len(),
        };
        self.pieces.insert(i, np);
        self.len += s.len();
    }

    fn delete(&mut self, from: usize, to: usize) {
        if from >= to {
            return;
        }
        let a = self.split_at(from);
        let b = self.split_at(to);
        self.pieces.drain(a..b);
        self.len -= to - from;
    }

    fn text(&self) -> String {
        let mut s = String::with_capacity(self.len);
        for p in &self.pieces {
            s.push_str(self.bytes(p));
        }
        s
    }

    fn len(&self) -> usize {
        self.len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_and_coalesce() {
        let mut t = PieceTable::new("ab");
        t.insert(1, "X");
        t.insert(2, "Y");
        t.insert(3, "Z");
        assert_eq!(t.text(), "aXYZb");
        assert_eq!(t.piece_count(), 3);
        t.delete(0, 2);
        assert_eq!(t.text(), "YZb");
    }

    #[test]
    fn fuzz() {
        crate::fuzz_against_string(PieceTable::new(""), 2);
        let mut t = PieceTable::new("원본 문서");
        t.delete(3, t.len());
        t.delete(0, 3);
        crate::fuzz_against_string(t, 3);
    }
}
