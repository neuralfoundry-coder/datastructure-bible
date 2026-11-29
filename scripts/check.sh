#!/bin/zsh
# 전체 검증: Rust 예제 테스트 → PDF 빌드 → 쪽수와 장별 도식 검사
set -e
cd "${0:A:h}/.."
[[ -d /Volumes/BuildSpace ]] || { echo "BuildSpace 미마운트: 중단"; exit 1; }
for c in code/crates/*(/); do ./scripts/ctest.sh ${c:t} >/dev/null || echo "실패: ${c:t}"; done
typst compile --root . book.typ build/datastructure-bible.pdf
python3 -c "import re;d=open('build/datastructure-bible.pdf','rb').read();print('총 쪽수:',len(re.findall(rb'/Type\s*/Page[^s]',d)))"
for f in parts/*/ch*.typ; do
  n=$(grep -cE '#figure|#code-file' "$f" || true)
  [[ $n -ge 1 ]] || echo "경고: $f 에 도식/예제 없음"
done
