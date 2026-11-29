//! 해시 체인: 각 기록이 직전 기록의 해시를 품는다.
use crate::sha256::sha256_parts;
use crate::Hash;

/// 덧붙이기 전용 로그. `head`는 지금까지 전체의 요약이다.
/// 덧붙이기 O(기록 길이), 전체 검증 O(전체 길이).
#[derive(Clone, Debug, Default)]
pub struct HashChain {
    entries: Vec<Vec<u8>>,
    links: Vec<Hash>,
}

impl HashChain {
    /// 빈 체인. 머리는 0으로 채운 해시다.
    pub fn new() -> Self {
        Self::default()
    }
    /// 현재 머리 해시.
    pub fn head(&self) -> Hash {
        self.links.last().copied().unwrap_or([0; 32])
    }
    /// 기록을 덧붙이고 새 머리를 돌려준다.
    /// link_i = H(link_(i-1) || 길이 || 기록).
    pub fn append(&mut self, data: &[u8]) -> Hash {
        let prev = self.head();
        let len = (data.len() as u64).to_be_bytes();
        let h = sha256_parts(&[&prev, &len, data]);
        self.entries.push(data.to_vec());
        self.links.push(h);
        h
    }
    /// 기록 수.
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    /// 비었는가.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// 처음부터 다시 계산해 `head`와 맞는지 본다.
    pub fn verify(entries: &[Vec<u8>], head: &Hash) -> bool {
        let mut c = HashChain::new();
        for e in entries {
            c.append(e);
        }
        c.head() == *head
    }
    /// 기록 사본(검증 실험용).
    pub fn entries(&self) -> Vec<Vec<u8>> {
        self.entries.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tamper_is_detected() {
        let mut c = HashChain::new();
        for s in ["입금 100", "출금 30", "입금 5"] {
            c.append(s.as_bytes());
        }
        let head = c.head();
        let mut e = c.entries();
        assert!(HashChain::verify(&e, &head));
        e[1] = "출금 3".as_bytes().to_vec();
        assert!(!HashChain::verify(&e, &head));
        e.truncate(2);
        assert!(!HashChain::verify(&e, &head));
    }

    #[test]
    fn length_prefix_blocks_boundary_shift() {
        let mut a = HashChain::new();
        a.append(b"ab");
        a.append(b"c");
        let mut b = HashChain::new();
        b.append(b"a");
        b.append(b"bc");
        assert_ne!(a.head(), b.head());
    }
}
