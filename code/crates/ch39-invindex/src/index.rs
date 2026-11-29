//! 메모리 역색인: 토큰화, 포스팅 구축, 불리언 AND, BM25 상위 k.

use crate::{intersect, vbyte};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

/// 소문자화한 영숫자·한글 토큰으로 자른다.
pub fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_lowercase())
        .collect()
}

/// 한 단어의 포스팅: 문서 번호(VByte 압축)와 단어 빈도.
#[derive(Default)]
struct Postings {
    docs: Vec<u8>,
    tfs: Vec<u32>,
    last: Option<u32>,
    df: u32,
}

/// 역색인. 문서는 추가 순서대로 0, 1, 2, ... 번호를 받는다.
#[derive(Default)]
pub struct InvertedIndex {
    terms: HashMap<String, Postings>,
    doc_len: Vec<u32>,
    total_len: u64,
}

/// BM25 매개변수(흔한 기본값).
pub const K1: f64 = 1.2;
pub const B: f64 = 0.75;

impl InvertedIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// 문서를 추가하고 번호를 돌려준다. O(토큰 수).
    pub fn add(&mut self, text: &str) -> u32 {
        let id = self.doc_len.len() as u32;
        let toks = tokenize(text);
        let mut tf: HashMap<&str, u32> = HashMap::new();
        for t in &toks {
            *tf.entry(t.as_str()).or_default() += 1;
        }
        // 단어 순서를 고정해 결과를 결정적으로 만든다.
        let mut tf: Vec<_> = tf.into_iter().collect();
        tf.sort_unstable();
        for (t, f) in tf {
            let p = self.terms.entry(t.to_string()).or_default();
            let gap = id - p.last.map_or(0, |l| l + 1);
            // 첫 값은 id, 이후는 (id - 직전 - 1) 을 저장한다.
            vbyte::encode_one(gap, &mut p.docs);
            p.last = Some(id);
            p.tfs.push(f);
            p.df += 1;
        }
        self.doc_len.push(toks.len() as u32);
        self.total_len += toks.len() as u64;
        id
    }

    pub fn num_docs(&self) -> usize {
        self.doc_len.len()
    }

    /// 단어의 문서 번호 목록(압축 해제). O(df).
    pub fn postings(&self, term: &str) -> Vec<u32> {
        let Some(p) = self.terms.get(term) else {
            return Vec::new();
        };
        let (mut pos, mut v) = (0, Vec::with_capacity(p.df as usize));
        let mut next = 0u32;
        while pos < p.docs.len() {
            let (g, np) = vbyte::decode_one(&p.docs, pos).expect("손상");
            next += g;
            v.push(next);
            next += 1;
            pos = np;
        }
        v
    }

    /// 모든 단어를 포함하는 문서(불리언 AND).
    pub fn and_query(&self, query: &str) -> Vec<u32> {
        let lists: Vec<Vec<u32>> =
            tokenize(query).iter().map(|t| self.postings(t)).collect();
        let refs: Vec<&[u32]> =
            lists.iter().map(|v| v.as_slice()).collect();
        intersect::intersect_all(&refs)
    }

    /// BM25 idf. 음수가 되지 않게 1을 더한 변형.
    fn idf(&self, df: u32) -> f64 {
        let n = self.num_docs() as f64;
        let df = df as f64;
        ((n - df + 0.5) / (df + 0.5) + 1.0).ln()
    }

    /// 질의 단어 중 하나라도 포함한 문서를 BM25로 점수 매겨 상위 k개.
    /// 단어마다 포스팅을 한 번 훑고(DAAT 대신 TAAT 누적), 크기 k
    /// 최소 힙으로 상위를 고른다. O(Σ df + D log k).
    pub fn bm25_top_k(&self, query: &str, k: usize) -> Vec<(u32, f64)> {
        let avg = self.total_len as f64 / self.num_docs().max(1) as f64;
        let mut acc: HashMap<u32, f64> = HashMap::new();
        for t in tokenize(query) {
            let Some(p) = self.terms.get(&t) else {
                continue;
            };
            let idf = self.idf(p.df);
            for (d, &tf) in self.postings(&t).iter().zip(&p.tfs) {
                let len = self.doc_len[*d as usize] as f64;
                let tf = tf as f64;
                let norm = K1 * (1.0 - B + B * len / avg);
                *acc.entry(*d).or_default() +=
                    idf * tf * (K1 + 1.0) / (tf + norm);
            }
        }
        top_k(acc.into_iter(), k)
    }
}

