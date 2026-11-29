//! RFC 6962 방식 머클 트리.
//! 잎 = H(0x00 || 데이터), 내부 = H(0x01 || 왼쪽 || 오른쪽).
//! n개를 나눌 때 왼쪽은 n보다 작은 가장 큰 2의 거듭제곱 k개.
use crate::sha256::sha256_parts;
use crate::Hash;

/// 잎 해시.
pub fn leaf_hash(data: &[u8]) -> Hash {
    sha256_parts(&[&[0x00], data])
}

/// 내부 노드 해시.
pub fn node_hash(l: &Hash, r: &Hash) -> Hash {
    sha256_parts(&[&[0x01], l, r])
}

/// n보다 작은 가장 큰 2의 거듭제곱(n ≥ 2).
fn split(n: usize) -> usize {
    debug_assert!(n >= 2);
    1 << (usize::BITS - 1 - (n - 1).leading_zeros())
}

/// 잎 해시 구간의 루트를 재귀로 계산한다. O(n).
fn subtree(leaves: &[Hash]) -> Hash {
    match leaves.len() {
        0 => sha256_parts(&[]),
        1 => leaves[0],
        n => {
            let k = split(n);
            node_hash(&subtree(&leaves[..k]), &subtree(&leaves[k..]))
        }
    }
}

/// 덧붙이기 전용 머클 로그.
#[derive(Clone, Debug, Default)]
pub struct MerkleLog {
    leaves: Vec<Hash>,
}

impl MerkleLog {
    /// 빈 로그.
    pub fn new() -> Self {
        Self::default()
    }
    /// 기록을 덧붙이고 번호를 돌려준다. O(기록 길이).
    pub fn append(&mut self, data: &[u8]) -> usize {
        self.leaves.push(leaf_hash(data));
        self.leaves.len() - 1
    }
    /// 잎 수.
    pub fn len(&self) -> usize {
        self.leaves.len()
    }
    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.leaves.is_empty()
    }
    /// 앞쪽 `size`개로 만든 트리의 루트. O(size).
    pub fn root_at(&self, size: usize) -> Hash {
        subtree(&self.leaves[..size])
    }
    /// 현재 루트.
    pub fn root(&self) -> Hash {
        self.root_at(self.len())
    }
    /// `size`개 트리에서 잎 `m`의 포함 증명(잎→루트 순).
    /// 길이 ⌈log₂ size⌉ 이하.
    pub fn inclusion_proof(&self, m: usize, size: usize) -> Vec<Hash> {
        assert!(m < size && size <= self.len());
        let mut out = Vec::new();
        path(m, &self.leaves[..size], &mut out);
        out
    }
}

fn path(m: usize, d: &[Hash], out: &mut Vec<Hash>) {
    let n = d.len();
    if n <= 1 {
        return;
    }
    let k = split(n);
    if m < k {
        path(m, &d[..k], out);
        out.push(subtree(&d[k..]));
    } else {
        path(m - k, &d[k..], out);
        out.push(subtree(&d[..k]));
    }
}

/// 포함 증명 검증(RFC 9162 2.1.3.2절의 절차). O(log n).
pub fn verify_inclusion(
    leaf: &Hash,
    index: usize,
    size: usize,
    proof: &[Hash],
    root: &Hash,
) -> bool {
    if index >= size {
        return false;
    }
    let (mut f, mut s) = (index, size - 1);
    let mut r = *leaf;
    for p in proof {
        if s == 0 {
            return false; // 증명이 너무 길다
        }
        if f & 1 == 1 || f == s {
            r = node_hash(p, &r);
            if f & 1 == 0 {
                while f & 1 == 0 && f != 0 {
                    f >>= 1;
                    s >>= 1;
                }
            }
        } else {
            r = node_hash(&r, p);
        }
        f >>= 1;
        s >>= 1;
    }
    s == 0 && r == *root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::XorShiftLite;

    /// 정의를 그대로 옮긴 나이브 루트(데이터에서 바로).
    fn naive_root(d: &[Vec<u8>]) -> Hash {
        match d.len() {
            0 => sha256_parts(&[]),
            1 => leaf_hash(&d[0]),
            n => {
                let mut k = 1;
                while k * 2 < n {
                    k *= 2;
                }
                node_hash(&naive_root(&d[..k]), &naive_root(&d[k..]))
            }
        }
    }

    #[test]
    fn roots_match_naive_for_all_sizes() {
        let mut log = MerkleLog::new();
        let mut data = Vec::new();
        assert_eq!(log.root(), naive_root(&data));
        for i in 0..70u32 {
            let rec = i.to_be_bytes().to_vec();
            log.append(&rec);
            data.push(rec);
            assert_eq!(log.root(), naive_root(&data));
        }
    }

    #[test]
    fn every_proof_verifies_and_tamper_fails() {
        let mut log = MerkleLog::new();
        for i in 0..40u32 {
            log.append(format!("기록{i}").as_bytes());
        }
        for size in 1..=40 {
            let root = log.root_at(size);
            for m in 0..size {
                let leaf = leaf_hash(format!("기록{m}").as_bytes());
                let pf = log.inclusion_proof(m, size);
                assert!(pf.len() <= 6);
                assert!(verify_inclusion(&leaf, m, size, &pf, &root));
                // 다른 번호로 우기면 실패해야 한다.
                if size > 1 {
                    let w = (m + 1) % size;
                    assert!(!verify_inclusion(&leaf, w, size, &pf, &root));
                }
                // 증명 한 칸을 바꾸면 실패해야 한다.
                if let Some(first) = pf.first() {
                    let mut bad = pf.clone();
                    bad[0] = node_hash(first, first);
                    assert!(!verify_inclusion(&leaf, m, size, &bad, &root));
                }
            }
        }
    }

    #[test]
    fn leaf_and_node_domains_differ() {
        // 두 잎 해시를 이어 붙인 64바이트를 "잎"으로 내밀어도
        // 0x00/0x01 접두 덕분에 내부 노드와 충돌하지 않는다.
        let a = leaf_hash(b"a");
        let b = leaf_hash(b"b");
        let fake = [a, b].concat();
        assert_ne!(leaf_hash(&fake), node_hash(&a, &b));
        let mut rng = XorShiftLite(1);
        let x = rng.next().to_be_bytes();
        assert_ne!(leaf_hash(&x), sha256_parts(&[&x]));
    }
}
