//! 딕셔너리 부호화: 서로 다른 값을 표에 한 번만 두고 번호로 가리킨다.
use std::collections::HashMap;
use std::hash::Hash;

/// 딕셔너리로 부호화한 칼럼.
#[derive(Debug, Clone)]
pub struct DictColumn<T> {
    /// 서로 다른 값. 번호 = 위치.
    pub dict: Vec<T>,
    /// 행마다 딕셔너리 번호.
    pub codes: Vec<u32>,
}

impl<T: Eq + Hash + Clone> DictColumn<T> {
    /// 처음 나온 순서로 번호를 매긴다. 기대 O(n).
    pub fn encode(values: &[T]) -> Self {
        let mut index: HashMap<T, u32> = HashMap::new();
        let mut dict = Vec::new();
        let codes = values
            .iter()
            .map(|v| {
                *index.entry(v.clone()).or_insert_with(|| {
                    dict.push(v.clone());
                    (dict.len() - 1) as u32
                })
            })
            .collect();
        DictColumn { dict, codes }
    }

    /// 원래 값으로 되돌린다. O(n).
    pub fn decode(&self) -> Vec<T> {
        self.codes
            .iter()
            .map(|&c| self.dict[c as usize].clone())
            .collect()
    }

    /// `v`와 같은 행 번호들. 문자열 비교는 딕셔너리에서 한 번만 하고,
    /// 행마다는 정수 비교만 한다. O(|dict| + n).
    pub fn rows_eq(&self, v: &T) -> Vec<usize> {
        match self.dict.iter().position(|d| d == v) {
            None => Vec::new(),
            Some(c) => self
                .codes
                .iter()
                .enumerate()
                .filter(|(_, &x)| x as usize == c)
                .map(|(i, _)| i)
                .collect(),
        }
    }
}

impl<T: Ord + Eq + Hash + Clone> DictColumn<T> {
    /// 정렬된 딕셔너리로 다시 번호를 매긴다. 그러면 번호 순서가
    /// 값 순서와 같아져 범위 조건을 정수 비교로 풀 수 있다.
    /// O(d log d + n).
    pub fn sorted(mut self) -> Self {
        let mut order: Vec<u32> = (0..self.dict.len() as u32).collect();
        order.sort_by(|&a, &b| {
            self.dict[a as usize].cmp(&self.dict[b as usize])
        });
        let mut remap = vec![0u32; order.len()];
        for (new, &old) in order.iter().enumerate() {
            remap[old as usize] = new as u32;
        }
        for c in &mut self.codes {
            *c = remap[*c as usize];
        }
        let old = std::mem::take(&mut self.dict);
        self.dict =
            order.iter().map(|&o| old[o as usize].clone()).collect();
        self
    }

    /// 정렬된 딕셔너리에서 `lo <= 값 < hi`인 행 수.
    pub fn count_range(&self, lo: &T, hi: &T) -> usize {
        let a = self.dict.partition_point(|d| d < lo) as u32;
        let b = self.dict.partition_point(|d| d < hi) as u32;
        self.codes.iter().filter(|&&c| a <= c && c < b).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rng;

    #[test]
    fn example() {
        let v = ["서울", "부산", "서울", "대구", "서울"];
        let d = DictColumn::encode(&v);
        assert_eq!(d.dict, vec!["서울", "부산", "대구"]);
        assert_eq!(d.codes, vec![0, 1, 0, 2, 0]);
        assert_eq!(d.rows_eq(&"서울"), vec![0, 2, 4]);
        assert!(d.rows_eq(&"광주").is_empty());
        let s = d.sorted();
        assert_eq!(s.decode(), v.to_vec());
        assert!(s.dict.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn random_against_naive() {
        let mut r = Rng(3);
        for _ in 0..200 {
            let n = r.below(300) as usize;
            let k = 1 + r.below(20);
            let v: Vec<u64> = (0..n).map(|_| r.below(k) * 10).collect();
            let d = DictColumn::encode(&v);
            assert_eq!(d.decode(), v);
            let probe = r.below(k) * 10;
            let naive: Vec<usize> =
                (0..n).filter(|&i| v[i] == probe).collect();
            assert_eq!(d.rows_eq(&probe), naive);
            let s = d.sorted();
            assert_eq!(s.decode(), v);
            let (lo, hi) = (r.below(k * 10), r.below(k * 10));
            let naive = v.iter().filter(|&&x| lo <= x && x < hi).count();
            assert_eq!(s.count_range(&lo, &hi), naive);
        }
    }
}
