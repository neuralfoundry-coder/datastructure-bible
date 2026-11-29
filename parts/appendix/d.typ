#import "/theme/template.typ": *

= 부록 D: 참고문헌과 더 공부할 자료

이 부록은 책을 덮은 뒤 어디로 가야 하는지 알려 주는 지도다. 각 장 끝의 "더 읽을거리"가 그 장의 주제에 맞춘 좁은 목록이라면, 여기서는 데이터 구조 공부 전체에 걸쳐 오래 곁에 둘 교과서, 분야를 바꾼 논문, 최신 결과가 발표되는 학회, 무료 강의, 실전 설계를 배울 수 있는 기술 블로그를 모았다. 서지 정보는 출판사·학회 기록으로 확인한 것만 적었고, 판(edition)과 연도는 2026년 기준이다. 판 정보가 확실하지 않은 책은 판을 적지 않았다. 웹 주소는 바뀔 수 있으므로 사이트 이름으로 검색하면 된다.

== 교과서

=== 종합 교과서

#figure(
  table(
    columns: (auto, 1fr, auto),
    inset: 6pt, stroke: tbl-stroke, fill: tbl-fill,
    [*저자*], [*서명·출판*], [*수준*],
    [Cormen, Leiserson, Rivest, Stein], [_Introduction to Algorithms_, 4th ed., MIT Press, 2022. 흔히 CLRS라 부른다. 3부 "데이터 구조"와 5부 "고급 데이터 구조"(B-트리, 반 엠데 보아스 트리, 서로소 집합)], [학부–대학원],
    [Donald E. Knuth], [_The Art of Computer Programming_, Addison-Wesley. Vol. 1 기초 알고리즘(3판 1997: 리스트, 트리, 동적 메모리 할당), Vol. 3 정렬과 탐색(2판 1998: 탐색 트리, 해싱, 디지털 탐색)], [전문가],
    [Robert Sedgewick, Kevin Wayne], [_Algorithms_, 4th ed., Addison-Wesley, 2011. 좌편향 레드–블랙 트리, 해시, 트라이를 자바 코드와 그림으로 설명], [학부],
    [Michael T. Goodrich, Roberto Tamassia, Michael H. Goldwasser], [_Data Structures and Algorithms in Python_, Wiley, 2013. 같은 저자들의 자바·C++판도 있다], [학부],
    [Mark Allen Weiss], [_Data Structures and Algorithm Analysis in C++_, 4th ed., Pearson, 2014. 분할상환 분석과 스플레이·스큐 힙 설명이 좋다], [학부],
    [Ellis Horowitz, Sartaj Sahni, Susan Anderson-Freed], [_Fundamentals of Data Structures in C_, 2nd ed., Silicon Press, 2008. 국내 대학에서 오래 쓰인 고전], [학부],
    [Niklaus Wirth], [_Algorithms + Data Structures = Programs_, Prentice-Hall, 1976. 제목 자체가 하나의 선언이 된 책], [고전],
    [Steven S. Skiena], [_The Algorithm Design Manual_, 3rd ed., Springer, 2020. 후반부 카탈로그의 "데이터 구조" 절이 실무 참고서로 유용], [학부–실무],
    [Jeff Erickson], [_Algorithms_, 2019. 저자 웹사이트에서 무료 PDF로 공개. 분할상환·해싱 보조 노트도 공개], [학부–대학원],
  ),
  caption: [종합 교과서],
)

=== 데이터 구조 전문서

