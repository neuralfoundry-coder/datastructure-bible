#!/bin/zsh
# 전체 빌드 + 찾아보기: PDF를 만들고, 용어 쪽수를 뽑아 data/index.json 을 갱신한 뒤 다시 빌드한다.
set -e
cd "${0:A:h}/.."
typst compile --root . book.typ build/datastructure-bible.pdf
uv run --quiet --with pymupdf python3 scripts/build-index.py "$PWD" build/datastructure-bible.pdf
typst compile --root . book.typ build/datastructure-bible.pdf
# 찾아보기 쪽수가 바뀌어도 본문 쪽수는 그대로(색인은 맨 뒤)
python3 -c "import re;d=open('build/datastructure-bible.pdf','rb').read();print('총 쪽수:',len(re.findall(rb'/Type\s*/Page[^s]',d)))"
