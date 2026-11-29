// 데이터 구조 바이블 — 조판 테마
#let accent = rgb("#1b3a6b")
#let accent2 = rgb("#14a38b")
#let soft = rgb("#eef2f9")

// 보충 장(56A 등)을 위한 장 표시 이름. none 이면 일반 번호.
#let chap-label = state("chap-label", none)
#let chap-num() = { let l = chap-label.get(); if l != none { l } else { str(counter(heading).get().first()) } }

#let body-font = ("Pretendard", "Apple SD Gothic Neo")
#let code-font = ("Menlo", "Apple SD Gothic Neo")

#let ink = rgb("#1c2733")
#let muted = rgb("#5b6b7b")
#let hair = rgb("#d5dde6")

// 표: 위·아래 굵은 선, 머리행 아래 강조선, 본문은 옅은 가로줄만 (세로줄 없음)
#let tbl-stroke = (x, y) => (
  top: if y == 0 { 1.1pt + accent } else if y == 1 { 0.7pt + accent } else { 0.4pt + hair },
  bottom: 0.9pt + accent.lighten(30%),
  left: none, right: none,
)
#let tbl-fill = (x, y) => if y == 0 { soft } else if calc.even(y) { rgb("#f9fbfd") }

// 장 첫머리: 작은 머리표(CHAPTER/APPENDIX), 큰 번호, 제목, 두 색 띠
#let opener(kicker, num, title) = block(above: 0pt, below: 16mm, width: 100%, {
  set par(first-line-indent: 0pt, justify: false)
  v(14mm)
  grid(columns: (auto, 1fr), column-gutter: 7mm, align: (left + bottom, left + bottom),
    stack(spacing: 3mm,
      text(8.5pt, fill: accent2, weight: "bold", tracking: 2.5pt, kicker),
      text(64pt, fill: accent, weight: "black", tracking: -2pt, top-edge: "cap-height", bottom-edge: "baseline", num)),
    box(inset: (bottom: 6pt), text(25pt, weight: "bold", fill: ink, hyphenate: false, title)),
  )
  v(1mm)
  stack(dir: ltr, rect(width: 22mm, height: 3pt, fill: accent2, stroke: none), rect(width: 100% - 22mm, height: 3pt, fill: hair, stroke: none))
})