#figure(
  table(
    columns: (auto, 1fr, auto),
    inset: 6pt, stroke: tbl-stroke, fill: tbl-fill,
    [*저자*], [*서명·출판*], [*관련 부*],
    [Robert E. Tarjan], [_Data Structures and Network Algorithms_, SIAM, 1983. 서로소 집합, 힙, 탐색 트리, 링크–컷 트리를 짧고 깊게], [4·5·7],
    [Chris Okasaki], [_Purely Functional Data Structures_, Cambridge University Press, 1998. 게으른 평가와 분할상환, 뱅커스 큐], [11],
    [Dinesh P. Mehta, Sartaj Sahni (편)], [_Handbook of Data Structures and Applications_, Chapman & Hall/CRC, 2004; 2nd ed., 2018. 분야별 전문가가 쓴 장 모음. 거의 모든 구조의 참조점], [전체],
    [Peter Brass], [_Advanced Data Structures_, Cambridge University Press, 2008. 탐색 트리, 힙, 구간 구조, 문자열 구조의 이론과 C 코드], [4–8],
    [Gonzalo Navarro], [_Compact Data Structures: A Practical Approach_, Cambridge University Press, 2016. 랭크·셀렉트, 웨이블릿 트리, 간결 트리·그래프], [2·8],
    [Hanan Samet], [_Foundations of Multidimensional and Metric Data Structures_, Morgan Kaufmann, 2006. 쿼드트리·k-d·R-트리의 백과사전], [9],
    [Dan Gusfield], [_Algorithms on Strings, Trees, and Sequences_, Cambridge University Press, 1997. 접미사 트리의 고전], [8],
    [Veli Mäkinen, Djamal Belazzougui, Fabio Cunial, Alexandru I. Tomescu], [_Genome-Scale Algorithm Design_, Cambridge University Press, 2015. BWT·FM-인덱스와 유전체], [8],
    [Christopher D. Manning, Prabhakar Raghavan, Hinrich Schütze], [_Introduction to Information Retrieval_, Cambridge University Press, 2008. 역색인과 압축. 온라인 무료 공개], [8],
    [Michael Mitzenmacher, Eli Upfal], [_Probability and Computing_, 2nd ed., Cambridge University Press, 2017. 해싱, 블룸 필터, 균형 할당의 확률 분석], [3·10],
    [Graham Cormode, Ke Yi], [_Small Summaries for Big Data_, Cambridge University Press, 2020. 스케치와 요약 구조], [10],
    [Maurice Herlihy, Nir Shavit, Victor Luchangco, Michael Spear], [_The Art of Multiprocessor Programming_, 2nd ed., Morgan Kaufmann, 2020. 락·락프리 리스트·큐·해시·스킵 리스트와 선형화 가능성], [12],
    [Paul E. McKenney], [_Is Parallel Programming Hard, And, If So, What Can You Do About It?_ 저자가 웹에 무료 공개하며 갱신. RCU의 원전], [12],
  ),
  caption: [데이터 구조 전문서],
)

=== 시스템·데이터베이스

#figure(
  table(
    columns: (auto, 1fr, auto),
    inset: 6pt, stroke: tbl-stroke, fill: tbl-fill,
    [*저자*], [*서명·출판*], [*관련 부*],
    [Martin Kleppmann], [_Designing Data-Intensive Applications_, O'Reilly, 2017. 저장 엔진(해시 색인, SSTable, LSM, B-트리), 복제와 분할], [13·14],
    [Alex Petrov], [_Database Internals_, O'Reilly, 2019. B-트리 변형, LSM, 분산 합의를 구현 수준에서], [13·14],
    [Hector Garcia-Molina, Jeffrey D. Ullman, Jennifer Widom], [_Database Systems: The Complete Book_, 2nd ed., Pearson, 2008], [13],
    [Raghu Ramakrishnan, Johannes Gehrke], [_Database Management Systems_, 3rd ed., McGraw-Hill, 2003], [13],
    [Goetz Graefe], [_Modern B-Tree Techniques_, Foundations and Trends in Databases, 2011. B-트리 실무 기법의 총정리], [13],
    [Remzi H. Arpaci-Dusseau, Andrea C. Arpaci-Dusseau], [_Operating Systems: Three Easy Pieces_. 무료 온라인 교재. 파일 시스템과 아이노드, 로그 구조 파일 시스템], [13],
    [Randal E. Bryant, David R. O'Hallaron], [_Computer Systems: A Programmer's Perspective_, 3rd ed., Pearson, 2015. 메모리 계층과 캐시, 동적 메모리 할당], [1],
  ),
  caption: [시스템·데이터베이스 교과서],
)

=== Rust

#figure(
  table(
    columns: (auto, 1fr),
    inset: 6pt, stroke: tbl-stroke, fill: tbl-fill,
    [*저자*], [*서명·출판*],
    [Steve Klabnik, Carol Nichols], [_The Rust Programming Language_. 공식 무료 온라인 책("The Book"). No Starch Press에서 종이책 출간],
    [Jim Blandy, Jason Orendorff, Leonora F. S. Tindall], [_Programming Rust_, 2nd ed., O'Reilly, 2021],
    [Mara Bos], [_Rust Atomics and Locks_, O'Reilly, 2023. 원자 연산과 메모리 순서, 락·채널을 직접 구현],
    [Jon Gjengset], [_Rust for Rustaceans_, No Starch Press, 2021. `unsafe`, 변성, API 설계],
    [Rust 프로젝트], [_The Rustonomicon_. `unsafe` Rust 공식 안내서. "Implementing Vec", "Implementing Arc and Mutex" 장],
    [Aria Beingessner(Gankra)], [_Learning Rust With Entirely Too Many Linked Lists_. 온라인 무료],
  ),
  caption: [Rust 참고서],
)

=== 국내 교재

#figure(
  table(
    columns: (auto, 1fr),
    inset: 6pt, stroke: tbl-stroke, fill: tbl-fill,
    [*저자*], [*서명·출판*],
    [천인국, 공용해, 하상호], [『C언어로 쉽게 풀어쓴 자료구조』, 생능출판. 여러 차례 개정된 국내 대표 학부 교재],
    [윤성우], [『윤성우의 열혈 자료구조』, 오렌지미디어, 2012. 독학용 입문서],
    [번역서], [CLRS 『Introduction to Algorithms』, 크누스 『The Art of Computer Programming』, Kleppmann 『데이터 중심 애플리케이션 설계』(위키북스) 등 주요 원서의 한국어판이 나와 있다],
  ),
  caption: [국내 교재],
)

#easy[
  어떤 책부터 읽을지 고민된다면 이렇게 고르면 된다. 처음이라면 국내 입문 교재 한 권이나 Sedgewick, 학부 수준을 탄탄히 하려면 CLRS의 데이터 구조 부분, 실무 시스템이 궁금하다면 Kleppmann과 Petrov, 이론의 깊이가 필요하다면 Tarjan과 Okasaki, 그리고 무엇이든 찾아봐야 할 때는 Mehta–Sahni 핸드북이다. Knuth는 한 번에 읽는 책이 아니라, 평생 한 절씩 꺼내 보는 사전이다.
]

