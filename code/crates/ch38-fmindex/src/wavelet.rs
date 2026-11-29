//! 웨이블릿 트리(Grossi, Gupta, Vitter 2003).
//!
//! 알파벳 구간 [lo, hi)를 반으로 나누며, 각 노드는 "이 글자가 오른쪽
//! 절반에 속하는가"를 비트 벡터로 저장한다. 높이 ⌈log σ⌉, 공간은
//! 대략 n⌈log σ⌉ 비트 + 보조 구조.

use crate::bitvec::BitVec;

struct Node {
    lo: u16,
    hi: u16,
    bits: BitVec,
    left: Option<usize>,
    right: Option<usize>,
}

/// 바이트 시퀀스 위의 웨이블릿 트리.
pub struct WaveletTree {
    nodes: Vec<Node>,
    root: Option<usize>,
    len: usize,
}

impl WaveletTree {
    /// O(n log σ)에 만든다.
    pub fn new(seq: &[u8]) -> Self {
        let mut wt = WaveletTree {
            nodes: Vec::new(),
            root: None,
            len: seq.len(),
        };
        wt.root = wt.build(seq.to_vec(), 0, 256);
        wt
    }

    fn build(&mut self, seq: Vec<u8>, lo: u16, hi: u16) -> Option<usize> {
        if seq.is_empty() || hi - lo <= 1 {
            return None; // 잎: 글자 하나뿐이라 저장할 비트가 없다
        }
        let mid = (lo + hi) / 2;
        let bits: Vec<bool> =
            seq.iter().map(|&c| c as u16 >= mid).collect();
        let (l, r): (Vec<u8>, Vec<u8>) =
            seq.iter().partition(|&&c| (c as u16) < mid);
        let id = self.nodes.len();
        self.nodes.push(Node {
            lo,
            hi,
            bits: BitVec::new(&bits),
            left: None,
            right: None,
        });
        let left = self.build(l, lo, mid);
        let right = self.build(r, mid, hi);
        self.nodes[id].left = left;
        self.nodes[id].right = right;
        Some(id)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// i번째 글자. O(log σ).
    pub fn access(&self, mut i: usize) -> u8 {
        assert!(i < self.len);
        let (mut cur, mut lo, mut hi) = (self.root, 0u16, 256u16);
        while let Some(v) = cur {
            let nd = &self.nodes[v];
            let mid = (nd.lo + nd.hi) / 2;
            if nd.bits.get(i) {
                i = nd.bits.rank1(i);
                cur = nd.right;
                lo = mid;
            } else {
                i = nd.bits.rank0(i);
                cur = nd.left;
                hi = mid;
            }
        }
        // 실제 원소가 있는 쪽으로만 내려왔으므로, 노드가 끊긴 곳은
        // 글자 하나짜리 구간(잎)이다.
        debug_assert_eq!(hi - lo, 1);
        lo as u8
    }

    /// [0, i) 안에서 글자 c의 개수. O(log σ).
    pub fn rank(&self, c: u8, mut i: usize) -> usize {
        assert!(i <= self.len);
        let c = c as u16;
        let mut cur = self.root;
        let (mut lo, mut hi) = (0u16, 256u16);
        while hi - lo > 1 {
            let Some(v) = cur else { return 0 };
            let nd = &self.nodes[v];
            let mid = (lo + hi) / 2;
            if c >= mid {
                i = nd.bits.rank1(i);
                cur = nd.right;
                lo = mid;
            } else {
                i = nd.bits.rank0(i);
                cur = nd.left;
                hi = mid;
            }
            if i == 0 {
                return 0;
            }
        }
        i
    }

    /// k번째(0부터) 글자 c의 위치. O(log σ · log n).
    pub fn select(&self, c: u8, k: usize) -> Option<usize> {
        let c = c as u16;
        // 내려가며 경로를 기록한다.
        let mut path = Vec::new();
        let mut cur = self.root;
        let (mut lo, mut hi) = (0u16, 256u16);
        while hi - lo > 1 {
            let v = cur?;
            let mid = (lo + hi) / 2;
            let go_right = c >= mid;
            path.push((v, go_right));
            if go_right {
                cur = self.nodes[v].right;
                lo = mid;
            } else {
                cur = self.nodes[v].left;
                hi = mid;
            }
        }
        // 잎에서 k번째 → 올라가며 select로 위치를 되돌린다.
        let mut pos = k;
        for &(v, right) in path.iter().rev() {
            pos = self.nodes[v].bits.select(right, pos)?;
        }
        Some(pos)
    }

    /// [l, r) 구간에서 k번째(0부터) 작은 값. O(log σ).
    pub fn quantile(&self, mut l: usize, mut r: usize, mut k: usize) -> u8 {
        assert!(l < r && r <= self.len && k < r - l);
        let mut cur = self.root;
        let (mut lo, mut hi) = (0u16, 256u16);
        while hi - lo > 1 {
            let nd = &self.nodes[cur.expect("비지 않은 구간")];
            let mid = (lo + hi) / 2;
            let (l0, r0) = (nd.bits.rank0(l), nd.bits.rank0(r));
            let zeros = r0 - l0;
            if k < zeros {
                l = l0;
                r = r0;
                cur = nd.left;
                hi = mid;
            } else {
                k -= zeros;
                l -= l0;
                r -= r0;
                cur = nd.right;
                lo = mid;
            }
        }
        lo as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::Rng;

    #[test]
    fn small() {
        let s = b"abracadabra";
        let wt = WaveletTree::new(s);
        for (i, &c) in s.iter().enumerate() {
            assert_eq!(wt.access(i), c);
        }
        assert_eq!(wt.rank(b'a', 11), 5);
        assert_eq!(wt.rank(b'z', 11), 0);
        assert_eq!(wt.select(b'r', 1), Some(9));
        assert_eq!(wt.select(b'r', 2), None);
        assert_eq!(wt.quantile(0, 11, 0), b'a');
        assert_eq!(wt.quantile(0, 11, 10), b'r');
    }

    #[test]
    fn random_vs_naive() {
        let rng = Rng::new(5150);
        for _ in 0..100 {
            let n = 1 + rng.below(150) as usize;
            let s: Vec<u8> = (0..n).map(|_| rng.below(256) as u8).collect();
            let wt = WaveletTree::new(&s);
            for _ in 0..50 {
                let i = rng.below(n as u64 + 1) as usize;
                let c = s[rng.below(n as u64) as usize];
                let want = s[..i].iter().filter(|&&x| x == c).count();
                assert_eq!(wt.rank(c, i), want);
                let k = rng.below(4) as usize;
                let want_sel = (0..n).filter(|&j| s[j] == c).nth(k);
                assert_eq!(wt.select(c, k), want_sel);
                let l = rng.below(n as u64) as usize;
                let r = l + 1 + rng.below((n - l) as u64) as usize;
                let mut v = s[l..r].to_vec();
                v.sort_unstable();
                let k = rng.below((r - l) as u64) as usize;
                assert_eq!(wt.quantile(l, r, k), v[k]);
            }
            for i in 0..n {
                assert_eq!(wt.access(i), s[i]);
            }
        }
    }
}
