#import "/theme/template.typ": *
#counter(heading).update(0)
#set heading(numbering: "A.1")
#show table: set block(breakable: true)
#show figure: set block(breakable: true)
#set figure(numbering: (..n) => numbering("A.1", counter(heading).get().first(), ..n))
#show heading.where(level: 1): it => {
  pagebreak(weak: true, to: "odd")
  counter(figure.where(kind: image)).update(0)
  counter(figure.where(kind: table)).update(0)
  counter(figure.where(kind: raw)).update(0)
  context [#metadata((page: here().page(), num: counter(heading).display("A"))) <chap-start>]
  opener([APPENDIX], counter(heading).display("A"), if it.body.has("text") { it.body.text.replace(regex("^부록 [A-Z]: "), "") } else { it.body })
}
// 부록 A 치트시트, B Rust 컬렉션, C 용어집(찾아보기 원천), D 참고문헌, E 자료구조 선택 가이드
#include "appendix/a.typ"
#include "appendix/b.typ"
#include "appendix/c.typ"
#include "appendix/d.typ"
#include "appendix/e.typ"