== 핵심 논문 연표

아래 연표는 각 부의 중심 구조를 처음 제안하거나 결정적으로 바꾼 논문이다. 괄호 안 숫자는 이 책에서 다룬 장이다. 학회 이름은 약어로 적었고, 약어 풀이는 다음 절의 학회 표에 있다. 저널판과 학회판이 모두 있으면 널리 인용되는 쪽을 적었다.

=== 1950–1970년대: 기초가 놓이다

#figure(
  table(
    columns: (auto, 1.4fr, 1.6fr, auto),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*연도*], [*저자*], [*제목·출처*], [*장*],
    [1960], [E. Fredkin], [Trie Memory. _CACM_ 3(9)], [36],
    [1962], [G. M. Adelson-Velsky, E. M. Landis], [An algorithm for the organization of information. _Doklady Akademii Nauk SSSR_ (AVL 트리)], [18],
    [1964], [J. W. J. Williams], [Algorithm 232: Heapsort. _CACM_ 7(6)], [24],
    [1964], [R. W. Floyd], [Algorithm 245: Treesort 3. _CACM_ 7(12) (선형 시간 힙 만들기)], [24],
    [1964], [B. A. Galler, M. J. Fischer], [An improved equivalence algorithm. _CACM_ 7(5) (서로소 집합 숲)], [33],
    [1966], [G. M. Morton], [A computer oriented geodetic data base and a new technique in file sequencing. IBM 기술 보고서 (Z-순서)], [44],
    [1968], [D. R. Morrison], [PATRICIA—Practical Algorithm To Retrieve Information Coded in Alphanumeric. _JACM_ 15(4)], [36],
    [1970], [B. H. Bloom], [Space/time trade-offs in hash coding with allowable errors. _CACM_ 13(7)], [46],
    [1972], [R. Bayer, E. McCreight], [Organization and maintenance of large ordered indexes. _Acta Informatica_ 1 (B-트리)], [21],
    [1973], [P. Weiner], [Linear pattern matching algorithms. _SWAT_ (접미사 트리)], [37],
    [1974], [R. A. Finkel, J. L. Bentley], [Quad trees: a data structure for retrieval on composite keys. _Acta Informatica_ 4], [42],
    [1975], [J. L. Bentley], [Multidimensional binary search trees used for associative searching. _CACM_ 18(9) (k-d 트리)], [41],
    [1975], [R. E. Tarjan], [Efficiency of a good but not linear set union algorithm. _JACM_ 22(2)], [33],
    [1975], [P. van Emde Boas], [Preserving order in a forest in less than logarithmic time. _FOCS_], [27],
    [1978], [L. J. Guibas, R. Sedgewick], [A dichromatic framework for balanced trees. _FOCS_ (레드–블랙 트리)], [19],
    [1978], [J. Vuillemin], [A data structure for manipulating priority queues. _CACM_ 21(4) (이항 힙)], [26],
    [1978], [L. Lamport], [Time, clocks, and the ordering of events in a distributed system. _CACM_ 21(7)], [65],
    [1979], [J. L. Carter, M. N. Wegman], [Universal classes of hash functions. _JCSS_ 18(2)], [11],
    [1979], [D. Comer], [The ubiquitous B-tree. _ACM Computing Surveys_ 11(2)], [21],
  ),
  caption: [1950–1970년대 논문],
)

=== 1980년대: 분할상환과 자기 조정

