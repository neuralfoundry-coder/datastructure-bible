use crate::merkle::*;
use crate::oram::{PathOram, Rng};
use crate::sha256::*;
use crate::shred::{Error, KeyVault};
use crate::sse::Client;
use std::collections::{BTreeMap, HashMap};

#[test]
fn sha256_known_vectors() {
    assert_eq!(
        hex(&sha256(b"")),
        "e3b0c44298fc1c149afbf4c8996fb924\
         27ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex(&sha256(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223\
         b00361a396177a9cb410ff61f20015ad"
    );
    // 블록 경계(55, 56, 64바이트)에서 조각 나눔과 일치해야 한다.
    for n in [55usize, 56, 63, 64, 65, 200] {
        let v = vec![7u8; n];
        let (a, b) = v.split_at(n / 3);
        assert_eq!(sha256(&v), sha256_parts(&[a, b]));
    }
}

/// 나이브 기준: 정의를 그대로 옮긴 재귀 루트.
fn naive_root(items: &[Vec<u8>]) -> Hash {
    match items.len() {
        0 => sha256(b""),
        1 => leaf_hash(&items[0]),
        n => {
            let k = (n - 1).next_power_of_two() / 2;
            let k = if k == 0 { 1 } else { k };
            let k = if k * 2 < n { k * 2 } else { k };
            node_hash(&naive_root(&items[..k]), &naive_root(&items[k..]))
        }
    }
}

#[test]
fn merkle_roots_and_proofs() {
    let mut log = MerkleLog::new();
    let mut items: Vec<Vec<u8>> = Vec::new();
    assert_eq!(log.root(), naive_root(&items));
    for i in 0..70u32 {
        let d = format!("cert-{i}").into_bytes();
        log.append(&d);
        items.push(d);
        let n = log.len();
        let root = log.root();
        assert_eq!(root, naive_root(&items), "n = {n}");
        for m in 0..n {
            let p = log.prove(m).unwrap();
            assert!(p.len() <= 7);
            assert!(verify(&root, n, m, &items[m], &p));
            // 다른 위치, 다른 데이터, 잘린 증명은 모두 거부.
            assert!(!verify(&root, n, m, b"forged", &p));
            if n > 1 {
                assert!(!verify(&root, n, (m + 1) % n, &items[m], &p));
                assert!(!verify(&root, n, m, &items[m], &p[1..]));
            }
        }
    }
    assert!(log.prove(70).is_none());
}

#[test]
fn leaf_node_confusion_is_blocked() {
    // 내부 노드 값을 "잎 데이터"로 내밀어도 통하지 않는다.
    let mut log = MerkleLog::new();
    for d in [b"a", b"b", b"c", b"d"] {
        log.append(d);
    }
    let l = node_hash(&leaf_hash(b"a"), &leaf_hash(b"b"));
    let r = node_hash(&leaf_hash(b"c"), &leaf_hash(b"d"));
    let mut fake = Vec::new();
    fake.extend_from_slice(&l);
    fake.extend_from_slice(&r);
    assert!(!verify(&log.root(), 1, 0, &fake, &[]));
}

#[test]
fn oram_matches_hashmap_and_keeps_invariant() {
    let n = 64;
    let mut o = PathOram::new(n, 2024);
    let mut model: HashMap<usize, u64> = HashMap::new();
    let mut rng = Rng(99);
    for step in 0..5000 {
        let b = rng.below(n);
        if rng.below(2) == 0 {
            let v = step as u64 + 1;
            o.write(b, v);
            model.insert(b, v);
        } else {
            let want = *model.get(&b).unwrap_or(&0);
            assert_eq!(o.read(b), want);
        }
        if step % 500 == 0 {
            assert!(o.check_invariant());
        }
    }
    assert!(o.check_invariant());
    // 스태시는 작게 유지된다(경험적 상한).
    assert!(o.max_stash < 40, "max stash = {}", o.max_stash);
}

#[test]
fn oram_trace_looks_the_same_for_any_pattern() {
    // 같은 블록만 두드리는 패턴과 훑는 패턴의 흔적 분포 비교.
    let n = 32;
    let runs = 8000;
    let count = |pattern: &dyn Fn(usize) -> usize, seed| {
        let mut o = PathOram::new(n, seed);
        for i in 0..runs {
            o.read(pattern(i));
        }
        let mut c: BTreeMap<usize, usize> = BTreeMap::new();
        for &x in &o.trace {
            *c.entry(x).or_default() += 1;
        }
        c
    };
    let hot = count(&|_| 0, 11);
    let scan = count(&|i| i % n, 12);
    let expect = runs / n; // 잎마다 약 250번
    for c in [&hot, &scan] {
        assert_eq!(c.len(), n);
        for (_, &k) in c.iter() {
            assert!(k > expect / 2 && k < expect * 2, "{k}");
        }
    }
}

#[test]
fn sse_search_matches_plain_index() {
    let c = Client::new(b"client secret");
    let docs = vec![
        ("rust", vec![1, 4, 9]),
        ("merkle", vec![4]),
        ("oram", vec![2, 3, 5, 7, 11]),
    ];
    let idx = c.build(&docs);
    assert_eq!(idx.len(), 9);
    for (w, ids) in &docs {
        assert_eq!(&idx.search(&c.token(w)), ids);
    }
    assert!(idx.search(&c.token("absent")).is_empty());
    // 다른 키로 만든 토큰은 아무것도 못 찾는다.
    let eve = Client::new(b"guess");
    assert!(idx.search(&eve.token("rust")).is_empty());
    // 검색 패턴 누설: 같은 질의 = 같은 토큰.
    assert_eq!(c.token("rust"), c.token("rust"));
}

#[test]
fn crypto_shredding_makes_backups_unreadable() {
    let mut v = KeyVault::new(b"master");
    v.enroll(1);
    v.enroll(2);
    let a = v.seal(1, b"alice: 010-1234-5678").unwrap();
    let b = v.seal(2, b"bob").unwrap();
    let backup = vec![a.clone(), b.clone()]; // 복제본
    assert_eq!(v.open(1, &a).unwrap(), b"alice: 010-1234-5678");
    // 변조는 MAC이 잡는다.
    let mut t = a.clone();
    t.body[0] ^= 1;
    assert_eq!(v.open(1, &t), Err(Error::BadTag));
    // 다른 사용자 키로는 열리지 않는다.
    assert_eq!(v.open(2, &a), Err(Error::BadTag));
    // 잊힐 권리 집행.
    assert!(v.forget(1));
    assert!(!v.forget(1));
    assert_eq!(v.open(1, &backup[0]), Err(Error::NoKey));
    assert_eq!(v.open(2, &backup[1]).unwrap(), b"bob");
    // 다시 가입해도 새 키라서 옛 암호문은 열리지 않는다.
    v.enroll(1);
    assert_eq!(v.open(1, &backup[0]), Err(Error::BadTag));
    assert_eq!(v.seal(9, b"x").err(), Some(Error::NoKey));
}
