//! Path ORAM(Stefanov 외, 2013)의 교육용 시뮬레이션.
//! 서버는 버킷 트리만 보고, 매 접근마다 무작위 잎 하나로 가는
//! 경로 전체를 읽고 다시 쓴다. 실제로는 버킷을 매번 새로
//! 암호화해 내용 변화도 감추지만 여기서는 생략한다.

use std::collections::BTreeMap;

/// 버킷당 블록 수 Z. 논문은 Z = 4를 권한다.
pub const Z: usize = 4;

/// 결정적 의사난수(시험 재현용). 실전은 CSPRNG를 쓴다.
pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as usize % n
    }
}

pub struct PathOram {
    levels: u32,                  // 잎 깊이 L
    tree: Vec<Vec<(usize, u64)>>, // 힙 번호 1.. 의 버킷
    pos: Vec<usize>,              // 블록 → 잎(클라이언트 비밀)
    stash: BTreeMap<usize, u64>,  // 클라이언트 임시 보관소
    rng: Rng,
    /// 서버가 관찰한 잎 번호들(접근 흔적).
    pub trace: Vec<usize>,
    /// 지금까지 본 스태시 최대 크기.
    pub max_stash: usize,
}

impl PathOram {
    /// 블록 n개(값 0으로 시작). 서버 저장량 O(Z·n).
    pub fn new(n: usize, seed: u64) -> Self {
        let mut levels = 0;
        while (1usize << levels) < n.max(1) {
            levels += 1;
        }
        let leaves = 1usize << levels;
        let mut rng = Rng(seed | 1);
        let pos = (0..n).map(|_| rng.below(leaves)).collect();
        let mut o = PathOram {
            levels,
            tree: vec![Vec::new(); 2 * leaves],
            pos,
            stash: BTreeMap::new(),
            rng,
            trace: Vec::new(),
            max_stash: 0,
        };
        for b in 0..n {
            o.stash.insert(b, 0);
        }
        // 처음 배치도 일반 접근과 같은 "경로 쓰기"로 흘려 보낸다.
        for b in 0..n {
            let leaf = o.pos[b];
            o.write_path(leaf);
        }
        o
    }

    pub fn leaves(&self) -> usize {
        1 << self.levels
    }

    /// 잎 x로 가는 경로에서 깊이 l의 버킷 번호.
    fn node(&self, x: usize, l: u32) -> usize {
        (self.leaves() + x) >> (self.levels - l)
    }

    fn write_path(&mut self, x: usize) {
        for l in (0..=self.levels).rev() {
            let id = self.node(x, l);
            let room = Z - self.tree[id].len();
            let fits: Vec<usize> = self
                .stash
                .keys()
                .copied()
                .filter(|&b| self.node(self.pos[b], l) == id)
                .take(room)
                .collect();
            let bucket = &mut self.tree[id];
            for b in fits {
                let v = self.stash.remove(&b).unwrap();
                bucket.push((b, v));
            }
        }
    }

    /// 한 번의 접근: 읽고(new = None) 또는 쓰고 옛 값을 준다.
    /// 대역폭 O(Z log n), 스태시는 높은 확률로 O(log n).
    pub fn access(&mut self, b: usize, new: Option<u64>) -> u64 {
        let x = self.pos[b];
        self.pos[b] = self.rng.below(self.leaves());
        self.trace.push(x);
        for l in 0..=self.levels {
            let id = self.node(x, l);
            for (blk, v) in self.tree[id].drain(..) {
                self.stash.insert(blk, v);
            }
        }
        let old = self.stash[&b];
        if let Some(v) = new {
            self.stash.insert(b, v);
        }
        self.max_stash = self.max_stash.max(self.stash.len());
        self.write_path(x);
        old
    }

    pub fn read(&mut self, b: usize) -> u64 {
        self.access(b, None)
    }

    pub fn write(&mut self, b: usize, v: u64) {
        self.access(b, Some(v));
    }

    /// 불변식 검사: 모든 블록은 정확히 한 곳(스태시 또는 자기
    /// 잎 경로 위의 버킷)에 있고, 버킷은 Z개를 넘지 않는다.
    pub fn check_invariant(&self) -> bool {
        let mut seen = vec![0u32; self.pos.len()];
        for (&b, _) in &self.stash {
            seen[b] += 1;
        }
        for id in 1..self.tree.len() {
            if self.tree[id].len() > Z {
                return false;
            }
            let depth = usize::BITS - 1 - id.leading_zeros();
            for &(b, _) in &self.tree[id] {
                seen[b] += 1;
                if self.node(self.pos[b], depth) != id {
                    return false;
                }
            }
        }
        seen.iter().all(|&c| c == 1)
    }
}