#figure(
  table(
    columns: (auto, 1.4fr, 1.6fr, auto),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*연도*], [*저자*], [*제목·출처*], [*장*],
    [1981], [P. L. Lehman, S. B. Yao], [Efficient locking for concurrent operations on B-trees. _ACM TODS_ 6(4) (B-링크 트리)], [59],
    [1983], [D. D. Sleator, R. E. Tarjan], [A data structure for dynamic trees. _JCSS_ 26(3) (링크–컷 트리)], [34],
    [1984], [M. L. Fredman, J. Komlós, E. Szemerédi], [Storing a sparse table with O(1) worst case access time. _JACM_ 31(3) (FKS 완전 해싱)], [14],
    [1984], [A. Guttman], [R-trees: a dynamic index structure for spatial searching. _SIGMOD_], [43],
    [1985], [D. D. Sleator, R. E. Tarjan], [Self-adjusting binary search trees. _JACM_ 32(3) (스플레이 트리)], [20],
    [1985], [R. E. Tarjan], [Amortized computational complexity. _SIAM J. Algebraic Discrete Methods_ 6(2)], [3],
    [1986], [M. L. Fredman, R. Sedgewick, D. D. Sleator, R. E. Tarjan], [The pairing heap: a new form of self-adjusting heap. _Algorithmica_ 1], [25],
    [1986], [P. Celis], [Robin Hood Hashing. 박사 학위 논문, University of Waterloo], [13],
    [1986], [R. K. Treiber], [Systems programming: coping with parallelism. IBM 기술 보고서 RJ 5118 (락프리 스택)], [55],
    [1987], [M. L. Fredman, R. E. Tarjan], [Fibonacci heaps and their uses in improved network optimization algorithms. _JACM_ 34(3)], [26],
    [1987], [R. C. Merkle], [A digital signature based on a conventional encryption function. _CRYPTO_ (머클 트리)], [53],
    [1987], [G. Varghese, T. Lauck], [Hashed and hierarchical timing wheels. _SOSP_], [27],
    [1988], [R. Brown], [Calendar queues: a fast O(1) priority queue implementation. _CACM_ 31(10)], [27],
    [1989], [J. R. Driscoll, N. Sarnak, D. D. Sleator, R. E. Tarjan], [Making data structures persistent. _JCSS_ 38(1)], [50],
    [1989], [C. R. Aragon, R. Seidel], [Randomized search trees. _FOCS_ (트립. 저널판 _Algorithmica_ 1996)], [20],
    [1989], [J. Aoe], [An efficient digital search algorithm by using a double-array structure. _IEEE TSE_ 15(9)], [36],
  ),
  caption: [1980년대 논문],
)

=== 1990년대: 무작위화, 문자열, 디스크

#figure(
  table(
    columns: (auto, 1.4fr, 1.6fr, auto),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*연도*], [*저자*], [*제목·출처*], [*장*],
    [1990], [W. Pugh], [Skip lists: a probabilistic alternative to balanced trees. _CACM_ 33(6)], [22],
    [1990], [N. Beckmann, H.-P. Kriegel, R. Schneider, B. Seeger], [The R\*-tree: an efficient and robust access method for points and rectangles. _SIGMOD_], [43],
    [1990], [M. Herlihy, J. Wing], [Linearizability: a correctness condition for concurrent objects. _ACM TOPLAS_ 12(3)], [12부],
    [1993], [U. Manber, G. Myers], [Suffix arrays: a new method for on-line string searches. _SIAM J. Computing_ 22(5)], [37],
    [1994], [M. Burrows, D. J. Wheeler], [A block-sorting lossless data compression algorithm. DEC SRC 연구 보고서 124], [38],
    [1994], [P. M. Fenwick], [A new data structure for cumulative frequency tables. _Software: Practice and Experience_ 24(3)], [30],
    [1995], [E. Ukkonen], [On-line construction of suffix trees. _Algorithmica_ 14(3)], [37],
    [1996], [P. O'Neil, E. Cheng, D. Gawlick, E. O'Neil], [The log-structured merge-tree (LSM-tree). _Acta Informatica_ 33(4)], [60],
    [1996], [M. M. Michael, M. L. Scott], [Simple, fast, and practical non-blocking and blocking concurrent queue algorithms. _PODC_], [55],
    [1996], [O. Goldreich, R. Ostrovsky], [Software protection and simulation on oblivious RAMs. _JACM_ 43(3)], [80],
    [1997], [D. Karger 외], [Consistent hashing and random trees. _STOC_], [64],
    [1997], [A. Z. Broder], [On the resemblance and containment of documents. _Compression and Complexity of Sequences_ (MinHash)], [49],
    [1998], [P. E. McKenney, J. D. Slingwine], [Read-copy update: using execution history to solve concurrency problems. _PDCS_], [56],
    [1999], [M. Frigo, C. E. Leiserson, H. Prokop, S. Ramachandran], [Cache-oblivious algorithms. _FOCS_], [67],
  ),
  caption: [1990년대 논문],
)

=== 2000년대: 압축 색인, 대규모 시스템, 락프리

