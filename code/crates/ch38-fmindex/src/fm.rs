//! FM-인덱스(Ferragina, Manzini 2000).
//!
//! BWT를 웨이블릿 트리에 담고, C 배열과 표본 접미사 배열을 더한다.
//! - count: 후방 검색, O(m log σ)
//! - locate: 출현 하나당 LF 를 최대 s-1 번, O(s log σ)
//! - extract: 텍스트 조각 복원

use crate::bwt;
use crate::wavelet::WaveletTree;

/// FM-인덱스.
pub struct FmIndex {
    wt: WaveletTree,
    /// c[x] = BWT에서 x보다 작은 글자의 수.
    c: [usize; 257],
    /// 텍스트 위치가 `step`의 배수인 행만 SA 값을 저장한다.
    marked: crate::bitvec::BitVec,
    samples: Vec<usize>,
    step: usize,
    /// 텍스트 위치 → 행 (extract용, 표본만).
    isa_samples: Vec<usize>,
    n: usize,
}

impl FmIndex {
    /// 표본 간격 `step`(≥1)으로 만든다. 공간은 대략
    /// n log σ 비트 + (n/step) 워드.
    pub fn new(text: &[u8], step: usize) -> Result<Self, &'static str> {
        assert!(step >= 1);
        let t = bwt::with_sentinel(text)?;
        let sa = bwt::suffix_array(&t);
        let l = bwt::bwt_from_sa(&t, &sa);
        let n = t.len();
        let mut cnt = [0usize; 256];
        for &x in &l {
            cnt[x as usize] += 1;
        }
        let mut c = [0usize; 257];
        for x in 0..256 {
            c[x + 1] = c[x] + cnt[x];
        }
        let marks: Vec<bool> = sa.iter().map(|&p| p % step == 0).collect();
        let samples =
            sa.iter().copied().filter(|p| p % step == 0).collect();
        let mut isa_samples = vec![0; n.div_ceil(step)];
        for (row, &p) in sa.iter().enumerate() {
            if p % step == 0 {
                isa_samples[p / step] = row;
            }
        }
        Ok(FmIndex {
            wt: WaveletTree::new(&l),
            c,
            marked: crate::bitvec::BitVec::new(&marks),
            samples,
            step,
            isa_samples,
            n,
        })
    }

    /// 원문 길이(감시 문자 제외).
    pub fn text_len(&self) -> usize {
        self.n - 1
    }

    /// LF(i) = C[L[i]] + rank_{L[i]}(L, i).
    fn lf(&self, i: usize) -> usize {
        let x = self.wt.access(i);
        self.c[x as usize] + self.wt.rank(x, i)
    }

    /// 후방 검색: 패턴으로 시작하는 행 구간 [sp, ep).
    /// 패턴을 뒤에서부터 한 글자씩 읽는다. O(m log σ).
    pub fn range(&self, pat: &[u8]) -> (usize, usize) {
        let (mut sp, mut ep) = (0, self.n);
        for &x in pat.iter().rev() {
            if x == 0 {
                return (0, 0);
            }
            let base = self.c[x as usize];
            sp = base + self.wt.rank(x, sp);
            ep = base + self.wt.rank(x, ep);
            if sp >= ep {
                return (0, 0);
            }
        }
        (sp, ep)
    }

    /// 출현 횟수. 텍스트 길이와 무관하게 O(m log σ).
    pub fn count(&self, pat: &[u8]) -> usize {
        let (sp, ep) = self.range(pat);
        ep - sp
    }

    /// 행 i의 SA 값: 표본 행을 만날 때까지 LF로 걸어간다.
    fn sa_at(&self, mut i: usize) -> usize {
        let mut steps = 0;
        while !self.marked.get(i) {
            i = self.lf(i);
            steps += 1;
        }
        (self.samples[self.marked.rank1(i)] + steps) % self.n
    }

    /// 출현 위치(오름차순). O((m + occ·step) log σ).
    pub fn locate(&self, pat: &[u8]) -> Vec<usize> {
        let (sp, ep) = self.range(pat);
        let mut v: Vec<usize> = (sp..ep).map(|i| self.sa_at(i)).collect();
        v.sort_unstable();
        v
    }

    /// 원문 [from, to) 조각을 복원한다. O((to-from+step) log σ).
    pub fn extract(&self, from: usize, to: usize) -> Vec<u8> {
        assert!(from <= to && to <= self.text_len());
        if from == to {
            return Vec::new();
        }
        // to 이상인 가장 가까운 표본 위치에서 출발해 뒤로 걷는다.
        let k = to.div_ceil(self.step);
        let (mut row, mut pos) = if k * self.step >= self.n {
            (0, self.n - 1) // 0행 = 감시 문자 위치
        } else {
            (self.isa_samples[k], k * self.step)
        };
        let mut out = Vec::with_capacity(to - from);
        while pos > from {
            // 행 row 의 BWT 글자는 원문 pos-1 의 글자다.
            let x = self.wt.access(row);
            pos -= 1;
            if pos < to {
                out.push(x);
            }
            row = self.lf(row);
        }
        out.reverse();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;

    fn naive(t: &[u8], p: &[u8]) -> Vec<usize> {
        if p.len() > t.len() {
            return vec![];
        }
        (0..=t.len() - p.len())
            .filter(|&i| &t[i..i + p.len()] == p)
            .collect()
    }

    #[test]
    fn banana() {
        let fm = FmIndex::new(b"banana", 2).unwrap();
        assert_eq!(fm.count(b"ana"), 2);
        assert_eq!(fm.locate(b"ana"), vec![1, 3]);
        assert_eq!(fm.locate(b"a"), vec![1, 3, 5]);
        assert_eq!(fm.count(b"nab"), 0);
        assert_eq!(fm.extract(0, 6), b"banana".to_vec());
        assert_eq!(fm.extract(2, 4), b"na".to_vec());
    }

    #[test]
    fn random_vs_naive() {
        let rng = Rng::new(808);
        for _ in 0..200 {
            let t = rng
                .text(1 + rng.below(120) as usize, 1 + rng.below(4) as u8);
            let step = 1 + rng.below(8) as usize;
            let fm = FmIndex::new(&t, step).unwrap();
            for _ in 0..20 {
                let p = rng.text(1 + rng.below(4) as usize, 4);
                assert_eq!(fm.locate(&p), naive(&t, &p));
                let a = rng.below(t.len() as u64 + 1) as usize;
                let b = a + rng.below((t.len() - a) as u64 + 1) as usize;
                assert_eq!(fm.extract(a, b), t[a..b].to_vec());
            }
        }
    }
}
