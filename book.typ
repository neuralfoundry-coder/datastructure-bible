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


#part(1, [기초], [데이터를 담는 그릇을 이해하는 언어])
#include "parts/p01/ch01.typ"
#include "parts/p01/ch02.typ"
#include "parts/p01/ch03.typ"
#include "parts/p01/ch04.typ"

#part(2, [선형 구조], [줄을 세우는 가장 기본적인 방법])
#include "parts/p02/ch05.typ"
#include "parts/p02/ch06.typ"
#include "parts/p02/ch07.typ"
#include "parts/p02/ch08.typ"
#include "parts/p02/ch09.typ"
#include "parts/p02/ch10.typ"

#part(3, [해시], [열쇠 하나로 바로 찾아가는 마법])
#include "parts/p03/ch11.typ"
#include "parts/p03/ch12.typ"
#include "parts/p03/ch13.typ"
#include "parts/p03/ch14.typ"
#include "parts/p03/ch15.typ"

#part(4, [트리], [계층으로 정리하는 데이터])
#include "parts/p04/ch16.typ"
#include "parts/p04/ch17.typ"
#include "parts/p04/ch18.typ"
#include "parts/p04/ch19.typ"
#include "parts/p04/ch20.typ"
#include "parts/p04/ch21.typ"
#include "parts/p04/ch22.typ"
#include "parts/p04/ch23.typ"

#part(5, [힙과 우선순위 큐], [가장 급한 것부터 꺼내기])
#include "parts/p05/ch24.typ"
#include "parts/p05/ch25.typ"
#include "parts/p05/ch26.typ"
#include "parts/p05/ch27.typ"

#part(6, [구간 질의 구조], [범위를 빠르게 묻고 고친다])
#include "parts/p06/ch28.typ"
#include "parts/p06/ch29.typ"
#include "parts/p06/ch30.typ"
#include "parts/p06/ch31.typ"

#part(7, [그래프와 집합 구조], [연결 관계를 담는 그릇])
#include "parts/p07/ch32.typ"
#include "parts/p07/ch33.typ"
#include "parts/p07/ch34.typ"
#include "parts/p07/ch35.typ"

#part(8, [문자열 구조], [텍스트를 빠르게 찾는 색인])
#include "parts/p08/ch36.typ"
#include "parts/p08/ch37.typ"
#include "parts/p08/ch38.typ"
#include "parts/p08/ch39.typ"
#include "parts/p08/ch40.typ"

#part(9, [공간 구조], [좌표와 지도를 담는 구조])
#include "parts/p09/ch41.typ"
#include "parts/p09/ch42.typ"
#include "parts/p09/ch43.typ"
#include "parts/p09/ch44.typ"
#include "parts/p09/ch45.typ"

#part(10, [확률적 구조], [조금 틀려도 되는 대신 아주 작다])
#include "parts/p10/ch46.typ"
#include "parts/p10/ch47.typ"
#include "parts/p10/ch48.typ"
#include "parts/p10/ch49.typ"

#part(11, [영속·함수형 구조], [과거를 지우지 않는 데이터])
#include "parts/p11/ch50.typ"
#include "parts/p11/ch51.typ"
#include "parts/p11/ch52.typ"
#include "parts/p11/ch53.typ"

#part(12, [동시성 구조], [여러 스레드가 함께 쓰는 그릇])
#include "parts/p12/ch54.typ"
#include "parts/p12/ch55.typ"
#include "parts/p12/ch56.typ"
#include "parts/p12/ch57.typ"

#part(13, [저장소와 데이터베이스 구조], [디스크와 SSD 위의 자료구조])
#include "parts/p13/ch58.typ"
#include "parts/p13/ch59.typ"
#include "parts/p13/ch60.typ"
#include "parts/p13/ch61.typ"
#include "parts/p13/ch62.typ"
#include "parts/p13/ch63.typ"

#part(14, [분산 구조], [여러 기계에 흩어진 데이터])
#include "parts/p14/ch64.typ"
#include "parts/p14/ch65.typ"
#include "parts/p14/ch66.typ"

#part(15, [현대와 미래], [데이터 구조의 최전선])
#include "parts/p15/ch67.typ"
#include "parts/p15/ch68.typ"
#include "parts/p15/ch69.typ"
#include "parts/p15/ch70.typ"
#include "parts/p15/ch71.typ"

#part(16, [기업 사례], [서비스 뒤의 데이터 구조 설계 이야기])
#include "parts/p16/ch72.typ"
#include "parts/p16/ch73.typ"
#include "parts/p16/ch74.typ"
#include "parts/p16/ch75.typ"
#include "parts/p16/ch76.typ"

#part(17, [안전과 신뢰], [무너지지 않는 자료구조])
#include "parts/p17/ch77.typ"
#include "parts/p17/ch78.typ"
#include "parts/p17/ch79.typ"
#include "parts/p17/ch80.typ"

#include "parts/appendix.typ"
#include "parts/index.typ"