#figure(
  table(
    columns: (auto, 1.4fr, 1.6fr, auto),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*연도*], [*저자*], [*제목·출처*], [*장*],
    [2000], [P. Ferragina, G. Manzini], [Opportunistic data structures with applications. _FOCS_ (FM-인덱스)], [38],
    [2000], [M. A. Bender, E. D. Demaine, M. Farach-Colton], [Cache-oblivious B-trees. _FOCS_], [67],
    [2001], [R. Pagh, F. F. Rodler], [Cuckoo hashing. _ESA_ (저널판 _J. Algorithms_ 2004)], [14],
    [2001], [I. Stoica 외], [Chord: a scalable peer-to-peer lookup service for internet applications. _SIGCOMM_], [64],
    [2001], [J. Holm, K. de Lichtenberg, M. Thorup], [Poly-logarithmic deterministic fully-dynamic algorithms for connectivity... _JACM_ 48(4)], [34],
    [2001], [T. Kasai, G. Lee, H. Arimura, S. Arikawa, K. Park], [Linear-time longest-common-prefix computation in suffix arrays and its applications. _CPM_ (공저자 박근수는 서울대)], [37],
    [2001], [P. Bagwell], [Ideal hash trees. EPFL 기술 보고서 (HAMT)], [51],
    [2002], [P. Maymounkov, D. Mazières], [Kademlia: a peer-to-peer information system based on the XOR metric. _IPTPS_], [64],
    [2003], [R. Grossi, A. Gupta, J. S. Vitter], [High-order entropy-compressed text indexes. _SODA_ (웨이블릿 트리)], [38],
    [2003], [S. A. Crosby, D. S. Wallach], [Denial of service via algorithmic complexity attacks. _USENIX Security_], [78],
    [2004], [M. M. Michael], [Hazard pointers: safe memory reclamation for lock-free objects. _IEEE TPDS_ 15(6)], [55·56],
    [2004], [K. Fraser], [Practical lock-freedom. 박사 학위 논문, University of Cambridge (에포크 기반 회수)], [56],
    [2005], [G. Cormode, S. Muthukrishnan], [An improved data stream summary: the count-min sketch and its applications. _J. Algorithms_ 55(1)], [48],
    [2005], [D. Chase, Y. Lev], [Dynamic circular work-stealing deque. _SPAA_], [57],
    [2005], [M. Stonebraker 외], [C-Store: a column-oriented DBMS. _VLDB_], [61],
    [2006], [O. Shalev, N. Shavit], [Split-ordered lists: lock-free extensible hash tables. _JACM_ 53(3)], [57],
    [2006], [R. Hinze, R. Paterson], [Finger trees: a simple general-purpose data structure. _J. Functional Programming_ 16(2)], [51],
    [2006], [F. Chang 외], [Bigtable: a distributed storage system for structured data. _OSDI_], [60·66·72],
    [2007], [G. DeCandia 외], [Dynamo: Amazon's highly available key-value store. _SOSP_], [66·73],
    [2007], [P. Flajolet, É. Fusy, O. Gandouet, F. Meunier], [HyperLogLog: the analysis of a near-optimal cardinality estimation algorithm. _AofA_], [49],
    [2008], [M. Herlihy, N. Shavit, M. Tzafrir], [Hopscotch hashing. _DISC_], [14],
    [2009], [G. Nong, S. Zhang, W. H. Chan], [Linear suffix array construction by almost pure induced-sorting. _DCC_ (SA-IS)], [37],
  ),
  caption: [2000년대 논문],
)

=== 2010년대: 클라우드, 협업, 학습

