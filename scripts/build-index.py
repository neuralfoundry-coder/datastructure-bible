# 찾아보기 생성: 부록 C 용어집의 표제어를 PDF 본문에서 찾아 data/index.json 을 만든다.
# 사용: scripts/build-index.sh (PDF 빌드 → 색인 생성 → 재빌드)
import json, re, subprocess, sys, unicodedata
import pymupdf as fitz

ROOT = sys.argv[1]
PDF = sys.argv[2]

def q(sel):
    out = subprocess.run(["typst", "eval", f"query({sel}).map(it => it.value)",
                          "--in", f"{ROOT}/book.typ", "--root", ROOT],
                         capture_output=True, text=True, check=True).stdout
    return json.loads(out)

body_start = q("<body-start>")[0]
chaps = q("<chap-start>")  # [{page, num}]
src = open(f"{ROOT}/parts/appendix/c.typ", encoding="utf-8").read()
gloss = re.findall(r'\(\s*"([^"]+)",\s*"([^"]+)",\s*"?([0-9A-Za-z]+)"?,\s*"', src)

doc = fitz.open(PDF)
gl_start = next(c["page"] for c in chaps if c["num"] == "C")
gl_end = next(c["page"] for c in chaps if c["num"] == "D") - 1
idx_start = len(doc) + 1  # 찾아보기 자신은 제외(마지막 장 이후)

texts = {}
for i, page in enumerate(doc, start=1):
    if i < body_start or gl_start <= i <= gl_end:
        continue
    t = unicodedata.normalize("NFC", page.get_text())
    if "찾아보기" in t[:200] and i > gl_end and "한글 찾아보기" in t:
        break
    texts[i] = (re.sub(r"\s+", "", t), re.sub(r"\s+", " ", t))

def chap_range(num):
    for k, c in enumerate(chaps):
        if c["num"] == str(num):
            end = chaps[k + 1]["page"] - 1 if k + 1 < len(chaps) else 10**9
            return c["page"], end
    return None

def find(term, korean):
    hits = []
    if korean:
        key = re.sub(r"\s+", "", term)
        for p, (ns, _) in texts.items():
            if key in ns:
                hits.append(p)
    else:
        pat = re.compile(r"(?<![A-Za-z0-9])" + re.escape(term) + r"(?![A-Za-z0-9])",
                         0 if term.isupper() or any(ch.isdigit() for ch in term) else re.I)
        for p, (_, sp) in texts.items():
            if pat.search(sp):
                hits.append(p)
    return hits

def ranges(ps, bold_rng):
    out = []
    for p in sorted(set(ps)):
        if out and p == out[-1][1] + 1:
            out[-1][1] = p
        else:
            out.append([p, p])
    res = []
    for a, b in out:
        bold = bool(bold_rng and bold_rng[0] <= a <= bold_rng[1])
        res.append([a - body_start + 1, b - body_start + 1, a, bold])
    return res

def select(hits, ch):
    rng = chap_range(ch) if ch else None
    hits = sorted(set(hits))
    r = ranges(hits, rng)
    if len(r) <= 6:
        return r, False
    # 많으면: 주로 다루는 장 안의 구간 최대 3개 + 처음 등장하는 곳 2개
    bold = [x for x in r if x[3]][:3]
    rest = [x for x in r if not x[3]][:2 if bold else 5]
    return sorted(bold + rest), True

def initial(s):
    c = ord(s[0])
    if 0xAC00 <= c <= 0xD7A3:
        cho = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ"[(c - 0xAC00) // 588]
        return {"ㄲ": "ㄱ", "ㄸ": "ㄷ", "ㅃ": "ㅂ", "ㅆ": "ㅅ", "ㅉ": "ㅈ"}.get(cho, cho)
    if s[0].isalpha():
        return s[0].upper()
    return "#"

ko, en = {}, {}
missing = 0
for kterm, eterm, ch in gloss:
    hits = find(kterm, True)
    # 한글 표제어가 본문에 없으면 영문으로 찾아본다
    abbr = re.findall(r"\(([A-Za-z0-9\-/ ]+)\)", eterm)
    plain = re.sub(r"\s*\([^)]*\)", "", eterm).strip()
    ehits = []
    for t in [plain] + abbr:
        if len(t) >= 2:
            ehits += find(t, False)
    if not hits:
        hits = ehits
    if not hits:
        missing += 1
        continue
    pages, more = select(hits, ch)
    ko.setdefault(initial(kterm), []).append({"term": kterm, "sub": plain, "pages": pages, "more": more})
    if ehits:
        for t in abbr + [plain]:
            if len(t) < 2:
                continue
            ep, emore = select(ehits, ch)
            sub = kterm if t != plain else kterm
            name = t if t == plain else f"{t} ({plain})"
            en.setdefault(initial(t), []).append({"term": name, "sub": sub, "pages": ep, "more": emore})
            break

def groups(d, order):
    res = []
    for k in order:
        if k in d:
            seen, es = set(), []
            for e in sorted(d[k], key=lambda e: e["term"].lower()):
                if e["term"].lower() not in seen:
                    seen.add(e["term"].lower()); es.append(e)
            res.append({"head": k if k != "#" else "기호·숫자", "entries": es})
    return res

KO = list("ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ") + [chr(c) for c in range(65, 91)] + ["#"]
data = {"ko": groups(ko, KO), "en": groups(en, [chr(c) for c in range(65, 91)] + ["#"])}
json.dump(data, open(f"{ROOT}/data/index.json", "w", encoding="utf-8"), ensure_ascii=False, indent=0)
print("용어", len(gloss), "| 한글 항목", sum(len(g["entries"]) for g in data["ko"]),
      "| 영문 항목", sum(len(g["entries"]) for g in data["en"]), "| 본문에서 못 찾음", missing)
