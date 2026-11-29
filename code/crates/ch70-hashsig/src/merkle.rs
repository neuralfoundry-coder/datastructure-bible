//! 머클 트리와 다회 서명 기법(MSS, 상태 있는 해시 서명).
//!
//! 잎 2^h개를 배열 힙 배치로 저장한다. 노드 i의 자식은 2i, 2i+1.
//! 트리 구축 $O(2^h)$ 해시, 인증 경로 추출 $O(h)$,
//! 경로 검증 $O(h)$ 해시.

use crate::{h_tagged, wots, Digest};

/// 두 자식을 합친다. 높이를 태그에 넣어 잎과 내부 노드를 구분한다.
pub fn node_hash(height: u8, l: &Digest, r: &Digest) -> Digest {
    h_tagged(4, &[&[height], l, r])
}

pub fn leaf_hash(x: &Digest) -> Digest {
    h_tagged(5, &[x])
}

/// 완전 이진 머클 트리. `nodes[1]`이 루트.
pub struct MerkleTree {
    pub height: usize,
    nodes: Vec<Digest>,
}

impl MerkleTree {
    /// 잎 개수는 2의 거듭제곱이어야 한다.
    pub fn build(leaves: &[Digest]) -> Self {
        let n = leaves.len();
        assert!(n.is_power_of_two(), "잎 수는 2의 거듭제곱");
        let height = n.trailing_zeros() as usize;
        let mut nodes = vec![[0u8; 32]; 2 * n];
        for (i, x) in leaves.iter().enumerate() {
            nodes[n + i] = leaf_hash(x);
        }
        for i in (1..n).rev() {
            // i의 높이 = h - floor(log2 i)
            let lvl =
                height - (usize::BITS - 1 - i.leading_zeros()) as usize;
            nodes[i] =
                node_hash(lvl as u8, &nodes[2 * i], &nodes[2 * i + 1]);
        }
        MerkleTree { height, nodes }
    }

    pub fn root(&self) -> Digest {
        self.nodes[1]
    }

    /// 잎 `idx`의 인증 경로: 아래에서 위로 형제 노드들.
    pub fn auth_path(&self, idx: usize) -> Vec<Digest> {
        let mut i = (1 << self.height) + idx;
        let mut path = Vec::with_capacity(self.height);
        while i > 1 {
            path.push(self.nodes[i ^ 1]);
            i >>= 1;
        }
        path
    }
}

/// 잎 값과 경로로 루트를 다시 계산한다.
pub fn root_from_path(
    leaf: &Digest,
    idx: usize,
    path: &[Digest],
) -> Digest {
    let mut v = leaf_hash(leaf);
    let mut i = idx;
    for (k, sib) in path.iter().enumerate() {
        let lvl = (k + 1) as u8;
        v = if i & 1 == 0 {
            node_hash(lvl, &v, sib)
        } else {
            node_hash(lvl, sib, &v)
        };
        i >>= 1;
    }
    v
}

/// MSS 서명: 잎 번호, WOTS 서명, 인증 경로.
#[derive(Clone)]
pub struct MssSignature {
    pub index: u32,
    pub wots_sig: Vec<Digest>,
    pub path: Vec<Digest>,
}

/// 상태 있는(stateful) 다회 서명 키. `next`가 상태다.
pub struct MssKey {
    seed: Digest,
    tree: MerkleTree,
    next: u32,
}

#[derive(Debug, PartialEq)]
pub enum MssError {
    Exhausted,
}

impl MssKey {
    /// 키 생성: WOTS 키 2^h개를 만들어 머클 트리로 묶는다.
    pub fn generate(seed: Digest, height: usize) -> (Self, Digest) {
        let leaves: Vec<Digest> = (0..1u32 << height)
            .map(|i| wots::keygen(&seed, i).1.compress())
            .collect();
        let tree = MerkleTree::build(&leaves);
        let root = tree.root();
        (
            MssKey {
                seed,
                tree,
                next: 0,
            },
            root,
        )
    }

    pub fn remaining(&self) -> u32 {
        (1u32 << self.tree.height) - self.next
    }

    /// 상태를 먼저 전진시킨 뒤 서명한다. 실제 시스템에서는
    /// 새 상태를 디스크에 확정(fsync)한 다음에 서명을 내보낸다.
    pub fn sign(&mut self, msg: &[u8]) -> Result<MssSignature, MssError> {
        if self.remaining() == 0 {
            return Err(MssError::Exhausted);
        }
        let index = self.next;
        self.next += 1;
        let (sk, _) = wots::keygen(&self.seed, index);
        Ok(MssSignature {
            index,
            wots_sig: wots::sign(&sk, msg),
            path: self.tree.auth_path(index as usize),
        })
    }
}

/// 공개키는 루트 32바이트뿐이다.
pub fn mss_verify(root: &Digest, msg: &[u8], s: &MssSignature) -> bool {
    let Some(pk) = wots::pk_from_sig(msg, &s.wots_sig) else {
        return false;
    };
    if (s.index as usize) >> s.path.len() != 0 {
        return false;
    }
    root_from_path(&pk.compress(), s.index as usize, &s.path) == *root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sha256::sha256;

    /// 나이브 구현: 재귀로 루트를 계산한다.
    fn naive_root(leaves: &[Digest], lvl: u8) -> Digest {
        if leaves.len() == 1 {
            return leaf_hash(&leaves[0]);
        }
        let m = leaves.len() / 2;
        node_hash(
            lvl,
            &naive_root(&leaves[..m], lvl - 1),
            &naive_root(&leaves[m..], lvl - 1),
        )
    }

    #[test]
    fn tree_matches_naive_and_paths_verify() {
        let mut x: u64 = 12345;
        for h in 0..7usize {
            let leaves: Vec<Digest> = (0..1 << h)
                .map(|_| {
                    x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                    sha256(&x.to_le_bytes())
                })
                .collect();
            let t = MerkleTree::build(&leaves);
            assert_eq!(t.root(), naive_root(&leaves, h as u8));
            for (i, l) in leaves.iter().enumerate() {
                let p = t.auth_path(i);
                assert_eq!(p.len(), h);
                assert_eq!(root_from_path(l, i, &p), t.root());
                if h > 0 {
                    let wrong = (i + 1) % leaves.len();
                    assert_ne!(root_from_path(l, wrong, &p), t.root());
                }
            }
        }
    }

    #[test]
    fn mss_signs_until_exhausted() {
        let (mut key, root) = MssKey::generate([3; 32], 3);
        let mut sigs = Vec::new();
        for k in 0..8u8 {
            let m = [k; 4];
            let s = key.sign(&m).unwrap();
            assert!(mss_verify(&root, &m, &s));
            sigs.push((m, s));
        }
        assert_eq!(key.sign(b"x").err(), Some(MssError::Exhausted));
        // 서명을 다른 메시지·다른 잎 번호로 옮겨 붙이면 실패한다.
        let (m0, s0) = &sigs[0];
        assert!(!mss_verify(&root, &sigs[1].0, s0));
        let mut moved = s0.clone();
        moved.index = 1;
        assert!(!mss_verify(&root, m0, &moved));
        moved.index = 1 << 3;
        assert!(!mss_verify(&root, m0, &moved));
    }
}
