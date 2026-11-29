//! 40장: 오토마톤 기반 구조.
//!
//! - [`dawg`]: 정렬된 단어로 최소 DAWG 를 한 번에 만든다(Daciuk).
//! - [`fst`]: 단어마다 `u64` 값을 붙인 최소 유한 상태 변환기.
//! - [`lev`]: 레벤슈타인 오토마톤(행 상태와 명시적 DFA).
//!
//! 세 구조는 [`Automaton`] 트레이트로 만난다. 사전 구조는
//! 오토마톤과 "동시에 걸어가며" 퍼지 검색·접두사 검색을 한다.

pub mod dawg;
pub mod fst;
pub mod lev;

/// 바이트 단위로 입력을 먹는 결정적 오토마톤.
pub trait Automaton {
    /// 오토마톤의 상태. 사전을 탐색하는 동안 스택에 쌓인다.
    type State: Clone;
    /// 시작 상태.
    fn start(&self) -> Self::State;
    /// 상태 `s` 에서 바이트 `b` 를 읽은 다음 상태.
    fn step(&self, s: &Self::State, b: u8) -> Self::State;
    /// 지금까지 읽은 문자열을 받아들이는가.
    fn is_match(&self, s: &Self::State) -> bool;
    /// 이 상태에서 앞으로 받아들일 가능성이 남아 있는가.
    /// `false` 이면 사전 탐색에서 가지를 쳐 낸다.
    fn can_match(&self, s: &Self::State) -> bool;
}

/// 주어진 접두사로 시작하는 문자열을 받아들이는 오토마톤.
pub struct Prefix<'a>(pub &'a [u8]);

impl Automaton for Prefix<'_> {
    /// 일치한 길이, 실패하면 `None`.
    type State = Option<usize>;
    fn start(&self) -> Option<usize> {
        Some(0)
    }
    fn step(&self, s: &Option<usize>, b: u8) -> Option<usize> {
        match *s {
            Some(i) if i == self.0.len() => Some(i),
            Some(i) if self.0[i] == b => Some(i + 1),
            _ => None,
        }
    }
    fn is_match(&self, s: &Option<usize>) -> bool {
        *s == Some(self.0.len())
    }
    fn can_match(&self, s: &Option<usize>) -> bool {
        s.is_some()
    }
}

/// 테스트용 의사 난수 생성기(xorshift64*).
#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    /// 알파벳 `abc...` 중 앞 `sigma` 개로 길이 `0..max` 단어.
    pub fn word(&mut self, sigma: u8, max: u64) -> Vec<u8> {
        let len = self.below(max + 1);
        (0..len)
            .map(|_| b'a' + self.below(sigma as u64) as u8)
            .collect()
    }
}
