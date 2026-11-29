//! 공격 입력과 방어를 나란히 재 본다(일의 양 + 벽시계 시간).
use ch78_algodos::bomb::{rle_decode, Limits};
use ch78_algodos::bst::Tree;
use ch78_algodos::collide::{colliding_keys, Poly31Build};
use ch78_algodos::siphash::SipBuild;
use ch78_algodos::table::ChainMap;
use std::hash::BuildHasher;
use std::time::Instant;

fn fill<S: BuildHasher>(
    label: &str,
    m: &mut ChainMap<String, (), S>,
    keys: &[String],
) {
    let t = Instant::now();
    for k in keys {
        m.insert(k.clone(), ());
    }
    println!(
        "  {label:<22} 비교 {:>10}  최장 체인 {:>5}  {:>7.2} ms",
        m.work(),
        m.max_chain(),
        t.elapsed().as_secs_f64() * 1e3
    );
}

fn main() {
    let keys = colliding_keys(13); // 8192개, Poly31 해시 모두 같음
    println!("[해시 플러딩] 충돌 키 {}개 삽입", keys.len());
    fill("약한 해시", &mut ChainMap::new(Poly31Build, None), &keys);
    fill(
        "약한 해시+트리 버킷",
        &mut ChainMap::new(Poly31Build, Some(8)),
        &keys,
    );
    fill(
        "SipHash(비밀 키)",
        &mut ChainMap::new(SipBuild::new(7, 9), None),
        &keys,
    );

    println!("[트리 퇴화] 정렬된 키 20000개 삽입 뒤 높이");
    for (name, mut t) in [("BST", Tree::bst()), ("트립", Tree::treap(2026))]
    {
        let s = Instant::now();
        for k in 0..20_000 {
            t.insert(k);
        }
        let ms = s.elapsed().as_secs_f64() * 1e3;
        println!("  {name:<5} 높이 {:>6}  {:>8.2} ms", t.height(), ms);
    }

    println!("[압축 폭탄] 3000바이트 입력");
    let bomb: Vec<u8> = (0..1000).flat_map(|_| [255, 255, b'A']).collect();
    let lim = Limits {
        max_output: 16 << 20,
        max_ratio: 1000,
    };
    println!("  선언된 출력 {} 바이트", 1000 * 65535);
    println!("  상한 16MiB, 비 1000 -> {:?}", rle_decode(&bomb, &lim));
}
