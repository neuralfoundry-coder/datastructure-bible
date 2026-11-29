//! RFC 6962/9162 방식 머클 트리와 포함 증명.
//! 잎 해시 = H(0x00 || d), 내부 노드 = H(0x01 || 왼쪽 || 오른쪽).
//! 0x00/0x01 접두사(영역 분리)가 잎과 노드의 혼동 공격을 막는다.

use crate::sha256::{ct_eq, sha256_parts, Hash};

pub fn leaf_hash(d: &[u8]) -> Hash {
    sha256_parts(&[&[0u8], d])
}

pub fn node_hash(l: &Hash, r: &Hash) -> Hash {
    sha256_parts(&[&[1u8], l, r])
}

/// n보다 작은 가장 큰 2의 거듭제곱(n >= 2).
fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

/// 추가 전용 로그. 잎 해시만 저장한다.
#[derive(Default)]
pub struct MerkleLog {
    leaves: Vec<Hash>,
}

impl MerkleLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// 항목을 덧붙이고 그 번호를 준다. O(1).
    pub fn append(&mut self, d: &[u8]) -> usize {
        self.leaves.push(leaf_hash(d));
        self.leaves.len() - 1
    }

    pub fn len(&self) -> usize {
        self.leaves.len()
    }

    pub fn is_empty(&self) -> bool {
        self.leaves.is_empty()
    }

    /// 루트 해시 MTH(D[0:n]). 빈 트리는 H(""). O(n).
    pub fn root(&self) -> Hash {
        if self.leaves.is_empty() {
            return sha256_parts(&[]);
        }
        mth(&self.leaves)
    }

    /// m번 잎의 포함 증명(감사 경로). 길이 O(log n), 계산 O(n).
    pub fn prove(&self, m: usize) -> Option<Vec<Hash>> {
        if m >= self.leaves.len() {
            return None;
        }
        let mut out = Vec::new();
        path(m, &self.leaves, &mut out);
        Some(out)
    }
}

fn mth(d: &[Hash]) -> Hash {
    if d.len() == 1 {
        return d[0];
    }
    let k = split(d.len());
    node_hash(&mth(&d[..k]), &mth(&d[k..]))
}

/// PATH(m, D) = PATH(m, 반쪽) 뒤에 반대쪽 반의 MTH를 붙인다.
fn path(m: usize, d: &[Hash], out: &mut Vec<Hash>) {
    if d.len() <= 1 {
        return;
    }
    let k = split(d.len());
    if m < k {
        path(m, &d[..k], out);
        out.push(mth(&d[k..]));
    } else {
        path(m - k, &d[k..], out);
        out.push(mth(&d[..k]));
    }
}

/// 증명에서 루트를 다시 계산한다. 증명 길이가 틀리면 None.
fn root_from(m: usize, n: usize, leaf: Hash, p: &[Hash]) -> Option<Hash> {
    if n == 1 {
        return p.is_empty().then_some(leaf);
    }
    let (last, rest) = p.split_last()?;
    let k = split(n);
    if m < k {
        Some(node_hash(&root_from(m, k, leaf, rest)?, last))
    } else {
        Some(node_hash(last, &root_from(m - k, n - k, leaf, rest)?))
    }
}

/// 크기 n인 트리의 루트 `root`에 데이터 d가 m번째로 있는가.
/// 검증자는 로그 전체 없이 O(log n) 해시만으로 확인한다.
pub fn verify(
    root: &Hash,
    n: usize,
    m: usize,
    d: &[u8],
    proof: &[Hash],
) -> bool {
    if m >= n {
        return false;
    }
    match root_from(m, n, leaf_hash(d), proof) {
        Some(r) => ct_eq(&r, root),
        None => false,
    }
}
