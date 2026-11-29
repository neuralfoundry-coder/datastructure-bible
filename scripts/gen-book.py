# toc.tsv → book.typ 본문 include 목록 생성 (표지·판권은 scripts/front.typ 에서)
import sys, os
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rows = [l.rstrip("\n").split("\t") for l in open(f"{root}/toc.tsv", encoding="utf-8") if l.strip()]
out = [open(f"{root}/scripts/front.typ", encoding="utf-8").read()]
for r in rows:
    if len(r) == 4:
        out.append(f'\n#part({r[0]}, [{r[2]}], [{r[3]}])')
    else:
        p, c = int(r[0]), r[1]
        path = f"parts/p{p:02d}/ch{int(c):02d}.typ"
        if os.path.exists(f"{root}/{path}"):
            out.append(f'#include "{path}"')
out.append('\n#include "parts/appendix.typ"\n#include "parts/index.typ"\n')
open(f"{root}/book.typ", "w", encoding="utf-8").write("\n".join(out))
