//! 팻 노드 부분 영속 배열.
//!
//! 칸마다 (버전, 값) 기록을 쌓는다. 새 버전은 최신 버전에서만
//! 만들 수 있고(부분 영속), 모든 옛 버전을 읽을 수 있다.

/// 부분 영속 배열.
pub struct FatArray<T> {
    cells: Vec<Vec<(usize, T)>>,
    version: usize,
}

impl<T: Clone> FatArray<T> {
    /// 버전 0: 모든 칸이 `init`.
    pub fn new(n: usize, init: T) -> Self {
        FatArray {
            cells: vec![vec![(0, init)]; n],
            version: 0,
        }
    }

    /// 최신 버전 번호.
    pub fn version(&self) -> usize {
        self.version
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// 최신 버전에서 칸 i를 바꿔 새 버전을 만든다. O(1) 추가 공간.
    pub fn set(&mut self, i: usize, v: T) -> usize {
        self.version += 1;
        self.cells[i].push((self.version, v));
        self.version
    }

    /// 버전 `ver`의 칸 i. 기록에서 이분 탐색, O(log 기록 수).
    pub fn get(&self, ver: usize, i: usize) -> &T {
        assert!(ver <= self.version, "미래 버전은 없다");
        let h = &self.cells[i];
        let pos = h.partition_point(|(v, _)| *v <= ver);
        &h[pos - 1].1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn reads_every_version() {
        let mut rng = Rng(31);
        let n = 50;
        let mut fa = FatArray::new(n, 0u64);
        let mut snaps = vec![vec![0u64; n]];
        for _ in 0..2000 {
            let i = rng.below(n as u64) as usize;
            let v = rng.next();
            let ver = fa.set(i, v);
            let mut s = snaps.last().unwrap().clone();
            s[i] = v;
            snaps.push(s);
            assert_eq!(ver, snaps.len() - 1);
        }
        for (ver, s) in snaps.iter().enumerate() {
            for (i, x) in s.iter().enumerate() {
                assert_eq!(fa.get(ver, i), x);
            }
        }
    }
}
