//! Redis 정렬 집합(sorted set)을 흉내 낸 작은 구현.
//!
//! Redis처럼 두 구조를 함께 쓴다.
//! - 멤버 → 점수: `HashMap` (ZSCORE를 O(1)에)
//! - (점수, 멤버) 순서: `SkipList` (ZRANK, ZRANGE를 O(log n)에)
//! 점수가 같으면 멤버 문자열의 사전순으로 순서를 정한다.

use crate::skiplist::SkipList;
use std::collections::HashMap;

/// f64 점수를 전순서로 비교하기 위한 감싸개. NaN은 받지 않는다.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Score(f64);

impl Eq for Score {}
impl Ord for Score {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.partial_cmp(&o.0).expect("NaN 점수는 거부된다")
    }
}

/// 멤버와 점수로 이루어진 정렬 집합.
pub struct SortedSet {
    dict: HashMap<String, f64>,
    list: SkipList<(Score, String), ()>,
}

impl SortedSet {
    /// 빈 집합.
    pub fn new(seed: u64) -> Self {
        SortedSet {
            dict: HashMap::new(),
            list: SkipList::with_seed(seed),
        }
    }

    /// 원소 수(ZCARD). O(1).
    pub fn len(&self) -> usize {
        self.dict.len()
    }

    /// 비었는지. O(1).
    pub fn is_empty(&self) -> bool {
        self.dict.is_empty()
    }

    /// ZADD. 새 멤버면 true. NaN이면 Err. 기대 O(log n).
    pub fn add(&mut self, member: &str, score: f64) -> Result<bool, &str> {
        if score.is_nan() {
            return Err("점수가 NaN이다");
        }
        let fresh = match self.dict.insert(member.to_string(), score) {
            Some(old) => {
                self.list.remove(&(Score(old), member.to_string()));
                false
            }
            None => true,
        };
        self.list.insert((Score(score), member.to_string()), ());
        Ok(fresh)
    }

    /// ZREM. 기대 O(log n).
    pub fn remove(&mut self, member: &str) -> bool {
        match self.dict.remove(member) {
            Some(s) => {
                self.list.remove(&(Score(s), member.to_string()));
                true
            }
            None => false,
        }
    }

    /// ZSCORE. 기대 O(1).
    pub fn score(&self, member: &str) -> Option<f64> {
        self.dict.get(member).copied()
    }

    /// ZRANK(0부터, 점수 오름차순). 기대 O(log n).
    pub fn rank(&self, member: &str) -> Option<usize> {
        let s = *self.dict.get(member)?;
        Some(self.list.rank(&(Score(s), member.to_string())))
    }

    /// ZRANGE start stop (양 끝 포함, 0부터). O(log n + m).
    pub fn range(&self, start: usize, stop: usize) -> Vec<(&str, f64)> {
        let mut out = Vec::new();
        if start >= self.len() || start > stop {
            return out;
        }
        if let Some((first, _)) = self.list.select(start) {
            let end = stop.min(self.len() - 1) - start + 1;
            let hi = (Score(f64::INFINITY), String::from("\u{10FFFF}"));
            for ((s, m), _) in self.list.range(first, hi).take(end) {
                out.push((m.as_str(), s.0));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaderboard() {
        let mut z = SortedSet::new(3);
        assert_eq!(z.add("kim", 50.0), Ok(true));
        assert_eq!(z.add("lee", 70.0), Ok(true));
        assert_eq!(z.add("park", 70.0), Ok(true));
        assert_eq!(z.add("choi", 10.0), Ok(true));
        assert_eq!(z.add("kim", 90.0), Ok(false));
        assert!(z.add("x", f64::NAN).is_err());
        assert_eq!(z.rank("choi"), Some(0));
        assert_eq!(z.rank("lee"), Some(1));
        assert_eq!(z.rank("park"), Some(2));
        assert_eq!(z.rank("kim"), Some(3));
        let top = z.range(2, 10);
        assert_eq!(top, vec![("park", 70.0), ("kim", 90.0)]);
        assert!(z.remove("lee"));
        assert!(!z.remove("lee"));
        assert_eq!(z.rank("kim"), Some(2));
        assert_eq!(z.len(), 3);
        assert_eq!(z.range(5, 9), vec![]);
    }
}
