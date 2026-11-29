//! 키 범위 머클 트리. 키 해시 공간을 2^depth 개 잎 구간으로 나누고,
//! 잎은 그 구간 (키, 값) 해시들의 XOR, 내부 노드는 자식 해시의
//! 조합이다. 두 복제본이 루트부터 내려가며 다른 잎만 찾는다.

use std::collections::BTreeMap;

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 문자열 해시(FNV-1a + mix).
pub fn h(s: &str) -> u64 {
    let mut x: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        x = (x ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3);
    }
    mix(x)
}

/// 완전 이진 머클 트리(배열 표현, 1번이 루트).
#[derive(Clone, Debug)]
pub struct MerkleRange {
    depth: u32,
    tree: Vec<u64>, // 길이 2^(depth+1)
}

impl MerkleRange {
    /// 잎 번호: 키 해시의 상위 depth 비트.
    pub fn leaf_of(depth: u32, key: &str) -> usize {
        if depth == 0 {
            0
        } else {
            (h(key) >> (64 - depth)) as usize
        }
    }

    /// 키–값 맵으로 트리를 만든다. O(K + 2^depth).
    pub fn build(depth: u32, data: &BTreeMap<String, String>) -> Self {
        let leaves = 1usize << depth;
        let mut tree = vec![0u64; 2 * leaves];
        for (k, v) in data {
            let i = Self::leaf_of(depth, k);
            // XOR 는 순서와 무관하므로 잎을 증분 갱신할 수 있다.
            tree[leaves + i] ^= mix(h(k) ^ h(v).rotate_left(17));
        }
        for i in (1..leaves).rev() {
            tree[i] = mix(tree[2 * i] ^ tree[2 * i + 1].rotate_left(1));
        }
        MerkleRange { depth, tree }
    }

    /// 루트 해시.
    pub fn root(&self) -> u64 {
        self.tree[1]
    }

    /// 두 트리에서 해시가 다른 잎 번호들과, 비교한 노드 수.
    /// 다른 잎이 d 개면 O(d · depth) 노드만 본다.
    pub fn diff(&self, other: &MerkleRange) -> (Vec<usize>, usize) {
        assert_eq!(self.depth, other.depth);
        let leaves = 1usize << self.depth;
        let mut out = Vec::new();
        let mut visited = 0;
        let mut stack = vec![1usize];
        while let Some(i) = stack.pop() {
            visited += 1;
            if self.tree[i] == other.tree[i] {
                continue;
            }
            if i >= leaves {
                out.push(i - leaves);
            } else {
                stack.push(2 * i + 1);
                stack.push(2 * i);
            }
        }
        out.sort_unstable();
        (out, visited)
    }
}

/// 다른 잎 구간의 키만 주고받아 두 맵을 합친다(값은 큰 쪽이
/// 이긴다고 단순화). 옮긴 키 수를 돌려준다.
pub fn repair(
    depth: u32,
    a: &mut BTreeMap<String, String>,
    b: &mut BTreeMap<String, String>,
) -> usize {
    let (ta, tb) = (MerkleRange::build(depth, a), {
        MerkleRange::build(depth, b)
    });
    let (bad, _) = ta.diff(&tb);
    let mut moved = 0;
    let in_bad = |k: &String| {
        bad.binary_search(&MerkleRange::leaf_of(depth, k)).is_ok()
    };
    let keys: Vec<String> = a
        .keys()
        .chain(b.keys())
        .filter(|k| in_bad(k))
        .cloned()
        .collect();
    for k in keys {
        let best = a.get(&k).max(b.get(&k)).cloned().unwrap();
        if a.get(&k) != Some(&best) {
            a.insert(k.clone(), best.clone());
            moved += 1;
        }
        if b.get(&k) != Some(&best) {
            b.insert(k, best);
            moved += 1;
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(n: usize) -> BTreeMap<String, String> {
        (0..n).map(|i| (format!("k{i}"), format!("v{i}"))).collect()
    }

    #[test]
    fn identical_maps_have_same_root() {
        let a = sample(1000);
        let t1 = MerkleRange::build(8, &a);
        let t2 = MerkleRange::build(8, &a.clone());
        assert_eq!(t1.root(), t2.root());
        assert_eq!(t1.diff(&t2), (vec![], 1));
        let e = BTreeMap::new();
        assert_eq!(MerkleRange::build(0, &e).root(), 0);
    }

    #[test]
    fn diff_finds_exact_leaves() {
        let a = sample(5000);
        let mut b = a.clone();
        let changed = ["k10", "k777", "k4321"];
        for k in changed {
            b.insert(k.to_string(), "new".to_string());
        }
        let d = 10;
        let (leaves, visited) =
            MerkleRange::build(d, &a).diff(&MerkleRange::build(d, &b));
        let mut want: Vec<usize> =
            changed.iter().map(|k| MerkleRange::leaf_of(d, k)).collect();
        want.sort();
        want.dedup();
        assert_eq!(leaves, want);
        assert!(visited <= 3 * 2 * (d as usize + 1), "{visited}");
    }

    #[test]
    fn repair_converges_random() {
        let mut s = 1u64;
        for _ in 0..20 {
            let mut a = sample(800);
            let mut b = a.clone();
            for _ in 0..30 {
                s = mix(s);
                let k = format!("k{}", s % 1200);
                let v = format!("x{}", s % 7);
                if s % 2 == 0 {
                    a.insert(k, v);
                } else {
                    b.insert(k, v);
                }
            }
            repair(6, &mut a, &mut b);
            assert_eq!(a, b);
            let ta = MerkleRange::build(6, &a);
            assert_eq!(ta.root(), MerkleRange::build(6, &b).root());
        }
    }
}
