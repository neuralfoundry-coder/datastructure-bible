//! 이중 배열 트라이(double-array trie, Aoe 1989). 두 배열
//! `base`, `check`만으로 트라이를 표현한다. 상태 s에서 글자 c로 가는
//! 전이는 t = base[s] + c 이고, check[t] == s 일 때만 유효하다.
//! 탐색은 글자당 배열 접근 두 번, O(L)이다. 정렬된 키로 한 번에
//! 만드는 정적 판이다(형태소 분석 사전처럼 읽기 위주인 곳에 맞다).

const EMPTY: u32 = u32::MAX;
const ROOT: usize = 0;

pub struct DoubleArray {
    /// 내부 노드: 자식 배치의 기준 위치. 종단 노드: -(키 번호 + 1).
    base: Vec<i32>,
    check: Vec<u32>,
    n: usize,
}

/// 바이트 b를 전이 코드 b + 1로, 키 끝(종단)을 코드 0으로 쓴다.
fn code(key: &[u8], depth: usize) -> usize {
    key.get(depth).map_or(0, |&b| b as usize + 1)
}

impl DoubleArray {
    /// 정렬·중복 제거된 키 목록으로 만든다. 키 번호는 목록 순서.
    /// 빈 자리 찾기를 앞에서부터 하므로 최악 O(n · L · 배열 크기).
    pub fn build(keys: &[&[u8]]) -> Self {
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "정렬·중복 없음");
        let mut d = DoubleArray {
            base: vec![0; 1],
            check: vec![ROOT as u32; 1],
            n: keys.len(),
        };
        if !keys.is_empty() {
            let mut first_free = 1;
            d.place(ROOT, keys, 0, 0, &mut first_free);
        }
        d
    }

    fn ensure(&mut self, len: usize) {
        if self.base.len() < len {
            self.base.resize(len, 0);
            self.check.resize(len, EMPTY);
        }
    }

    fn place(
        &mut self,
        s: usize,
        keys: &[&[u8]],
        id0: usize,
        depth: usize,
        first_free: &mut usize,
    ) {
        // 이 노드의 자식 코드와 각 코드가 맡는 키 구간.
        let mut groups: Vec<(usize, usize, usize)> = Vec::new();
        let mut i = 0;
        while i < keys.len() {
            let c = code(keys[i], depth);
            let mut j = i + 1;
            while j < keys.len() && code(keys[j], depth) == c {
                j += 1;
            }
            groups.push((c, i, j));
            i = j;
        }
        // 모든 자식 칸이 비어 있는 가장 작은 base를 찾는다.
        let c0 = groups[0].0;
        let mut b = first_free.saturating_sub(c0).max(1);
        loop {
            let ok = groups.iter().all(|&(c, ..)| {
                self.check.get(b + c).map_or(true, |&x| x == EMPTY)
            });
            if ok {
                break;
            }
            b += 1;
        }
        let maxc = groups.last().unwrap().0;
        self.ensure(b + maxc + 1);
        self.base[s] = b as i32;
        for &(c, ..) in &groups {
            self.check[b + c] = s as u32;
        }
        while *first_free < self.check.len()
            && self.check[*first_free] != EMPTY
        {
            *first_free += 1;
        }
        for &(c, lo, hi) in &groups {
            let t = b + c;
            if c == 0 {
                // 종단 노드: 정렬돼 있으므로 이 구간의 키는 하나다.
                self.base[t] = -((id0 + lo) as i32 + 1);
            } else {
                self.place(
                    t,
                    &keys[lo..hi],
                    id0 + lo,
                    depth + 1,
                    first_free,
                );
            }
        }
    }

    fn step(&self, s: usize, c: usize) -> Option<usize> {
        let b = self.base[s];
        if b <= 0 {
            return None;
        }
        let t = b as usize + c;
        (t < self.check.len() && self.check[t] == s as u32).then_some(t)
    }

    fn terminal(&self, s: usize) -> Option<usize> {
        self.step(s, 0).map(|t| (-self.base[t] - 1) as usize)
    }

    /// 정확히 일치하는 키의 번호. O(L).
    pub fn get(&self, key: &[u8]) -> Option<usize> {
        let mut s = ROOT;
        for &b in key {
            s = self.step(s, b as usize + 1)?;
        }
        self.terminal(s)
    }

    /// `text`의 접두사이면서 사전에 있는 모든 키: (길이, 번호).
    /// 형태소 분석기가 문장 위치마다 부르는 연산이다. O(L).
    pub fn common_prefix_search(&self, text: &[u8]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut s = ROOT;
        if self.n == 0 {
            return out;
        }
        for (d, &b) in text.iter().enumerate() {
            if let Some(id) = self.terminal(s) {
                out.push((d, id));
            }
            match self.step(s, b as usize + 1) {
                Some(t) => s = t,
                None => return out,
            }
        }
        if let Some(id) = self.terminal(s) {
            out.push((text.len(), id));
        }
        out
    }

    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// 배열 칸 수와 그중 사용 중인 칸의 비율(채움률).
    pub fn fill(&self) -> (usize, f64) {
        let used = self.check.iter().filter(|&&x| x != EMPTY).count();
        (self.check.len(), used as f64 / self.check.len() as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;
    use std::collections::BTreeSet;

    #[test]
    fn dictionary() {
        let words: Vec<&[u8]> =
            vec![b"a", b"ab", b"abc", b"b", b"bcd", b"ca"];
        let d = DoubleArray::build(&words);
        assert_eq!(d.get(b"abc"), Some(2));
        assert_eq!(d.get(b"bc"), None);
        assert_eq!(d.get(b""), None);
        let r = d.common_prefix_search(b"abcd");
        assert_eq!(r, [(1, 0), (2, 1), (3, 2)]);
        let k = "한국어".as_bytes();
        let d2 = DoubleArray::build(&[b"" as &[u8], k]);
        assert_eq!(d2.get(b""), Some(0));
        assert_eq!(d2.get(k), Some(1));
        assert!(DoubleArray::build(&[]).get(b"x").is_none());
    }

    #[test]
    fn random_against_btreeset() {
        let mut r = Rng(23);
        for _ in 0..40 {
            let set: BTreeSet<Vec<u8>> = (0..r.below(300))
                .map(|_| r.word(5, 6).into_bytes())
                .collect();
            let keys: Vec<&[u8]> = set.iter().map(|k| &k[..]).collect();
            let d = DoubleArray::build(&keys);
            for (i, k) in keys.iter().enumerate() {
                assert_eq!(d.get(k), Some(i));
            }
            for _ in 0..300 {
                let q = r.word(6, 8).into_bytes();
                let want = keys.binary_search(&&q[..]).ok();
                assert_eq!(d.get(&q), want);
                let cps: Vec<(usize, usize)> = (0..=q.len())
                    .filter_map(|l| {
                        keys.binary_search(&&q[..l]).ok().map(|i| (l, i))
                    })
                    .collect();
                assert_eq!(d.common_prefix_search(&q), cps);
            }
        }
    }
}