#figure(
  table(
    columns: (auto, 1.4fr, 1.6fr, auto),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*연도*], [*저자*], [*제목·출처*], [*장*],
    [2010], [S. Melnik 외], [Dremel: interactive analysis of web-scale datasets. _VLDB_], [61],
    [2011], [M. Shapiro, N. Preguiça, C. Baquero, M. Zawirski], [Conflict-free replicated data types. _SSS_], [52],
    [2011], [H.-G. Roh, M. Jeon, J.-S. Kim, J. Lee], [Replicated abstract data types: building blocks for collaborative applications. _J. Parallel and Distributed Computing_ 71(3) (RGA. KAIST 연구진)], [52],
    [2011], [H. Jégou, M. Douze, C. Schmid], [Product quantization for nearest neighbor search. _IEEE TPAMI_ 33(1)], [45],
    [2012], [J. C. Corbett 외], [Spanner: Google's globally-distributed database. _OSDI_], [66·72],
    [2012], [M. A. Bender 외], [Don't thrash: how to cache your hash on flash. _VLDB_ (쿼션트 필터)], [47],
    [2012], [J.-P. Aumasson, D. J. Bernstein], [SipHash: a fast short-input PRF. _INDOCRYPT_], [11·78],
    [2013], [N. Bronson 외], [TAO: Facebook's distributed data store for the social graph. _USENIX ATC_], [35·73],
    [2013], [J. Levandoski, D. Lomet, S. Sengupta], [The Bw-tree: a B-tree for new hardware platforms. _ICDE_], [59],
    [2013], [E. Stefanov 외], [Path ORAM: an extremely simple oblivious RAM protocol. _CCS_], [80],
    [2013], [B. Laurie, A. Langley, E. Kasper], [Certificate Transparency. RFC 6962], [53],
    [2013], [O. Rodeh, J. Bacik, C. Mason], [BTRFS: the Linux B-tree filesystem. _ACM TOS_ 9(3)], [63],
    [2014], [B. Fan, D. G. Andersen, M. Kaminsky, M. D. Mitzenmacher], [Cuckoo filter: practically better than Bloom. _CoNEXT_], [47],
    [2015], [T. Pelkonen 외], [Gorilla: a fast, scalable, in-memory time series database. _VLDB_], [62],
    [2015], [D. J. Bernstein 외], [SPHINCS: practical stateless hash-based signatures. _EUROCRYPT_], [70],
    [2018], [T. Kraska, A. Beutel, E. H. Chi, J. Dean, N. Polyzotis], [The case for learned index structures. _SIGMOD_], [68],
    [2018], [R. Jung, J.-H. Jourdan, R. Krebbers, D. Dreyer], [RustBelt: securing the foundations of the Rust programming language. _POPL_], [77],
    [2018], [M. Mitzenmacher], [A model for learned Bloom filters and optimizing by sandwiching. _NeurIPS_], [68],
    [2020], [Y. A. Malkov, D. A. Yashunin], [Efficient and robust approximate nearest neighbor search using hierarchical navigable small world graphs. _IEEE TPAMI_ 42(4) (arXiv 2016)], [45],
  ),
  caption: [2010년대 논문],
)

=== 2020년대: 하드웨어, AI, 그리고 오래된 질문의 새 답

#figure(
  table(
    columns: (auto, 1.4fr, 1.6fr, auto),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*연도*], [*저자*], [*제목·출처*], [*장*],
    [2020], [J. Ding 외], [ALEX: an updatable adaptive learned index. _SIGMOD_], [68],
    [2020], [P. Ferragina, G. Vinciguerra], [The PGM-index: a fully-dynamic compressed learned index with provable worst-case bounds. _PVLDB_ 13(8)], [68],
    [2020], [T. M. Graf, D. Lemire], [Xor filters: faster and smaller than Bloom and cuckoo filters. _ACM J. Experimental Algorithmics_ 25], [47],
    [2020], [R. Jung, H.-H. Dang, J. Kang, D. Dreyer], [Stacked Borrows: an aliasing model for Rust. _POPL_], [77·79],
    [2021], [P. C. Dillinger, S. Walzer], [Ribbon filter: practically smaller than Bloom and Xor. arXiv 프리프린트], [47],
    [2023], [W. Kwon 외], [Efficient memory management for large language model serving with PagedAttention. _SOSP_], [71],
    [2024], [M. Farach-Colton, A. Krapivin, W. Kuszmaul], [Optimal bounds for open addressing without reordering. _FOCS_], [13],
    [2025], [N. Villani 외], [Tree Borrows. _PLDI_], [79],
  ),
  caption: [2020년대 논문],
)

#paper("연표를 읽는 법")[
  연표를 세로로 읽으면 하드웨어의 역사가 보인다. 1970년대의 B-트리와 1990년대의 LSM 트리는 디스크 탐색 시간에 대한 답이었고, 2000년대의 캐시 무시 구조와 2010년대의 SwissTable·Bw-트리는 깊어진 캐시 계층과 다중 코어에 대한 답이었다. 2020년대의 학습형 색인과 페이지드 어텐션은 GPU와 대형 모델이라는 새 하드웨어·작업 부하에 대한 답이다. 가로로 읽으면 같은 아이디어가 형태를 바꿔 되돌아오는 모습이 보인다. 1960년대 운영체제의 페이징이 2023년 LLM 서빙의 KV 캐시 관리로 돌아왔고(71장), 1970년대 블룸 필터가 LSM 트리의 핵심 부품이 되었다(60장).
]

== 학회와 저널

데이터 구조의 새 결과는 이론 학회, 데이터베이스·시스템 학회, 프로그래밍 언어 학회에 고르게 흩어져 발표된다. 논문 대부분은 저자 웹페이지나 arXiv에서 무료로 읽을 수 있다. dblp(dblp.org)에서 저자나 학회 이름으로 찾으면 빠르다.

