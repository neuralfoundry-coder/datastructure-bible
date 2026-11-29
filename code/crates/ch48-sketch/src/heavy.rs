//! 헤비 히터: Misra–Gries 와 Space-Saving.

use std::collections::HashMap;
use std::hash::Hash;

/// Misra–Gries 요약(1982). 카운터 k-1 개로 빈도 > N/k 인 원소를
/// 모두 후보로 남긴다. 추정값은 f(x) - N/k ≤ f̂(x) ≤ f(x).
/// - `add`: 분할 상환 O(1)(감소 단계는 O(k) 이지만 드물다)
#[derive(Clone, Debug)]
pub struct MisraGries<T> {
    k: usize,
    counters: HashMap<T, u64>,
    n: u64,
}

impl<T: Hash + Eq + Clone> MisraGries<T> {
    /// k ≥ 2. 카운터는 최대 k-1 개.
    pub fn new(k: usize) -> Self {
        assert!(k >= 2);
        MisraGries {
            k,
            counters: HashMap::new(),
            n: 0,
        }
    }

    /// 원소 하나를 본다.
    pub fn add(&mut self, x: T) {
        self.n += 1;
        if let Some(c) = self.counters.get_mut(&x) {
            *c += 1;
        } else if self.counters.len() < self.k - 1 {
            self.counters.insert(x, 1);
        } else {
            // 모든 카운터를 1씩 줄이고 0 이 된 것을 버린다.
            self.counters.retain(|_, c| {
                *c -= 1;
                *c > 0
            });
        }
    }

    /// 과소 추정값(없으면 0).
    pub fn estimate(&self, x: &T) -> u64 {
        self.counters.get(x).copied().unwrap_or(0)
    }

    /// 빈도 > N/k 일 수 있는 후보들.
    pub fn candidates(&self) -> Vec<(T, u64)> {
        let mut v: Vec<_> =
            self.counters.iter().map(|(k, c)| (k.clone(), *c)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v
    }

    /// 본 원소 수 N.
    pub fn total(&self) -> u64 {
        self.n
    }
}

/// Space-Saving(Metwally, Agrawal, El Abbadi 2005). 카운터 k 개.
/// 가득 차면 최솟값 카운터를 새 원소에게 넘기고 +1 한다.
/// 추정값은 f(x) ≤ f̂(x) ≤ f(x) + min ≤ f(x) + N/k.
/// - `add`: 이 구현은 최솟값을 선형 탐색하므로 O(k).
///   스트림 요약(stream-summary) 연결 리스트로 O(1) 이 된다.
#[derive(Clone, Debug)]
pub struct SpaceSaving<T> {
    k: usize,
    /// 원소 → (카운트, 과대 추정 상한 ε)
    counters: HashMap<T, (u64, u64)>,
    n: u64,
}

impl<T: Hash + Eq + Clone> SpaceSaving<T> {
    /// 카운터 k 개.
    pub fn new(k: usize) -> Self {
        assert!(k >= 1);
        SpaceSaving {
            k,
            counters: HashMap::new(),
            n: 0,
        }
    }

    /// 원소 하나를 본다.
    pub fn add(&mut self, x: T) {
        self.n += 1;
        if let Some(e) = self.counters.get_mut(&x) {
            e.0 += 1;
            return;
        }
        if self.counters.len() < self.k {
            self.counters.insert(x, (1, 0));
            return;
        }
        let (victim, &(min, _)) = self
            .counters
            .iter()
            .min_by_key(|(_, v)| v.0)
            .expect("k ≥ 1");
        let victim = victim.clone();
        self.counters.remove(&victim);
        self.counters.insert(x, (min + 1, min));
    }

    /// 과대 추정값(없으면 현재 최솟값 이하라는 뜻으로 0).
    pub fn estimate(&self, x: &T) -> u64 {
        self.counters.get(x).map(|e| e.0).unwrap_or(0)
    }

    /// 카운트 내림차순 (원소, 추정, 오차 상한).
    pub fn top(&self) -> Vec<(T, u64, u64)> {
        let mut v: Vec<_> = self
            .counters
            .iter()
            .map(|(k, e)| (k.clone(), e.0, e.1))
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v
    }

    /// 본 원소 수 N.
    pub fn total(&self) -> u64 {
        self.n
    }
}
