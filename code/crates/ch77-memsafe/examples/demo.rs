use ch77_memsafe::arena::Arena;
use ch77_memsafe::cycle::{strong_tree_leaks, weak_tree_leaks};
use ch77_memsafe::fixedvec::FixedVec;
use ch77_memsafe::wire::{alloc_size, decode_u16_list, heartbeat_payload};

fn main() {
    let mut a = Arena::new();
    let old = a.insert("세션-A");
    a.remove(old);
    let new = a.insert("세션-B");
    println!("옛 핸들 {old:?} -> {:?}", a.get(old));
    println!("새 핸들 {new:?} -> {:?}", a.get(new));
    println!("이중 해제 시도 -> {:?}", a.remove(old));

    let mut msg = vec![1u8, 0xFF, 0xFF];
    msg.extend_from_slice(b"bird");
    msg.extend_from_slice(&[0u8; 16]);
    println!("하트비트(길이 65535 주장) -> {:?}", heartbeat_payload(&msg));
    msg[1] = 0;
    msg[2] = 4;
    let p = heartbeat_payload(&msg).map(|s| String::from_utf8_lossy(s));
    println!("하트비트(길이 4) -> {p:?}");

    let bomb = [0xFFu8, 0xFF, 0xFF, 0xFF, 0, 7];
    println!("개수 폭탄 -> {:?}", decode_u16_list(&bomb));
    println!("alloc_size(2^62, 8) -> {:?}", alloc_size(1 << 62, 8));

    let mut v: FixedVec<u32, 2> = FixedVec::new();
    let r: Vec<_> = (1..=3).map(|i| v.push(i)).collect();
    println!("용량 2에 세 번 push -> {r:?}");

    println!("강한 순환 트리(자식 3) 누수 노드: {}", strong_tree_leaks(3));
    println!("약한 부모 트리(자식 3) 누수 노드: {}", weak_tree_leaks(3));
}
