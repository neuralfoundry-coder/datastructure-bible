//! 레벤슈타인 오토마톤: "질의어 `q` 와 편집 거리 `k` 이하인
//! 문자열"을 받아들이는 오토마톤.
//!
//! [`LevRow`] 는 동적 계획법 표의 한 행을 상태로 쓴다(지연 DFA).
//! [`LevDfa`] 는 그 상태들을 미리 모두 펼쳐 전이표로 만든다.

use crate::Automaton;
use std::collections::HashMap;

/// 교과서식 편집 거리. $O(|a| |b|)$. 테스트 기준값으로 쓴다.
pub fn edit_distance(a: &[u8], b: &[u8]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, &x) in a.iter().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        for (j, &y) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] =
                (diag + (x != y) as usize).min(up + 1).min(row[j] + 1);
            diag = up;
        }
    }
    row[b.len()]
}

/// 행 상태 레벤슈타인 오토마톤. 상태 = 길이 `|q|+1` 인 행,
/// 각 칸은 `k+1` 에서 잘라 둔다. 한 걸음 $O(|q|)$.
pub struct LevRow {
    q: Vec<u8>,
    k: u32,
}

impl LevRow {
    /// 질의어와 허용 거리.
    pub fn new(q: &[u8], k: u32) -> Self {
        LevRow { q: q.to_vec(), k }
    }
}

impl Automaton for LevRow {
    type State = Vec<u32>;

    fn start(&self) -> Vec<u32> {
        (0..=self.q.len() as u32)
            .map(|v| v.min(self.k + 1))
            .collect()
    }

    fn step(&self, row: &Vec<u32>, b: u8) -> Vec<u32> {
        let cap = self.k + 1;
        let mut next = Vec::with_capacity(row.len());
        next.push((row[0] + 1).min(cap));
        for i in 1..row.len() {
            let sub = row[i - 1] + (self.q[i - 1] != b) as u32;
            let del = row[i] + 1;
            let ins = next[i - 1] + 1;
            next.push(sub.min(del).min(ins).min(cap));
        }
        next
    }

    fn is_match(&self, row: &Vec<u32>) -> bool {
        *row.last().unwrap() <= self.k
    }

    fn can_match(&self, row: &Vec<u32>) -> bool {
        row.iter().any(|&v| v <= self.k)
    }
}

/// 미리 펼친 레벤슈타인 DFA. 한 걸음 $O(1)$ 표 조회.
pub struct LevDfa {
    /// 바이트 → 문자 클래스. 질의어에 없는 바이트는 모두 마지막 클래스.
    class: [u8; 256],
    classes: usize,
    /// `trans[s * classes + c]`
    trans: Vec<u32>,
    accept: Vec<bool>,
    live: Vec<bool>,
}

impl LevDfa {
    /// 부분집합 구성처럼 너비 우선으로 도달 가능한 행 상태를 모두
    /// 모은다. 상태 수는 `|q|` 에 대해 선형이고 `k` 에 대해 지수적이다.
    pub fn build(q: &[u8], k: u32) -> LevDfa {
        let mut class = [u8::MAX; 256];
        let mut reps = Vec::new();
        for &b in q {
            if class[b as usize] == u8::MAX {
                class[b as usize] = reps.len() as u8;
                reps.push(b);
            }
        }
        // 질의어에 없는 바이트 하나를 "기타" 대표로 고른다.
        let other = (0..=255u8).find(|&b| class[b as usize] == u8::MAX);
        let classes = reps.len() + other.is_some() as usize;
        let oc = reps.len() as u8;
        for c in class.iter_mut() {
            if *c == u8::MAX {
                *c = oc;
            }
        }
        if let Some(o) = other {
            reps.push(o);
        }
        let row = LevRow::new(q, k);
        let mut id: HashMap<Vec<u32>, u32> = HashMap::new();
        let mut states = vec![row.start()];
        id.insert(states[0].clone(), 0);
        let mut trans = Vec::new();
        let mut i = 0;
        while i < states.len() {
            for &r in &reps {
                let ns = row.step(&states[i], r);
                let n = id.len() as u32;
                let t = *id.entry(ns.clone()).or_insert_with(|| {
                    states.push(ns);
                    n
                });
                trans.push(t);
            }
            i += 1;
        }
        let accept = states.iter().map(|s| row.is_match(s)).collect();
        let live = states.iter().map(|s| row.can_match(s)).collect();
        LevDfa {
            class,
            classes,
            trans,
            accept,
            live,
        }
    }