#figure(
  table(
    columns: (auto, 1.6fr, 1.4fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*약어*], [*이름*], [*데이터 구조 관련 주제*],
    [STOC], [ACM Symposium on Theory of Computing], [하한, 동적 구조, 해싱 이론],
    [FOCS], [IEEE Symposium on Foundations of Computer Science], [같음],
    [SODA], [ACM-SIAM Symposium on Discrete Algorithms], [알고리즘·데이터 구조 이론의 중심],
    [ICALP], [International Colloquium on Automata, Languages and Programming], [이론 전반],
    [ESA], [European Symposium on Algorithms], [이론과 실험 트랙],
    [SWAT / WADS], [Scandinavian Symposium and Workshops on Algorithm Theory / Algorithms and Data Structures Symposium], [데이터 구조 전문 학회],
    [ALENEX / SEA], [Algorithm Engineering and Experiments / Symposium on Experimental Algorithms], [실측 중심 알고리즘 공학],
    [CPM / SPIRE / DCC], [Combinatorial Pattern Matching / String Processing and Information Retrieval / Data Compression Conference], [문자열 색인, 압축 구조],
    [SIGMOD / VLDB / ICDE], [데이터베이스 3대 학회], [색인, 저장 엔진, 학습형 색인],
    [CIDR], [Conference on Innovative Data Systems Research], [새 아이디어 위주],
    [OSDI / SOSP / EuroSys / USENIX ATC], [운영체제·시스템 학회], [대규모 저장소, 캐시, 기업 시스템],
    [FAST], [USENIX Conference on File and Storage Technologies], [파일 시스템, SSD, LSM],
    [PODC / DISC], [분산 컴퓨팅 이론], [동시성 구조, 합의, 정확성 조건],
    [SPAA / PPoPP], [병렬 알고리즘·병렬 프로그래밍], [락프리 구조, 작업 훔치기],
    [POPL / PLDI / OOPSLA], [프로그래밍 언어 학회], [함수형 구조, Rust 형식 의미론, 검증],
    [SIGIR], [정보 검색], [역색인, 압축],
    [NeurIPS / ICML], [기계 학습], [학습형 구조, 벡터 검색],
    [CCS / USENIX Security / S&P], [보안 학회], [복잡도 공격, ORAM, 인증 구조],
  ),
  caption: [주요 학회],
)

#figure(
  table(
    columns: (auto, 1fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*저널*], [*성격*],
    [_Journal of the ACM_ (JACM)], [이론 전반의 최고 권위지],
    [_SIAM Journal on Computing_ (SICOMP)], [알고리즘 이론],
    [_ACM Transactions on Algorithms_ (TALG)], [알고리즘·데이터 구조],
    [_Algorithmica_], [알고리즘 이론과 응용],
    [_ACM Journal of Experimental Algorithmics_ (JEA)], [실험 알고리즘],
    [_ACM Transactions on Database Systems_ (TODS), _The VLDB Journal_], [데이터베이스],
    [_ACM Transactions on Storage_ (TOS)], [저장 시스템],
    [_Communications of the ACM_ (CACM)], [고전 논문의 상당수가 실린 학회지. 지금은 개관 기사 위주],
    [정보과학회논문지, _Journal of KIISE_], [한국정보과학회의 학술지. 국내 연구를 찾을 때],
  ),
  caption: [주요 저널],
)

== 강의

#figure(
  table(
    columns: (auto, 1.4fr, 1.4fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*강의*], [*기관·강사*], [*내용과 공개 형태*],
    [6.006 Introduction to Algorithms], [MIT], [학부 기초 자료구조·알고리즘. MIT OpenCourseWare에 영상과 노트 공개],
    [6.046 Design and Analysis of Algorithms], [MIT], [분할상환, 반 엠데 보아스, 해싱 심화. OCW 공개],
    [6.851 Advanced Data Structures], [MIT, Erik Demaine], [영속성, 기하 구조, 동적 최적성, 메모리 계층, 해싱, 정수 구조, 간결 구조, 동적 그래프. 영상과 필기 노트 공개. 이 책 4–9·15부의 이론적 짝],
    [CS166 Data Structures], [Stanford, Keith Schwarz 외], [RMQ, 접미사 구조, 분할상환, 해싱, 스플레이·피보나치 힙. 강의 슬라이드 공개],
    [15-445/645 Database Systems], [CMU, Andy Pavlo 외], [버퍼 풀, 해시·B+트리 색인, 동시성 제어. 영상 공개. 13부의 짝],
    [15-721 Advanced Database Systems], [CMU], [칼럼 저장, 압축, 인메모리 색인],
    [CS165 Data Systems], [Harvard, Stratos Idreos], [데이터 시스템 설계 공간, 적응형 색인],
    [Algorithms, Part I·II], [Princeton, Sedgewick·Wayne (Coursera)], [Sedgewick 교과서 기반 입문 강의],
    [6.172 Performance Engineering of Software Systems], [MIT], [캐시, 병렬성, 성능 측정],
    [6.824(현 6.5840) Distributed Systems], [MIT], [복제, 합의, 분산 저장. 14부의 짝],
    [KOCW 자료구조·알고리즘 강의], [국내 여러 대학], [한국어 무료 강의. KOCW(kocw.net)에서 "자료구조"로 검색],
  ),
  caption: [공개 강의],
)

