#import "/theme/template.typ": *
// 찾아보기 — data/index.json 은 scripts/build-index.py 가 PDF 본문을 훑어 만든다.
#let idx = json("/data/index.json")

#set heading(numbering: none)
#set page(header: context {
  let p = here().page()
  if p in query(<chap-start>).map(m => m.location().page()) or query(heading.where(body: [찾아보기])).first().location().page() == p { return }
  set text(7.8pt, fill: muted)
  if calc.even(p) [#text(weight: "bold", fill: accent)[데이터 구조 바이블] #h(1fr)] else [#h(1fr) #text(weight: "bold", fill: accent)[찾아보기]]
  v(-5pt); line(length: 100%, stroke: 0.4pt + hair)
})
= 찾아보기

#set par(first-line-indent: 0pt, justify: false)
#text(9pt, fill: muted)[
  주요 용어가 나오는 쪽을 모았다. *굵은 쪽 번호*는 그 용어를 본격적으로 정의하거나 다루는 장 안의 쪽이다. 용어가 아주 자주 나오면 대표적인 쪽만 싣고 "…"로 줄였다. 뜻풀이는 부록 C 용어집에 있다. PDF에서는 쪽 번호를 누르면 해당 쪽으로 이동한다.
]
#v(4mm)

#let pages(ps) = ps.map(p => {
  let t = if p.at(1) == p.at(0) { str(p.at(0)) } else { str(p.at(0)) + "–" + str(p.at(1)) }
  let t = link((page: p.at(2), x: 0pt, y: 0pt), t)
  if p.at(3) { text(weight: "bold", fill: accent, t) } else { t }
}).join(", ")

#let section(groups) = columns(2, gutter: 7mm, {
  set text(8.6pt)
  set par(leading: 0.55em, spacing: 0.45em, hanging-indent: 1em)
  for g in groups {
    block(above: 1.1em, below: 0.6em, sticky: true, {
      box(fill: accent, inset: (x: 6pt, y: 3pt), radius: 2pt, text(10pt, weight: "bold", fill: white, g.head))
      h(4pt)
      box(width: 1fr, baseline: -3pt, line(length: 100%, stroke: 0.5pt + hair))
    })
    for e in g.entries {
      par[#text(weight: "semibold", fill: ink, e.term)#if e.sub != "" [ #text(7.6pt, fill: muted, e.sub)] #h(4pt) #text(fill: rgb("#33475b"), pages(e.pages))#if e.more [, …]]
    }
  }
})

== 한글 찾아보기
#section(idx.ko)

#pagebreak(weak: true)
== 영문·약어 찾아보기
#section(idx.en)
