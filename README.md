# 데이터 구조 바이블 (The Data Structure Bible)

> 배열에서 벡터 색인까지, Rust로 구현하는 데이터 구조의 모든 것

- 지은이: **neuralfoundry-coder** ([YATAV](https://www.yatavai.com/) CPO)
- 분량: 2,752쪽 (17부 80장 + 부록 A–E, Rust crate 80개)
- 조판: [Typst](https://typst.app), 본문 Pretendard
- 예제: `code/crates/` 아래 장별 Rust crate (`cargo test`로 검증)
- 자매편: [알고리즘 바이블](https://github.com/neuralfoundry-coder/algorithm-bible)

## 구성
기초(메모리 모델·분할상환·Rust), 선형 구조, 해시, 트리, 힙, 구간 질의 구조, 그래프와 집합, 문자열 색인, 공간 구조와 벡터 색인, 확률적 구조, 영속·함수형 구조와 CRDT, 동시성 구조, 저장소·데이터베이스 구조, 분산 구조, 현대와 미래, 기업 사례, 안전과 신뢰.

## 빌드
```sh
./scripts/check.sh        # 모든 Rust 예제 테스트 + PDF 빌드
./scripts/build-index.sh  # 찾아보기 포함 최종 빌드 → build/datastructure-bible.pdf
```

## 라이선스
본문과 도식 © 2026 neuralfoundry-coder. 예제 코드는 MIT 라이선스.
