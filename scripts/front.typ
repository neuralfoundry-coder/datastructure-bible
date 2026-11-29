#import "/theme/template.typ": *

#show: book.with(title: "데이터 구조 바이블", subtitle: "배열에서 벡터 색인까지, Rust로 구현하는 데이터 구조의 모든 것", author: "neuralfoundry-coder")

// 표지 — 배경은 figures/cover.svg (저자가 직접 작성한 오리지널 벡터 아트)
#page(header: none, footer: none, margin: 0pt, background: image("/figures/cover.svg", width: 100%, height: 100%))[
  #set par(first-line-indent: 0pt, justify: false)
  #place(top + left, dx: 16mm, dy: 22mm)[
    #text(9pt, fill: rgb("#7fe3cf"), tracking: 3pt, weight: "bold")[THE DATA STRUCTURE BIBLE]
    #v(2mm)
    #line(length: 30mm, stroke: 0.8pt + rgb("#7fe3cf"))
  ]
  #place(bottom + left, dx: 16mm, dy: -40mm)[
    #text(46pt, fill: white, weight: "bold", tracking: -1pt)[데이터 구조] \
    #v(-8mm)
    #text(46pt, fill: white, weight: "bold", tracking: -1pt)[바이블]
    #v(4mm)
    #text(12pt, fill: rgb("#d6e4ff"))[배열에서 벡터 색인까지, \ Rust로 구현하는 데이터 구조의 모든 것]
    #v(5mm)
    #text(8.5pt, fill: rgb("#9fbcf2"), tracking: 1pt)[ARRAYS · HASHING · TREES · HEAPS · LSM · CRDT · VECTOR INDEXES]
  ]
  #place(bottom + left, dx: 16mm, dy: -24mm)[#text(13pt, fill: white, weight: "semibold")[neuralfoundry-coder 지음]]
  #place(bottom + left, dx: 16mm, dy: -4.5mm)[#text(8pt, fill: rgb("#7fe3cf"), tracking: 2pt)[FIRST EDITION · 2026]]
  #place(bottom + right, dx: -16mm, dy: -4.5mm)[#text(7.5pt, fill: rgb("#9fbcf2"))[github.com/neuralfoundry-coder/datastructure-bible]]
]

// 판권면
#page(header: none, footer: none)[
  #set par(first-line-indent: 0pt)
  #v(1fr)
  #text(14pt, weight: "bold")[데이터 구조 바이블] \
  #text(9.5pt)[배열에서 벡터 색인까지, Rust로 구현하는 데이터 구조의 모든 것]
  #v(4mm)
  #line(length: 100%, stroke: 0.5pt + gray)
  #set text(9pt)
  #grid(columns: (28mm, 1fr), row-gutter: 6pt,
    [지은이], [neuralfoundry-coder #text(fill: gray.darken(20%))[· #link("https://www.yatavai.com/")[YATAV] CPO]],
    [초판 발행], [2026년],
    [소스·예제 코드], [#link("https://github.com/neuralfoundry-coder/datastructure-bible")[https://github.com/neuralfoundry-coder/datastructure-bible]],
    [오류 제보], [#link("https://github.com/neuralfoundry-coder/datastructure-bible/issues")[https://github.com/neuralfoundry-coder/datastructure-bible/issues]],
  )
  #v(3mm)
  #text(8.5pt, fill: gray.darken(30%))[*지은이 소개* — #link("https://www.yatavai.com/")[YATAV (yatavai.com)]의 CPO. AI 보안 솔루션 아키텍트로서 시스템을 설계하고, 최고제품관리책임자로서 그 시스템이 사람에게 닿는 방식을 고민한다. 좋은 제품은 결국 잘 고른 데이터 구조와, 그 구조를 믿을 수 있게 만드는 보안 위에 선다고 믿는다.]
  #v(2mm)
  #text(8.5pt, fill: gray.darken(30%))[이 책의 모든 Rust 예제는 위 저장소의 `code/crates/` 에 있으며 `cargo test` 로 검증되었다. 표지와 본문의 모든 도식은 저자가 직접 제작한 벡터 그래픽이다. 본문 서체: Pretendard (SIL Open Font License).]
  #line(length: 100%, stroke: 0.5pt + gray)
]

#include "parts/preface.typ"

#page(header: none, footer: none)[
  #outline(title: [차례], depth: 2, indent: auto)
]

#counter(page).update(1)
#context [#metadata(here().page()) <body-start>]
