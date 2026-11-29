#!/bin/zsh
# 장 하나만 미리 빌드: scripts/preview.sh parts/p03/ch18.typ → build/preview-ch18.pdf (쪽수 출력)
set -e
cd "${0:A:h}/.."
f=$1; n=${f:t:r}
mkdir -p .preview
cat > .preview/$n.typ <<EOT
#import "/theme/template.typ": *
#show: book.with(title: "데이터 구조 바이블")
#include "/$f"
EOT
typst compile --root . .preview/$n.typ build/preview-$n.pdf
python3 -c "import re;d=open('build/preview-$n.pdf','rb').read();print('$n 쪽수:',len(re.findall(rb'/Type\s*/Page[^s]',d)))"