#[derive(PartialEq)]
struct Hit(f64, u32);
impl Eq for Hit {}
impl PartialOrd for Hit {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Hit {
    /// 점수가 높을수록, 같으면 문서 번호가 작을수록 "좋다".
    /// 힙에서는 Reverse 로 감싸 가장 나쁜 것을 꼭대기에 둔다.
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0).then(o.1.cmp(&self.1))
    }
}

/// 크기 k 최소 힙으로 상위 k개를 고른다. O(n log k).
pub fn top_k(
    it: impl Iterator<Item = (u32, f64)>,
    k: usize,
) -> Vec<(u32, f64)> {
    use std::cmp::Reverse;
    if k == 0 {
        return Vec::new();
    }
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for (d, s) in it {
        heap.push(Reverse(Hit(s, d)));
        if heap.len() > k {
            heap.pop();
        }
    }
    let mut v: Vec<Hit> = heap.into_iter().map(|r| r.0).collect();
    v.sort_by(|a, b| b.cmp(a));
    v.into_iter().map(|h| (h.1, h.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;

    fn corpus() -> InvertedIndex {
        let mut ix = InvertedIndex::new();
        ix.add("자료 구조와 알고리즘");
        ix.add("검색 엔진 역색인 구조");
        ix.add("Lucene 검색 엔진, 검색 품질");
        ix.add("알고리즘 문제 풀이");
        ix
    }

    #[test]
    fn boolean_and_rank() {
        let ix = corpus();
        assert_eq!(ix.postings("검색"), vec![1, 2]);
        assert_eq!(ix.and_query("검색 엔진"), vec![1, 2]);
        assert_eq!(ix.and_query("검색 알고리즘"), Vec::<u32>::new());
        assert_eq!(ix.and_query("LUCENE"), vec![2]);
        let top = ix.bm25_top_k("검색", 2);
        // 문서 2는 "검색"이 두 번 나온다.
        assert_eq!(top[0].0, 2);
        assert_eq!(top.len(), 2);
        assert!(ix.bm25_top_k("없는단어", 3).is_empty());
    }

    #[test]
    fn random_vs_scan() {
        let rng = Rng::new(9);
        let words = ["a", "b", "c", "d", "e", "f", "g", "h"];
        let mut ix = InvertedIndex::new();
        let mut docs: Vec<Vec<&str>> = Vec::new();
        for _ in 0..300 {
            let len = rng.below(12) as usize;
            let d: Vec<&str> =
                (0..len).map(|_| words[rng.below(8) as usize]).collect();
            ix.add(&d.join(" "));
            docs.push(d);
        }
        for _ in 0..100 {
            let q: Vec<&str> = (0..1 + rng.below(3))
                .map(|_| words[rng.below(8) as usize])
                .collect();
            let want: Vec<u32> = (0..docs.len() as u32)
                .filter(|&i| q.iter().all(|w| docs[i as usize].contains(w)))
                .collect();
            assert_eq!(ix.and_query(&q.join(" ")), want);
        }
    }

    #[test]
    fn top_k_vs_sort() {
        let rng = Rng::new(17);
        for _ in 0..100 {
            let v: Vec<(u32, f64)> = (0..rng.below(50) as u32)
                .map(|d| (d, rng.below(20) as f64))
                .collect();
            let k = rng.below(10) as usize;
            let mut want = v.clone();
            want.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            want.truncate(k);
            assert_eq!(top_k(v.into_iter(), k), want);
        }
    }
}
