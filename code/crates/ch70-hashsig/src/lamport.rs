//! 램포트 일회용 서명. 비밀키 512개, 서명 256개 값(8KiB).
//! 키 생성 $O(512)$ 해시, 서명 $O(1)$, 검증 $O(256)$ 해시.

use crate::{h_tagged, sha256::sha256, Digest};

/// 비밀키: 비트 위치 i마다 (0일 때 공개할 값, 1일 때 공개할 값).
pub struct SecretKey {
    sk: Vec<[Digest; 2]>,
    used: bool,
}

/// 공개키: 비밀값 각각의 해시.
#[derive(Clone, PartialEq, Debug)]
pub struct PublicKey(pub Vec<[Digest; 2]>);

/// 시드로부터 결정적으로 키 쌍을 만든다.
pub fn keygen(seed: &Digest) -> (SecretKey, PublicKey) {
    let mut sk = Vec::with_capacity(256);
    let mut pk = Vec::with_capacity(256);
    for i in 0..256u16 {
        let a = h_tagged(1, &[seed, &i.to_be_bytes(), &[0]]);
        let b = h_tagged(1, &[seed, &i.to_be_bytes(), &[1]]);
        pk.push([sha256(&a), sha256(&b)]);
        sk.push([a, b]);
    }
    (SecretKey { sk, used: false }, PublicKey(pk))
}

fn bit(d: &Digest, i: usize) -> usize {
    ((d[i / 8] >> (7 - i % 8)) & 1) as usize
}

impl SecretKey {
    /// 메시지 요약의 각 비트에 맞는 비밀값을 공개한다.
    /// 두 번째 호출은 `None`: 같은 키 재사용은 위조를 연다.
    pub fn sign(&mut self, msg: &[u8]) -> Option<Vec<Digest>> {
        if self.used {
            return None;
        }
        self.used = true;
        let d = sha256(msg);
        Some((0..256).map(|i| self.sk[i][bit(&d, i)]).collect())
    }
}

/// 공개된 값의 해시가 공개키의 해당 칸과 같은지 본다.
pub fn verify(pk: &PublicKey, msg: &[u8], sig: &[Digest]) -> bool {
    if sig.len() != 256 {
        return false;
    }
    let d = sha256(msg);
    (0..256).all(|i| sha256(&sig[i]) == pk.0[i][bit(&d, i)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_verify_and_reuse_guard() {
        let (mut sk, pk) = keygen(&[7; 32]);
        let sig = sk.sign(b"hello").unwrap();
        assert!(verify(&pk, b"hello", &sig));
        assert!(!verify(&pk, b"hellp", &sig));
        assert!(sk.sign(b"again").is_none());
    }

    #[test]
    fn tampered_signature_fails() {
        let (mut sk, pk) = keygen(&[1; 32]);
        let mut sig = sk.sign(b"m").unwrap();
        sig[100][0] ^= 1;
        assert!(!verify(&pk, b"m", &sig));
        assert!(!verify(&pk, b"m", &sig[..255]));
    }
}