== 기업 기술 블로그와 공식 문서

기업 사례를 직접 찾아 읽을 수 있는 곳이다. 이 책의 기업 사례 상자는 대부분 이 출처에 근거했다. 글이 옮겨지거나 사라질 수 있으므로 블로그 이름과 제목으로 검색한다.

#figure(
  table(
    columns: (auto, 1.4fr, 1.4fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*출처*], [*읽을 만한 주제*], [*관련 장*],
    [Abseil 블로그·문서(구글)], [Swiss Tables 설계 노트, `flat_hash_map`], [14],
    [Google Research 블로그, Google Cloud 블로그], [S2 지오메트리, Bigtable·Spanner], [44·72],
    [Engineering at Meta], [F14 해시 테이블(2019), TAO, RocksDB], [14·35·73],
    [RocksDB 블로그·위키], [리본 필터, 컴팩션, 블록 캐시], [47·60],
    [AWS·Amazon Science, All Things Distributed(Werner Vogels)], [Dynamo, DynamoDB], [66·73],
    [Netflix TechBlog], [EVCache, 분산 캐시], [73],
    [Uber Engineering], [H3 육각 격자 색인], [44],
    [Cloudflare 블로그], [해시 테이블 성능, 블룸 필터, 대규모 로그], [15·46],
    [Discord 블로그], [Go에서 Rust로 바꾼 읽기 상태 서비스(2020)], [21·77],
    [Redis 문서·소스], [listpack, quicklist, 스킵 리스트 정렬 집합], [22·74],
    [리눅스 커널 문서(`Documentation/core-api`)], [rbtree, XArray, Maple tree, RCU], [19·56·74],
    [PostgreSQL 문서·소스의 `nbtree/README`], [레만–야오 B-트리 구현], [59],
    [네이버 D2], [검색·대규모 서비스 기술 글], [75],
    [LINE Engineering(현 LY Corporation Tech Blog)], [메시징 저장소], [75],
    [카카오 기술 블로그(tech.kakao.com)], [캐시, 지도·검색], [75],
    [우아한형제들 기술 블로그], [배달 실시간 위치, 데이터 처리], [75],
    [토스 기술 블로그(toss.tech)], [원장·결제 시스템], [75],
    [쿠팡 엔지니어링 블로그], [재고·물류 시스템], [75],
    [Rust 공식 블로그와 Inside Rust], [표준 라이브러리 `HashMap` 교체, 정렬 구현 교체 등 릴리스 노트], [4·부록 B],
  ),
  caption: [기술 블로그와 공식 문서],
)

== 연습과 실험을 위한 곳

- *온라인 저지.* 백준 온라인 저지, 프로그래머스, Codeforces, AtCoder, LeetCode에서 자료구조 태그(세그먼트 트리, 유니온–파인드, 트라이 등)로 문제를 골라 푼다. 6–8부의 구조는 대회 문제로 익히는 것이 가장 빠르다.
- *벤치마크.* ann-benchmarks(벡터 색인, 45장), YCSB(키–값 저장소, 60·66장), TPC 벤치마크(데이터베이스, 13부)는 공개 결과와 재현 도구를 제공한다. 직접 구조를 비교할 때 Rust에서는 `criterion` 크레이트로 통계적으로 측정한다.
- *시각화.* 샌프란시스코 대학의 Data Structure Visualizations(David Galles), VisuAlgo 같은 사이트는 트리 회전과 힙 연산을 애니메이션으로 보여 준다. 책의 스냅숏 그림과 나란히 보면 좋다.
- *소스 코드 읽기.* Rust 표준 라이브러리의 `library/alloc/src/collections/btree`, `hashbrown`의 `raw` 모듈, LevelDB(코드가 짧고 읽기 좋다), SQLite의 `btree.c`, Redis의 `t_zset.c`는 이 책을 다 읽은 독자가 다음으로 읽을 만한 실전 코드다.

#tip[
  논문을 처음 읽을 때는 처음부터 끝까지 읽지 않는다. 초록 → 그림 → 결론 → 실험의 주요 표 순으로 훑고, 그래도 궁금하면 본문으로 들어간다. 데이터 구조 논문은 대개 "불변식이 무엇인가"와 "그 불변식을 연산 후에 어떻게 복구하는가" 두 가지만 잡으면 나머지가 따라온다.
]
