//! 빈터니츠 일회용 서명(WOTS), 빈터니츠 매개변수 w = 16.
//! 메시지 사슬 64개 + 체크섬 사슬 3개 = 67개 사슬.
//! 서명 크기 67 x 32 = 2,144바이트(램포트의 약 4분의 1).
//! 키 생성 최대 67 x 15번 해시, 서명·검증도 같은 규모.

use crate::{h_tagged, sha256::sha256, Digest};

pub const W: usize = 16;
pub const LEN1: usize = 64;
pub const LEN2: usize = 3;
pub const LEN: usize = LEN1 + LEN2;

/// 사슬 함수: 값 x를 위치 `start`에서 `steps`번 해시한다.
/// 위치마다 다른 태그를 넣어 사슬의 칸끼리 섞이지 않게 한다.
pub fn chain(
    x: &Digest,
    chain_id: usize,
    start: usize,
    steps: usize,
) -> Digest {
    let mut v = *x;
    for j in start..start + steps {
        v = h_tagged(
            2,
            &[&v, &(chain_id as u16).to_be_bytes(), &[j as u8]],
        );
    }
    v
}

/// 메시지 요약을 기수 16 자리 64개 + 체크섬 자리 3개로 편다.
pub fn base_w_with_checksum(d: &Digest) -> [usize; LEN] {
    let mut out = [0usize; LEN];
    for i in 0..32 {
        out[2 * i] = (d[i] >> 4) as usize;
        out[2 * i + 1] = (d[i] & 15) as usize;
    }
    // 체크섬 = sum(15 - a_i). 최대 64 x 15 = 960 < 16^3.
    let csum: usize = out[..LEN1].iter().map(|a| W - 1 - a).sum();
    out[LEN1] = (csum >> 8) & 15;
    out[LEN1 + 1] = (csum >> 4) & 15;
    out[LEN1 + 2] = csum & 15;
    out
}

pub struct SecretKey(pub Vec<Digest>);

/// 공개키: 각 사슬의 끝(15번 해시한 값).
#[derive(Clone, PartialEq, Debug)]
pub struct PublicKey(pub Vec<Digest>);

impl PublicKey {
    /// 공개키 전체를 32바이트로 압축한다(머클 잎으로 쓴다).
    pub fn compress(&self) -> Digest {
        let flat: Vec<u8> = self.0.iter().flatten().copied().collect();
        sha256(&flat)
    }
}

pub fn keygen(seed: &Digest, index: u32) -> (SecretKey, PublicKey) {
    let sk: Vec<Digest> = (0..LEN as u16)
        .map(|i| {
            h_tagged(3, &[seed, &index.to_be_bytes(), &i.to_be_bytes()])
        })
        .collect();
    let pk = sk
        .iter()
        .enumerate()
        .map(|(i, x)| chain(x, i, 0, W - 1))
        .collect();
    (SecretKey(sk), PublicKey(pk))
}

/// 자리 값 a_i만큼 사슬을 올린 값을 공개한다.
pub fn sign(sk: &SecretKey, msg: &[u8]) -> Vec<Digest> {
    let a = base_w_with_checksum(&sha256(msg));
    (0..LEN).map(|i| chain(&sk.0[i], i, 0, a[i])).collect()
}

/// 서명에서 나머지 15 - a_i 칸을 올려 공개키를 복원한다.
pub fn pk_from_sig(msg: &[u8], sig: &[Digest]) -> Option<PublicKey> {
    if sig.len() != LEN {
        return None;
    }
    let a = base_w_with_checksum(&sha256(msg));
    Some(PublicKey(
        (0..LEN)
            .map(|i| chain(&sig[i], i, a[i], W - 1 - a[i]))
            .collect(),
    ))
}

pub fn verify(pk: &PublicKey, msg: &[u8], sig: &[Digest]) -> bool {
    pk_from_sig(msg, sig).as_ref() == Some(pk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let (sk, pk) = keygen(&[9; 32], 0);
        for m in [&b""[..], b"a", b"post-quantum"] {
            let s = sign(&sk, m);
            assert!(verify(&pk, m, &s));
            assert!(!verify(&pk, b"other", &s));
        }
    }

    #[test]
    fn checksum_blocks_forward_forgery() {
        // 어떤 자리를 올리면(사슬을 더 해시하면) 체크섬 자리는
        // 반드시 줄어야 한다. 줄이려면 역해시가 필요하다.
        let d1 = [0u8; 32];
        let mut d2 = d1;
        d2[0] = 0x10;
        let a1 = base_w_with_checksum(&d1);
        let a2 = base_w_with_checksum(&d2);
        assert!(a2[0] > a1[0]);
        let c1 = a1[LEN1..].iter().fold(0, |s, x| s * 16 + x);
        let c2 = a2[LEN1..].iter().fold(0, |s, x| s * 16 + x);
        assert!(c2 < c1);
    }

    #[test]
    fn chain_composes() {
        let x = [5u8; 32];
        let a = chain(&chain(&x, 3, 0, 4), 3, 4, 7);
        assert_eq!(a, chain(&x, 3, 0, 11));
    }
}
