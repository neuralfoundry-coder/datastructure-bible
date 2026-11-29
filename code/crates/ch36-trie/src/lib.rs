//! 36장: 트라이. 배열 트라이, 해시 트라이(자동 완성),
//! 이중 배열 트라이, 래딕스 트리(패트리샤).

pub mod array_trie;
pub mod double_array;
pub mod hash_trie;
pub mod radix;

#[cfg(test)]
pub(crate) struct Rng(pub u64);

#[cfg(test)]
impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    /// 알파벳 앞 `sigma`글자로 된 길이 0..=max_len 무작위 문자열.
    pub fn word(&mut self, sigma: u8, max_len: usize) -> String {
        let len = self.below(max_len + 1);
        (0..len)
            .map(|_| (b'a' + self.below(sigma as usize) as u8) as char)
            .collect()
    }
}
