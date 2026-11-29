//! 78장: 알고리즘 복잡도 공격과 방어.
//! - siphash: 비밀 키 해시 SipHash-2-4
//! - table: 일을 세는 체이닝 해시 표 + 긴 체인을 트리로 바꾸는 방어
//! - collide: 약한 해시(31진 다항식)의 충돌 키 생성기
//! - bst: 정렬 입력에 퇴화하는 BST와 무작위 우선순위 트립
//! - bomb: 출력 상한과 압축비 상한을 가진 RLE 해제기
pub mod bomb;
pub mod bst;
pub mod collide;
pub mod siphash;
pub mod table;