    /// 상태 수(죽은 상태 포함).
    pub fn state_count(&self) -> usize {
        self.accept.len()
    }

    /// 문자열 전체를 판정한다. $O(|s|)$.
    pub fn accepts(&self, s: &[u8]) -> bool {
        let mut st = 0u32;
        for &b in s {
            st = self.step(&st, b);
        }
        self.is_match(&st)
    }
}

impl Automaton for LevDfa {
    type State = u32;
    fn start(&self) -> u32 {
        0
    }
    fn step(&self, &s: &u32, b: u8) -> u32 {
        let c = self.class[b as usize] as usize;
        self.trans[s as usize * self.classes + c]
    }
    fn is_match(&self, &s: &u32) -> bool {
        self.accept[s as usize]
    }
    fn can_match(&self, &s: &u32) -> bool {
        self.live[s as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dawg::Dawg;
    use crate::fst::Fst;
    use crate::Rng;
    use std::collections::{BTreeMap, BTreeSet};

    fn run<A: Automaton>(a: &A, s: &[u8]) -> bool {
        let mut st = a.start();
        for &b in s {
            st = a.step(&st, b);
        }
        a.is_match(&st)
    }

    #[test]
    fn distance_basics() {
        assert_eq!(edit_distance(b"kitten", b"sitting"), 3);
        assert_eq!(edit_distance(b"", b"abc"), 3);
        assert_eq!(edit_distance(b"flaw", b"lawn"), 2);
    }

    #[test]
    fn row_and_dfa_agree_with_dp() {
        let mut rng = Rng(0x1234_5678_9abc_def1);
        for _ in 0..300 {
            let q = rng.word(4, 6);
            let k = rng.below(3) as u32;
            let r = LevRow::new(&q, k);
            let d = LevDfa::build(&q, k);
            for _ in 0..60 {
                let s = rng.word(5, 8);
                let want = edit_distance(&q, &s) <= k as usize;
                assert_eq!(run(&r, &s), want);
                assert_eq!(d.accepts(&s), want, "{q:?} {s:?} {k}");
            }
        }
    }

    #[test]
    fn can_match_never_prunes_a_match() {
        // 가지치기가 정답을 잃지 않는지: 어떤 접두사에서 can_match 가
        // false 라면 그 접두사로 시작하는 모든 문자열이 거부되어야 한다.
        let mut rng = Rng(99);
        for _ in 0..200 {
            let q = rng.word(3, 5);
            let r = LevRow::new(&q, 1);
            let p = rng.word(3, 4);
            let mut st = r.start();
            for &b in &p {
                st = r.step(&st, b);
            }
            if !r.can_match(&st) {
                for _ in 0..30 {
                    let mut s = p.clone();
                    s.extend(rng.word(3, 4));
                    assert!(edit_distance(&q, &s) > 1);
                }
            }
        }
    }

    #[test]
    fn fuzzy_search_over_dictionary() {
        let mut rng = Rng(2024);
        for _ in 0..100 {
            let mut set = BTreeSet::new();
            for _ in 0..80 {
                set.insert(rng.word(4, 6));
            }
            let dawg = Dawg::from_sorted(&set).unwrap();
            let map: BTreeMap<_, _> = set
                .iter()
                .enumerate()
                .map(|(i, w)| (w.clone(), i as u64))
                .collect();
            let fst =
                Fst::from_sorted(map.iter().map(|(k, &v)| (k, v))).unwrap();
            let q = rng.word(4, 5);
            for k in 0..3 {
                let want: Vec<_> = set
                    .iter()
                    .filter(|w| edit_distance(&q, w) <= k)
                    .cloned()
                    .collect();
                let dfa = LevDfa::build(&q, k as u32);
                assert_eq!(dawg.search(&dfa), want);
                assert_eq!(dawg.search(&LevRow::new(&q, k as u32)), want);
                let got: Vec<_> =
                    fst.search(&dfa).into_iter().map(|(w, _)| w).collect();
                assert_eq!(got, want);
            }
        }
    }

    #[test]
    fn state_counts_grow_with_k() {
        let q = b"datastructure";
        let s: Vec<_> =
            (0..4).map(|k| LevDfa::build(q, k).state_count()).collect();
        assert!(s.windows(2).all(|w| w[0] < w[1]), "{s:?}");
    }
}
