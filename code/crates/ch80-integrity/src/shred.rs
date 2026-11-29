//! 암호 파기(crypto-shredding): 사용자마다 따로 키를 두고,
//! 삭제 요청이 오면 데이터 대신 키를 지운다. 백업과 복제본에
//! 남은 암호문은 키 없이는 영원히 읽을 수 없다.
//! 암호: HMAC-SHA256 카운터 모드 키 스트림 + 암호 후 MAC.
//! (교육용. 실전은 AES-GCM이나 ChaCha20-Poly1305를 쓴다.)

use crate::sha256::{ct_eq, hmac, Hash};
use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NoKey,
    BadTag,
}

/// 저장되는 레코드. 백업 테이프에 그대로 복사된다고 가정한다.
#[derive(Clone)]
pub struct Sealed {
    pub nonce: u64,
    pub body: Vec<u8>,
    pub tag: Hash,
}

pub struct KeyVault {
    keys: HashMap<u64, Hash>,
    master: Vec<u8>,
    counter: u64,
}

fn stream(key: &Hash, nonce: u64, data: &mut [u8]) {
    for (blk, chunk) in data.chunks_mut(32).enumerate() {
        let pad = hmac(
            key,
            &[b"E", &nonce.to_be_bytes(), &(blk as u64).to_be_bytes()],
        );
        for (d, p) in chunk.iter_mut().zip(pad.iter()) {
            *d ^= p;
        }
    }
}

fn tag(key: &Hash, nonce: u64, body: &[u8]) -> Hash {
    hmac(key, &[b"T", &nonce.to_be_bytes(), body])
}

impl KeyVault {
    pub fn new(master: &[u8]) -> Self {
        KeyVault {
            keys: HashMap::new(),
            master: master.to_vec(),
            counter: 0,
        }
    }

    /// 사용자 키를 만든다(이미 있으면 그대로).
    pub fn enroll(&mut self, user: u64) {
        self.counter += 1;
        let c = self.counter.to_be_bytes();
        let k = hmac(&self.master, &[b"K", &user.to_be_bytes(), &c]);
        self.keys.entry(user).or_insert(k);
    }

    /// 암호화. 매번 새 nonce를 쓴다. O(길이).
    pub fn seal(&mut self, user: u64, msg: &[u8]) -> Result<Sealed, Error> {
        self.counter += 1;
        let nonce = self.counter;
        let key = self.keys.get(&user).ok_or(Error::NoKey)?;
        let mut body = msg.to_vec();
        stream(key, nonce, &mut body);
        let t = tag(key, nonce, &body);
        Ok(Sealed {
            nonce,
            body,
            tag: t,
        })
    }

    /// 복호화. MAC을 먼저 상수 시간으로 확인한다.
    pub fn open(&self, user: u64, s: &Sealed) -> Result<Vec<u8>, Error> {
        let key = self.keys.get(&user).ok_or(Error::NoKey)?;
        if !ct_eq(&tag(key, s.nonce, &s.body), &s.tag) {
            return Err(Error::BadTag);
        }
        let mut out = s.body.clone();
        stream(key, s.nonce, &mut out);
        Ok(out)
    }

    /// 잊힐 권리: 키를 0으로 덮어쓰고 지운다. O(1).
    /// 주의: 메모리 덮어쓰기는 최적화로 사라질 수 있어
    /// `black_box`로 막는다. 스왑·코어 덤프 사본은 별개다.
    pub fn forget(&mut self, user: u64) -> bool {
        match self.keys.get_mut(&user) {
            Some(k) => {
                k.fill(0);
                std::hint::black_box(&k);
                self.keys.remove(&user);
                true
            }
            None => false,
        }
    }
}