#let book(title: "", subtitle: "", author: "", body) = {
  set document(title: title, author: author)
  set page(
    width: 182mm, height: 257mm,          // B5 (국내 기술서 표준 판형)
    margin: (inside: 25mm, outside: 19mm, top: 24mm, bottom: 23mm),
    header: context {
      let p = here().page()
      // 장 첫 쪽에는 머리말을 찍지 않는다
      let starts = query(<chap-start>).map(m => m.location().page())
      if p in starts { return }
      let hs = query(selector(heading.where(level: 1, outlined: true)).before(here())).filter(h => h.numbering != none)
      if hs.len() > 0 and p > 2 {
        set text(7.8pt, fill: muted, tracking: 0.2pt)
        let hd = hs.last()
        let lab = chap-label.at(hd.location())
        if lab == none {
          let n0 = counter(heading).at(hd.location()).first()
          lab = if type(hd.numbering) == str { numbering(hd.numbering, n0) } else { str(n0) }
        }
        if calc.even(p) [#text(weight: "bold", fill: accent)[#title] #h(1fr)]
        else [#h(1fr) #text(fill: accent, weight: "bold")[#lab] #h(6pt) #hd.body]
        v(-5pt); line(length: 100%, stroke: 0.4pt + hair)
      }
    },
    footer: context {
      let p = here().page()
      let n = counter(page).display()
      set text(8.5pt, fill: muted)
      let tag = box(inset: (x: 6pt, y: 3pt), radius: 2pt, fill: soft, text(weight: "bold", fill: accent, n))
      if calc.even(p) [#tag #h(1fr)] else [#h(1fr) #tag]
    },
  )
  set text(font: body-font, size: 10.3pt, lang: "ko", region: "KR", fill: ink)
  set par(justify: true, leading: 1.0em, first-line-indent: (amount: 1em, all: false), spacing: 1.35em)
  set list(indent: 0.6em, body-indent: 0.6em, marker: (text(fill: accent)[•], text(fill: accent)[‣], [–]))
  set enum(indent: 0.4em, body-indent: 0.6em)
  set strong(delta: 250)
  show strong: set text(fill: rgb("#12284a"))
  show link: set text(fill: rgb("#1a5fa0"))
  show raw: set text(font: code-font, size: 8.6pt)
  show raw.where(block: false): it => highlight(fill: rgb("#eef2f6"), top-edge: "ascender", bottom-edge: "descender", extent: 1pt, text(fill: rgb("#8a2b1f"), it))
  show math.equation: set text(font: ("New Computer Modern Math", "Pretendard", "Apple SD Gothic Neo"))
  set heading(numbering: "1.1")
  show heading.where(level: 1): it => {
    pagebreak(weak: true, to: "odd")
    counter(figure.where(kind: image)).update(0)
    counter(figure.where(kind: table)).update(0)
    counter(figure.where(kind: raw)).update(0)
    set par(first-line-indent: 0pt, justify: false)
    if it.numbering != none {
      context [#metadata((page: here().page(), num: chap-num())) <chap-start>]
      opener([CHAPTER], context chap-num(), it.body)
    } else {
      block(above: 18mm, below: 12mm, width: 100%, {
        text(25pt, weight: "bold", fill: ink, it.body)
        v(-1mm)
        stack(dir: ltr, rect(width: 22mm, height: 3pt, fill: accent2, stroke: none), rect(width: 100% - 22mm, height: 3pt, fill: hair, stroke: none))
      })
    }
  }
  show heading.where(level: 2): it => block(above: 2.1em, below: 1.0em, sticky: true, width: 100%, {
    set par(first-line-indent: 0pt, justify: false)
    if it.numbering != none {
      box(fill: accent, inset: (x: 5pt, y: 3pt), radius: 2pt, baseline: 3pt, text(10pt, fill: white, weight: "bold", counter(heading).display(it.numbering)))
      h(7pt)
    }
    text(14.5pt, weight: "bold", fill: accent, it.body)
    v(-7pt)
    line(length: 100%, stroke: 0.5pt + hair)
  })
  show heading.where(level: 3): it => block(above: 1.6em, below: 0.8em, sticky: true, {
    set par(first-line-indent: 0pt, justify: false)
    if it.numbering != none { text(11.5pt, weight: "bold", fill: accent2, counter(heading).display(it.numbering)); h(6pt) }
    text(11.5pt, weight: "bold", fill: ink, it.body)
  })
  show heading.where(level: 4): it => block(above: 1.3em, below: 0.6em, sticky: true, text(10.5pt, weight: "bold", fill: accent, it.body))
  show table: set block(breakable: false)
  set table(inset: (x: 6pt, y: 5.5pt))
  show table.cell.where(y: 0): set text(fill: accent, weight: "bold")
  show table: set text(9.4pt)
  show table: set par(justify: false, leading: 0.75em)
  show raw.where(block: true): it => block(
    fill: rgb("#f6f8fa"), stroke: (left: 2.5pt + accent, rest: 0.4pt + hair), inset: (x: 10pt, y: 9pt),
    radius: (right: 3pt), width: 100%, breakable: true, {
      set par(justify: false, leading: 0.62em)
      it
    })
  set figure(gap: 9pt, numbering: (..n) => context { chap-num() + "." + n.pos().map(str).join(".") })
  show figure: set block(above: 1.6em, below: 1.6em)
  show figure.caption: it => context {
    set text(8.8pt, fill: muted)
    set par(justify: false, first-line-indent: 0pt, leading: 0.7em)
    if it.numbering == none { box(width: 92%, align(left, it.body)) } else {
      box(width: 92%, align(left, [#text(weight: "bold", fill: accent)[#it.supplement #it.counter.display(it.numbering)] #h(4pt) #it.body]))
    }
  }
  // 차례
  show outline.entry.where(level: 1): it => {
    set text(10.5pt, weight: "bold", fill: accent)
    v(0.9em, weak: true)
    it
  }
  set outline.entry(fill: repeat(text(fill: hair)[.], gap: 2pt))
  body
}

#let part(n, name, blurb) = {
  pagebreak(to: "odd")
  set page(header: none, footer: none, fill: accent, background: {
    place(top + right, dx: -12mm, dy: 18mm, text(240pt, weight: "black", fill: white.transparentize(91%), str(n)))
    place(bottom + left, dx: 0mm, dy: 0mm, rect(width: 100%, height: 9mm, fill: accent2))
  })
  set par(first-line-indent: 0pt, justify: false)
  v(78mm)
  text(10pt, fill: rgb("#f7d774"), tracking: 4pt, weight: "bold")[PART #n]
  v(2mm)
  line(length: 24mm, stroke: 1.5pt + rgb("#f7d774"))
  v(6mm)
  text(34pt, fill: white, weight: "bold", name)
  v(8mm)
  block(width: 85%, text(12pt, fill: white.darken(8%), blurb))
}

#let callout(kind, color, icon, body) = block(above: 1.4em, below: 1.4em,
  width: 100%, fill: color.lighten(92%), stroke: (left: 3pt + color), radius: (right: 3pt),
  inset: (left: 12pt, right: 11pt, top: 10pt, bottom: 11pt), breakable: true, {
    set par(first-line-indent: 0pt)
    block(below: 0.75em, sticky: true, text(9pt, weight: "bold", fill: color, tracking: 0.3pt)[#icon #h(2pt) #kind])
    body
  })

#let definition(t, body) = callout("정의 — " + t, accent, "▣", body)
#let theorem(t, body) = callout("정리 — " + t, rgb("#6c3483"), "◆", body)
#let warning(body) = callout("주의", accent2, "▲", body)
#let history(body) = callout("역사 노트", rgb("#9a7d0a"), "✎", body)
#let lab(t, body) = callout("Rust 실습 — " + t, rgb("#1e8449"), "⚙", body)

#let objectives(..items) = block(fill: soft, inset: (x: 14pt, y: 12pt), radius: 4pt, width: 100%, stroke: 0.6pt + accent.lighten(60%), {
  set par(first-line-indent: 0pt, justify: false)
  text(9pt, weight: "bold", fill: accent, tracking: 1.5pt)[이 장에서 배우는 것]
  v(-2pt)
  line(length: 100%, stroke: 0.5pt + accent.lighten(50%))
  set par(spacing: 0.7em, leading: 0.8em)
  set list(marker: text(fill: accent2)[▸], spacing: 0.7em, tight: true)
  list(..items.pos())
})

#let repo = "https://github.com/neuralfoundry-coder/datastructure-bible"
#let code-file(path, lang: "rust") = {
  raw(read(path), lang: lang, block: true)
  v(-6pt)
  align(right, text(7.5pt, fill: gray.darken(20%))[↗ #link(repo + "/blob/main" + path)[#raw("github: " + path.trim("/", at: start))]])
}

#let exercises(..items) = [
  == 연습문제
  #enum(numbering: "1.", ..items.pos())
]

// 보충 장: #supplement-chapter("56A")[= 제목 ...본문...]
// 앞 장 번호를 유지한 채 "56A", "56A.1" 형식으로 번호를 매기고, 끝나면 카운터를 되돌린다.
#let supplement-chapter(label, base, body) = {
  chap-label.update(label)
  counter(heading).update(base - 1)
  {
    set heading(numbering: (..n) => {
      let v = n.pos()
      if v.len() == 1 { label } else { label + "." + v.slice(1).map(str).join(".") }
    })
    body
  }
  chap-label.update(none)
  counter(heading).update(base)
}

// 데이터 구조 바이블 추가 박스 ------------------------------------------
#let easy(body) = callout("쉽게 이해하기", rgb("#2e86c1"), "●", body)
#let case(t, body) = callout("기업 사례 — " + t, rgb("#6c3483"), "■", body)
#let paper(t, body) = callout("논문·연구 노트 — " + t, rgb("#7b5e00"), "¶", body)
#let security(body) = callout("안전·보안", rgb("#b03a2e"), "◈", body)
#let tip(body) = callout("코딩 테스트 팁", rgb("#117a65"), "✔", body)
// 코딩 테스트 문제: #problem("P1-01", "제목", "난이도", "출제 유형")[본문]
#let problem(id, title, level, tag, body) = block(above: 1.6em, below: 1.4em, width: 100%,
  stroke: 0.7pt + accent.lighten(40%), radius: 4pt, inset: 0pt, breakable: true, {
    block(width: 100%, fill: accent, inset: (x: 10pt, y: 6pt), radius: (top: 4pt), below: 0pt, {
      set par(first-line-indent: 0pt, justify: false)
      text(9pt, fill: white, weight: "bold")[#id #h(6pt) #title]
      h(1fr)
      text(8pt, fill: white.darken(10%))[#level · #tag]
    })
    block(inset: (x: 11pt, y: 10pt), width: 100%, { set par(first-line-indent: 0pt); body })
  })
