//! 9장 문자열 표현: UTF-8/UTF-16 부호화, 갭 버퍼, 피스 테이블, 로프.
pub mod gap;
pub mod piece;
pub mod rope;
pub mod utf8;

/// 편집기 버퍼가 공통으로 제공하는 연산. 위치는 바이트 단위이며
/// 문자 경계여야 한다.
pub trait TextBuffer {
    /// `at` 위치에 `s`를 끼워 넣는다.
    fn insert(&mut self, at: usize, s: &str);
    /// `[from, to)` 구간을 지운다.
    fn delete(&mut self, from: usize, to: usize);
    /// 전체 내용을 새 `String`으로 만든다. O(n).
    fn text(&self) -> String;
    /// 바이트 길이.
    fn len(&self) -> usize;
    /// 비었는가.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
pub(crate) struct Rng(u64);

#[cfg(test)]
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// 테스트 공용: `TextBuffer` 구현을 `String`과 무작위 편집으로 비교.
#[cfg(test)]
pub(crate) fn fuzz_against_string<B: TextBuffer>(mut b: B, seed: u64) {
    let mut rng = Rng::new(seed);
    let mut s = String::new();
    let words = ["가", "a", "한글", "xyz", "é", "😀", "\n", "데이터"];
    for _ in 0..3_000 {
        // 문자 경계 목록에서 위치를 고른다.
        let bounds: Vec<usize> = s
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(s.len()))
            .collect();
        let pick =
            |r: &mut Rng| bounds[r.below(bounds.len() as u64) as usize];
        if rng.below(3) > 0 || s.is_empty() {
            let at = pick(&mut rng);
            let w = words[rng.below(words.len() as u64) as usize];
            b.insert(at, w);
            s.insert_str(at, w);
        } else {
            let (x, y) = (pick(&mut rng), pick(&mut rng));
            let (f, t) = (x.min(y), x.max(y));
            b.delete(f, t);
            s.replace_range(f..t, "");
        }
        assert_eq!(b.len(), s.len());
    }
    assert_eq!(b.text(), s);
}
