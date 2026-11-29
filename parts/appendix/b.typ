#import "/theme/template.typ": *

= 부록 B: Rust 컬렉션과 생태계 레퍼런스

본문은 원리를 보이려고 거의 모든 구조를 표준 라이브러리만으로 직접 짰다. 그러나 제품 코드에서는 이미 검증된 구현을 쓰는 편이 대부분 옳다. 이 부록은 그 선택을 돕는 레퍼런스다. 앞부분은 Rust 표준 컬렉션의 내부 구조와 복잡도, 자주 쓰는 API의 함정을 정리하고, 가운데는 데이터 구조와 관련된 주요 크레이트를 용도별로 소개한다. 뒷부분은 `unsafe`로 자료구조를 짤 때의 체크리스트와 Miri·loom 같은 검증 도구 사용법이다.

크레이트의 세부 API와 기본 설정은 판(version)마다 바뀐다. 여기 적은 내용은 2026년 기준 docs.rs의 문서를 바탕으로 했지만, 실제로 쓸 때는 반드시 해당 버전의 문서를 확인하라.

== 표준 컬렉션 한눈에 보기

Rust 표준 라이브러리 `std::collections` 문서는 스스로 "대부분의 경우 `Vec`이나 `HashMap`을 쓰라"고 권한다. 나머지 컬렉션은 특별한 접근 패턴이 있을 때만 꺼내는 도구다.

#figure(
  table(
    columns: (1.1fr, 1.4fr, 1fr, 1fr, 1fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*타입*], [*내부 구조*], [*조회*], [*삽입*], [*삭제*],
    [`Vec<T>`], [연속 버퍼(포인터, 용량, 길이)], [인덱스 $O(1)$], [끝 $O(1)$#super[A], 중간 $O(n)$], [끝 $O(1)$, 중간 $O(n)$],
    [`VecDeque<T>`], [링 버퍼], [인덱스 $O(1)$], [양끝 $O(1)$#super[A]], [양끝 $O(1)$],
    [`LinkedList<T>`], [이중 연결 리스트], [$O(n)$], [양끝 $O(1)$], [양끝 $O(1)$],
    [`HashMap<K, V>`], [SwissTable(`hashbrown`)], [$O(1)$#super[E]], [$O(1)$#super[AE]], [$O(1)$#super[E]],
    [`HashSet<T>`], [`HashMap<T, ()>`], [$O(1)$#super[E]], [$O(1)$#super[AE]], [$O(1)$#super[E]],
    [`BTreeMap<K, V>`], [B-트리(노드당 키 최대 11개)], [$O(log n)$], [$O(log n)$], [$O(log n)$],
    [`BTreeSet<T>`], [`BTreeMap<T, SetValZST>`], [$O(log n)$], [$O(log n)$], [$O(log n)$],
    [`BinaryHeap<T>`], [배열 이진 최대 힙], [최댓값 $O(1)$], [$O(1)$ 기대, 최악 $O(log n)$], [`pop` $O(log n)$],
  ),
  caption: [표준 컬렉션의 내부와 복잡도],
)

`BinaryHeap::push`의 "기대 $O(1)$"은 무작위 순서로 넣을 때 위로 거르기가 평균 상수 단계에 멈춘다는 뜻이다. 정렬된 순서로 넣으면 매번 뿌리까지 올라가 $O(log n)$이 된다(24장).

=== `Vec<T>`

- *표현.* 힙 버퍼 포인터, 용량(`capacity`), 길이(`len`)의 세 워드다. `Vec<T>`는 스택에서 24바이트(64비트 기계)를 차지한다. 원소가 없거나 `T`의 크기가 0이면 할당하지 않는다.
- *성장.* 용량이 모자라면 대략 두 배로 늘린다. 이 배수는 문서에서 보장하는 계약이 아니라 구현 세부이므로 정확한 값에 기대지 않는다. 보장되는 것은 `push`의 분할상환 $O(1)$이다(3·5장).
- *자주 쓰는 패턴.* `Vec::with_capacity(n)`으로 재할당을 없애고, `reserve_exact`로 정확한 크기를 요청한다. `shrink_to_fit`은 여유 용량을 돌려준다. `swap_remove(i)`는 마지막 원소를 $i$로 옮겨 $O(1)$에 지우지만 순서를 깬다. `retain`, `dedup`, `drain(range)`, `split_off`, `extend_from_slice`는 모두 한 번의 이동으로 끝나는 $O(n)$ 연산이다.
- *정렬.* `sort`는 안정 정렬(현재 구현은 driftsort 계열), `sort_unstable`은 불안정 정렬(pdqsort 계열 ipnsort)이다. 둘 다 최악 $O(n log n)$이다. `select_nth_unstable`은 $k$번째 원소를 평균 $O(n)$에 제자리로 놓는다. `binary_search`는 정렬된 슬라이스에서 `Ok(i)` 또는 삽입 위치 `Err(i)`를 돌려주고, `partition_point`는 술어가 바뀌는 첫 위치를 준다.

#warning[
  `Vec`에 대한 참조(`&v[0]`)를 들고 있는 동안 `push`를 하면 컴파일되지 않는다. 재할당이 일어나면 그 참조가 해제된 메모리를 가리키게 되기 때문이다. C++에서는 반복자 무효화(iterator invalidation)라는 이름으로 수많은 버그를 낳은 상황을 Rust는 빌림 검사기로 막는다(77장). 인덱스를 저장해 두는 것이 우회법이지만, 이번에는 원소가 지워지고 다른 원소가 그 자리에 오는 "낡은 인덱스" 문제가 생긴다. 세대 번호를 붙인 아레나(4장)나 `slab`이 그 해결책이다.
]

=== `VecDeque<T>`

용량이 2의 거듭제곱일 필요는 없는 링 버퍼다. 내부 버퍼가 두 조각으로 나뉠 수 있어서 `as_slices()`는 슬라이스 두 개를 돌려준다. 하나의 연속 슬라이스가 필요하면 `make_contiguous()`를 부른다($O(n)$). `rotate_left`, `range`, `binary_search`도 있다. 큐가 필요하면 이 타입이 기본이고, `LinkedList`를 큐로 쓸 이유는 거의 없다(8장).

=== `HashMap<K, V, S>`

- *구조.* Rust 1.36부터 내부 구현은 `hashbrown` 크레이트, 곧 구글 SwissTable의 Rust 이식이다. 칸마다 제어 바이트 1바이트(빈 칸, 삭제, 또는 해시의 상위 7비트)를 따로 두고, SIMD 명령으로 16개(SSE2) 단위로 훑는다(14장). 최대 적재율은 7/8이다.
- *해셔.* 기본 `RandomState`는 프로세스마다 무작위 키를 쓰는 SipHash-1-3이다. 해시 플러딩 공격(78장)에 저항하는 대신 짧은 정수 키에서는 느린 편이다. 신뢰할 수 있는 키라면 `HashMap::with_hasher`로 더 빠른 해셔(`rustc-hash`의 FxHash, `foldhash`, `ahash`)를 쓸 수 있다.
- *Entry API.* `map.entry(k).or_insert(0)`, `.or_insert_with(f)`, `.and_modify(f)`는 해시 계산과 탐색을 한 번으로 줄인다. "있으면 갱신, 없으면 삽입"을 `contains_key` + `insert`로 쓰면 두 번 탐색한다.
- *반복 순서.* 순서는 정해져 있지 않고 실행마다 다를 수 있다. 출력이 결정적이어야 하면 `BTreeMap`이나 `indexmap`을 쓰거나 키를 정렬한 뒤 출력한다.
- *기타.* `with_capacity`, `reserve`, `shrink_to_fit`, `retain`, `drain`, `extract_if`(최신 버전), `get_many_mut` 계열(`get_disjoint_mut`)을 지원한다. 키의 `Hash`와 `Eq`가 서로 모순되면(같다고 판단한 두 키의 해시가 다르면) 동작은 정의되지 않은 메모리 오류는 아니지만 "논리 오류"로 결과가 엉망이 된다.

=== `BTreeMap<K, V>`

- *구조.* 이진 트리가 아니라 B-트리다. 현재 구현은 노드 하나에 키를 최대 11개($2B - 1$, $B = 6$) 담는다. 노드 안에서는 이진 탐색이 아니라 *선형 탐색*을 한다. 키가 11개 이하이면 선형 탐색이 분기 예측과 캐시 측면에서 더 빠르기 때문이다(21장).
- *장점.* 정렬 순서 반복, `range(a..b)`, `first_key_value`/`last_key_value`, `pop_first`/`pop_last`(우선순위 큐로도 쓸 수 있다), `split_off`, `append`를 제공한다. 결정적인 반복 순서가 필요한 직렬화·테스트에서도 유용하다.
- *커서 API.* 특정 위치에서 앞뒤로 움직이며 삽입·삭제하는 `lower_bound`/`upper_bound` 커서가 불안정(nightly) 기능으로 제공되어 왔다. 안정판에서는 `range`로 대체한다.

=== `BinaryHeap<T>`

최대 힙이다. 최소 힙이 필요하면 `std::cmp::Reverse`로 감싼다. `into_sorted_vec`은 힙 정렬, `From<Vec<T>>`는 플로이드 방식 $O(n)$ 힙 만들기, `peek_mut`은 최댓값을 제자리에서 고친 뒤 자동으로 아래로 거른다. *키 감소(decrease-key)가 없다.* 다익스트라에서는 거리 `(Reverse(d), v)`를 중복으로 넣고, 꺼낼 때 `d`가 현재 최단 거리보다 크면 버리는 "게으른 삭제"를 쓴다(24장).

#tip[
  `f64`는 `NaN` 때문에 `Ord`를 구현하지 않아 `BinaryHeap`이나 `BTreeMap`의 키로 바로 쓸 수 없다. `f64::total_cmp`로 비교하는 새 타입을 만들거나 `ordered-float` 크레이트의 `OrderedFloat`/`NotNan`을 쓴다.
]

=== 스마트 포인터와 내부 가변성

#figure(
  table(
    columns: (1fr, 1.6fr, 1.8fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*타입*], [*역할*], [*자료구조에서의 쓰임 (4장)*],
    [`Box<T>`], [단독 소유 힙 할당], [트리의 자식, 재귀 타입 `Option<Box<Node>>`],
    [`Rc<T>`], [단일 스레드 참조 계수], [영속 구조의 구조 공유(50장)],
    [`Arc<T>`], [원자적 참조 계수], [스레드 간 공유, 읽기 위주 스냅숏],
    [`Weak<T>`], [약한 참조], [부모 포인터, 순환 참조 끊기],
    [`Cell<T>`, `RefCell<T>`], [단일 스레드 내부 가변성], [그래프 노드 갱신. `RefCell`은 실행 중 빌림 검사],
    [`Mutex<T>`, `RwLock<T>`], [스레드 간 내부 가변성], [락 기반 컬렉션(54장)],
    [`OnceLock<T>`, `LazyLock<T>`], [한 번만 초기화], [전역 테이블, 지연 색인],
    [`NonNull<T>`], [널이 아닌 원시 포인터, 공변], [`unsafe` 연결 구조의 노드 링크],
    [`MaybeUninit<T>`], [초기화되지 않았을 수 있는 메모리], [고정 용량 배열, 링 버퍼 칸],
    [`PhantomData<T>`], [소유·변성 표시], [원시 포인터 컬렉션의 drop 검사],
  ),
  caption: [데이터 구조에 쓰는 포인터 타입],
)

`Rc`와 `Arc`는 `Rc::make_mut`(참조가 하나면 제자리 수정, 아니면 복제), `Rc::ptr_eq`, `Rc::try_unwrap`을 제공한다. `make_mut`은 영속 자료구조의 "필요할 때만 복사(copy-on-write)"를 한 줄로 구현해 준다.

== 반복자와 컬렉션 변환

- `collect::<Vec<_>>()`, `collect::<HashMap<_, _>>()`, `collect::<BTreeSet<_>>()`처럼 `FromIterator`로 어떤 컬렉션이든 만든다. 크기 힌트(`size_hint`)가 정확하면 한 번에 할당한다.
- `extend`는 기존 컬렉션에 덧붙인다. `Vec::extend`는 `TrustedLen` 반복자일 때 특히 빠르다.
- `iter()`(공유 참조), `iter_mut()`(가변 참조), `into_iter()`(소유권 이동)의 차이를 구조마다 구현해 보는 것이 4장의 핵심 실습이다.
- `chunks`, `windows`, `chunk_by`, `array_windows`(nightly)는 슬라이드 윈도와 블록 처리를, `zip`, `enumerate`, `rev`, `peekable`, `scan`은 대부분의 순회 패턴을 표현한다.

== 주요 크레이트: 용도별 안내

아래 표의 크레이트는 다운로드 수와 유지보수 상태, 이 책에서의 관련성을 기준으로 골랐다. "관련 장"은 원리를 설명한 장이다.

#figure(
  table(
    columns: (1fr, 2fr, auto),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*크레이트*], [*무엇인가*], [*관련 장*],
    [`hashbrown`], [표준 `HashMap`의 원본 SwissTable 구현. `HashTable`(키를 따로 저장하지 않는 저수준 테이블), `raw_entry` 계열 API, `no_std` 지원. 0.15 계열부터 기본 해셔가 `foldhash`이며, 이 기본 해셔는 HashDoS 저항을 제공하지 않는다고 문서에 명시되어 있다], [14],
    [`indexmap`], [삽입 순서를 기억하는 해시 맵·집합. 항목은 `Vec`에 연속 저장되고 해시 테이블은 인덱스만 담는다. 인덱스로 접근(`get_index`) 가능. `swap_remove`는 $O(1)$이지만 순서를 바꾸고, `shift_remove`는 순서를 지키지만 $O(n)$], [15],
    [`smallvec`], [원소 $N$개까지는 스택(인라인)에, 넘치면 힙에 저장하는 벡터 `SmallVec<[T; N]>`. 대부분 짧은 리스트에서 할당을 없앤다], [5],
    [`arrayvec`], [고정 용량 벡터 `ArrayVec<T, CAP>`와 `ArrayString`. 힙 할당이 전혀 없고 용량을 넘기면 오류(`try_push`) 또는 패닉], [5],
    [`tinyvec`], [`unsafe` 없이 구현한 `ArrayVec`/`TinyVec`. `T: Default`가 필요하다], [5],
    [`slab`], [미리 할당한 칸에 값을 넣고 `usize` 키를 돌려주는 저장소. 빈 칸 목록으로 $O(1)$ 삽입·삭제. 세대 번호가 없어 낡은 키 문제는 사용자가 관리], [4],
    [`slotmap`], [세대 번호가 붙은 키를 쓰는 아레나. 삭제된 칸을 재사용해도 낡은 키는 `None`을 받는다], [4],
    [`bumpalo`], [범프(bump) 할당자. 아레나 안에서 포인터만 앞으로 밀어 할당하고 한꺼번에 해제], [4],
    [`dashmap`], [조각(shard)마다 `RwLock`으로 보호된 해시 테이블을 둔 동시성 맵. 참조를 들고 있는 동안 같은 조각에 쓰기를 하면 교착될 수 있다], [54],
    [`crossbeam`], [동시성 도구 모음. `crossbeam-epoch`(에포크 기반 회수), `crossbeam-deque`(작업 훔치기 덱), `crossbeam-channel`(MPMC 채널), `crossbeam-queue`(`ArrayQueue`, `SegQueue`), `crossbeam-skiplist`, `crossbeam-utils`(`CachePadded`, `Backoff`)], [55–57],
    [`arc-swap`], [`Arc`를 원자적으로 바꿔 끼우는 `ArcSwap`. 읽기 위주 설정의 RCU식 갱신], [56],
    [`im` / `imbl`], [영속(불변) 컬렉션: RRB 트리 기반 `Vector`, HAMT 기반 `HashMap`/`HashSet`, B-트리 기반 `OrdMap`/`OrdSet`. `imbl`은 유지보수가 멈춘 `im`의 커뮤니티 포크], [50–51],
    [`rpds`], [영속 자료구조: 리스트, 스택, 큐, 벡터, HAMT, 레드–블랙 트리. `Rc`/`Arc` 선택 가능], [50–51],
    [`roaring`], [로어링 비트맵. 32비트 정수 공간을 상위 16비트로 나눈 컨테이너마다 배열·비트맵·런 중 작은 표현을 고른다. 집합 연산이 매우 빠르다], [10, 39],
    [`bitvec`], [비트 단위 슬라이스·벡터, 비트 순서와 저장 단위를 타입으로 지정], [10],
    [`fixedbitset`], [단순하고 빠른 고정 크기 비트셋. `petgraph`가 내부에서 쓴다], [10],
    [`petgraph`], [그래프 자료구조와 알고리즘. `Graph`(인접 리스트, 인덱스 기반), `StableGraph`(삭제해도 인덱스 유지), `GraphMap`(노드 자체가 키), `MatrixGraph`(인접 행렬), `Csr`. 다익스트라, 벨만–포드, 강결합 요소, 위상 정렬, 최소 신장 트리 등을 포함], [32],
    [`rstar`], [R\*-트리 공간 색인. 최근접 이웃, 범위·포함 질의, 일괄 적재], [43],
    [`kiddo`], [k-d 트리 기반 최근접 이웃 검색], [41],
    [`fst`], [정렬된 키 집합·맵을 유한 상태 변환기로 압축 저장. 레벤슈타인 오토마톤·정규식 검색], [40],
    [`ropey`], [텍스트 편집기를 위한 로프. UTF-8 문자·줄 단위 인덱싱], [9],
    [`lru`], [해시 맵 + 연결 리스트 LRU 캐시], [58],
    [`moka`], [동시성 캐시. TinyLFU 계열 입장 정책과 만료 지원], [58],
    [`rustc-hash`], [rustc가 쓰는 빠른 비암호 해시 `FxHashMap`], [11],
    [`ahash`, `foldhash`], [빠른 키 해시. 무작위 시드를 쓰지만 SipHash만큼 강한 보장은 아니다], [11],
    [`ordered-float`], [`NaN`을 다루는 정렬 가능한 실수 래퍼], [24],
  ),
  caption: [데이터 구조 관련 주요 크레이트],
)

=== 고르는 기준

크레이트를 들이기 전에 다음 네 가지를 확인한다.

+ *유지보수.* 최근 릴리스 날짜, 열린 이슈와 보안 권고(RustSec 데이터베이스, `cargo audit`)를 본다. `im`처럼 널리 쓰였지만 유지보수가 멈춘 크레이트는 포크(`imbl`)로 옮겨 간 경우가 있다.
+ *`unsafe`의 양.* `cargo geiger` 같은 도구로 `unsafe` 사용량을 볼 수 있다. `unsafe`가 많다고 나쁜 것은 아니지만, Miri로 테스트하는지, 퍼징을 하는지 확인할 가치가 있다.
+ *의존성 트리.* `cargo tree`로 끌려오는 크레이트 수를 본다. 작은 기능 하나에 수십 개가 따라온다면 직접 구현이 나을 수도 있다.
+ *기본 설정의 보안 성질.* 특히 해시 맵은 기본 해셔가 HashDoS에 저항하는지 문서로 확인한다. 외부 입력을 키로 쓰는 서버라면 표준 `RandomState`를 쓰는 편이 안전하다.

=== 예: 상황별 조합

```rust
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};
use std::cmp::Reverse;

// 1) 빈도 세기: Entry API
let mut freq: HashMap<&str, u32> = HashMap::new();
for w in "a b a c b a".split(' ') {
    *freq.entry(w).or_insert(0) += 1;
}

// 2) 상위 k개: 크기 k의 최소 힙
let mut top = BinaryHeap::new();
for (&w, &c) in &freq {
    top.push(Reverse((c, w)));
    if top.len() > 2 {
        top.pop();
    }
}

// 3) 시간 순서 이벤트: BTreeMap 을 우선순위 큐로
let mut events: BTreeMap<u64, Vec<&str>> = BTreeMap::new();
events.entry(30).or_default().push("타임아웃");
let first = events.pop_first();

// 4) BFS 큐
let mut q = VecDeque::from([0usize]);
while let Some(v) = q.pop_front() {
    let _ = v; // 이웃을 q.push_back(...)
}
```

== `unsafe` 자료구조 체크리스트

연결 리스트, 침입형 구조, 아레나, 락프리 큐처럼 빌림 검사기만으로 표현하기 어려운 구조는 `unsafe`를 쓴다. `unsafe` 블록은 "컴파일러가 확인할 수 없는 불변식을 내가 책임진다"는 서명이다. 다음 목록은 4장, 55–57장, 77·79장의 내용을 리뷰용으로 압축한 것이다.

=== 설계 단계

- ☐ *안전 불변식을 문장으로 적었다.* 예: "`head`가 `Some`이면 그 노드는 이 리스트가 단독 소유하며 `Box::into_raw`로 만들어졌다." 모든 `unsafe` 블록 위에 `// SAFETY:` 주석으로 그 블록이 기대는 불변식을 적는다.
- ☐ *안전한 공개 API가 불변식을 깨뜨릴 수 없다.* `unsafe`는 모듈 안에 가두고, 공개 함수 어떤 조합으로도 정의되지 않은 동작(UB)에 닿지 않게 한다. 이것이 "건전성(soundness)"이다.
- ☐ *먼저 안전한 대안을 검토했다.* 인덱스 아레나(`Vec<Node>` + `u32` 링크), `slotmap`, `Rc<RefCell<_>>`, `Option<Box<_>>`로 충분하지 않은가?
- ☐ *`Send`/`Sync`를 의식적으로 결정했다.* 원시 포인터를 담은 타입은 자동으로 `Send`/`Sync`가 아니다. `unsafe impl Send`를 붙이려면 왜 안전한지 근거를 적는다.
- ☐ *변성과 drop 검사.* 원시 포인터로 `T`를 소유한다면 `PhantomData<T>`를 넣어 소유를 표시한다. 공변성이 필요하면 `*mut T` 대신 `NonNull<T>`를 쓴다.

=== 포인터와 메모리

- ☐ 역참조하는 모든 포인터가 널이 아니고, 정렬되어 있고, 살아 있는 할당을 가리킨다.
- ☐ 같은 메모리에 `&mut`이 둘 이상 동시에 존재하지 않는다. `&mut`과 `&`가 겹치지도 않는다. 원시 포인터에서 참조를 만들 때 그 참조가 살아 있는 동안 다른 경로로 쓰기를 하지 않는다.
- ☐ 초기화되지 않은 메모리를 `T`로 읽지 않는다. `MaybeUninit<T>`를 쓰고 `assume_init`은 정말 초기화한 뒤에만 부른다.
- ☐ `ptr::read`로 값을 꺼낸 뒤에는 원래 자리를 다시 drop하지 않는다(이중 해제). `ptr::write`는 기존 값을 drop하지 않으므로 덮어쓸 자리에 살아 있는 값이 있으면 누수된다.
- ☐ `Box::into_raw`로 만든 포인터는 정확히 한 번 `Box::from_raw`로 되돌린다.
- ☐ 정수 오버플로가 크기·오프셋 계산을 망가뜨리지 않는다(`checked_mul`, `Layout::array`).
- ☐ 영 크기 타입(ZST)에서 포인터 산술이 깨지지 않는다.

=== 패닉 안전성

- ☐ 사용자 코드(비교 함수, `Clone`, `Drop`, 클로저)가 *패닉해도* 구조가 UB 상태로 남지 않는다. 길이를 먼저 줄여 두거나(`set_len`), drop 가드를 두어 되감는다. `Vec::retain`, `BinaryHeap`의 구멍(hole) 기법이 표준 예다(5·24장).
- ☐ 패닉 뒤 누수는 허용되지만(누수는 안전하다), 이중 drop과 해제 후 사용은 허용되지 않는다.

=== 동시성

- ☐ 모든 공유 가변 상태가 원자 타입이나 락 뒤에 있다. 비원자 읽기와 쓰기가 경쟁하면 데이터 경쟁, 곧 UB다.
- ☐ 메모리 순서(`Relaxed`, `Acquire`, `Release`, `AcqRel`, `SeqCst`)마다 왜 그 순서인지 주석이 있다. "발행(Release) – 획득(Acquire)" 짝이 맞는지 확인한다.
- ☐ 노드 해제가 다른 스레드의 읽기와 경쟁하지 않는다(에포크, 해저드 포인터, `Arc`).
- ☐ ABA 가능성을 검토했다(55장).
- ☐ 자주 쓰는 원자 변수가 서로 다른 캐시 라인에 있다(`CachePadded`)—정확성이 아니라 성능 문제지만 흔하다.

=== 검증

- ☐ 표준 컬렉션과의 무작위 비교 테스트가 있다.
- ☐ `cargo miri test`를 통과한다.
- ☐ 동시성 구조는 loom 모델 테스트가 있다.
- ☐ 입력을 파싱하는 구조는 퍼징(`cargo fuzz`)을 돌렸다.
- ☐ 가능하면 `debug_assert!`로 불변식 검사 함수(`check_invariants`)를 테스트에서 연산마다 부른다.

== Miri 사용법

Miri는 Rust의 중간 표현(MIR)을 해석하며 실행하는 인터프리터다. 실행 중 모든 메모리 접근을 추적해 해제 후 사용, 범위 밖 접근, 정렬되지 않은 접근, 초기화되지 않은 메모리 읽기, 데이터 경쟁, 그리고 Rust 별칭 규칙(Stacked Borrows 또는 Tree Borrows) 위반을 잡아낸다. 정적 분석이 아니라 *실행한 경로*만 검사하므로 테스트가 해당 경로를 지나야 한다(79장).

```text
rustup +nightly component add miri
cargo +nightly miri setup          # 처음 한 번
cargo +nightly miri test           # 테스트 전체를 Miri 로 실행
cargo +nightly miri test 이름필터   # 일부만
cargo +nightly miri run            # 바이너리 실행
```

쓸모 있는 설정은 환경 변수 `MIRIFLAGS`로 준다.

#figure(
  table(
    columns: (1.4fr, 2fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*플래그*], [*효과*],
    [`-Zmiri-tree-borrows`], [기본 Stacked Borrows 대신 Tree Borrows 별칭 모델로 검사],
    [`-Zmiri-many-seeds=0..16`], [여러 난수 시드로 반복 실행해 스레드 일정과 주소 배치를 바꿔 본다],
    [`-Zmiri-seed=N`], [특정 시드로 재현],
    [`-Zmiri-disable-isolation`], [파일 시스템·시계 등 호스트 접근 허용],
    [`-Zmiri-strict-provenance`], [정수–포인터 변환을 엄격하게 검사],
    [`-Zmiri-ignore-leaks`], [메모리 누수 보고를 끈다],
  ),
  caption: [자주 쓰는 Miri 플래그],
)

Miri는 일반 실행보다 수십–수백 배 느리다. 무작위 테스트의 반복 횟수를 `cfg!(miri)`로 줄이는 것이 관례다.

```rust
#[test]
fn random_ops_match_btreemap() {
    let rounds = if cfg!(miri) { 200 } else { 100_000 };
    // ... rounds 번 무작위 연산을 BTreeMap 과 대조
}
```

Miri가 지원하지 않는 것(FFI 호출, 일부 인라인 어셈블리와 SIMD 내장 함수)은 `#[cfg_attr(miri, ignore)]`로 건너뛴다.

#warning[
  Miri가 아무것도 보고하지 않았다고 코드가 건전한 것은 아니다. 실행하지 않은 경로, 다른 스레드 일정, 다른 타깃 아키텍처의 메모리 모델에서는 여전히 문제가 있을 수 있다. Miri는 "이 테스트가 지나간 길에서는 UB가 없었다"는 강한 증거일 뿐이다.
]

== loom 사용법

loom은 동시성 코드의 *가능한 모든 스레드 실행 순서*(그리고 C11 메모리 모델이 허용하는 약한 메모리 동작의 상당 부분)를 체계적으로 탐색하는 모델 검사 도구다. 테스트 안에서 `std::sync`와 `std::thread` 대신 loom이 제공하는 같은 이름의 타입을 쓰면, loom이 스케줄러를 쥐고 실행을 반복하며 경쟁 조건을 찾아낸다(57·79장).

=== 준비

```rust
// src/sync.rs: 일반 빌드와 loom 빌드에서 타입을 바꿔 끼운다
#[cfg(loom)]
pub(crate) use loom::sync::atomic::{AtomicUsize, Ordering};
#[cfg(loom)]
pub(crate) use loom::sync::Arc;

#[cfg(not(loom))]
pub(crate) use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(not(loom))]
pub(crate) use std::sync::Arc;
```

`Cargo.toml`에는 loom을 `cfg(loom)`일 때만 쓰는 의존성으로 넣는다.

```text
[target.'cfg(loom)'.dependencies]
loom = "0.7"
```

=== 모델 테스트

```rust
#[cfg(loom)]
#[test]
fn two_pushers_one_popper() {
    loom::model(|| {
        let q = Arc::new(MyQueue::new());
        let q1 = q.clone();
        let t1 = loom::thread::spawn(move || q1.push(1));
        let q2 = q.clone();
        let t2 = loom::thread::spawn(move || q2.push(2));
        let a = q.pop();
        t1.join().unwrap();
        t2.join().unwrap();
        // a 가 None, Some(1), Some(2) 가운데 하나이고
        // 남은 원소와 합쳐 1, 2 가 정확히 한 번씩인지 확인
        let mut seen: Vec<_> = a.into_iter().collect();
        while let Some(x) = q.pop() { seen.push(x); }
        seen.sort();
        assert_eq!(seen, vec![1, 2]);
    });
}
```

```text
RUSTFLAGS="--cfg loom" cargo test --release --lib
LOOM_MAX_PREEMPTIONS=3 RUSTFLAGS="--cfg loom" cargo test --release
LOOM_LOG=trace LOOM_LOCATION=1 RUSTFLAGS="--cfg loom" cargo test 실패테스트
```

- 상태 공간은 스레드 수와 연산 수에 따라 폭발한다. 스레드 2–3개, 연산 몇 개로 *작은* 시나리오를 여러 개 만든다. `LOOM_MAX_PREEMPTIONS`로 선점 횟수를 제한하면 탐색이 크게 줄어든다(2–3이면 대부분의 버그를 잡는다).
- loom은 `SeqCst` 순서처럼 몇 가지 메모리 모델 기능을 완전히 모형화하지 못한다고 문서에 밝혀 두었다. 그 한계를 알고 쓴다.
- 비원자 공유 데이터는 `loom::cell::UnsafeCell`로 감싸면 loom이 동시 접근을 감지한다.
- 메모리 회수를 쓰는 락프리 구조는 loom 안에서도 회수 경로가 실행되도록 시나리오를 짠다. 해제 후 사용은 loom과 Miri를 함께 써야 잘 잡힌다.

== 그 밖의 검증 도구

#figure(
  table(
    columns: (1fr, 2fr, 1.4fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*도구*], [*하는 일*], [*자료구조에 쓰는 법 (79장)*],
    [`proptest`, `quickcheck`], [속성 기반 테스트. 무작위 입력 생성과 실패 사례 축소(shrinking)], [연산 열을 생성해 모델(표준 컬렉션)과 비교],
    [`cargo fuzz` (libFuzzer)], [커버리지 유도 퍼징], [직렬화 해제, 압축 색인 복호, 연산 열 퍼징],
    [Kani], [유계 모델 검사(CBMC 기반). `#[kani::proof]` 하네스로 모든 입력을 기호적으로 검사], [작은 크기에서 불변식 증명: `cargo kani`],
    [ThreadSanitizer], [실행 중 데이터 경쟁 탐지(nightly `-Zsanitizer=thread`)], [loom으로 하기엔 큰 동시성 테스트],
    [AddressSanitizer], [메모리 오류 탐지(`-Zsanitizer=address`)], [FFI가 섞인 구조],
    [`cargo-careful`], [표준 라이브러리의 디버그 단언을 켜고 실행], [가벼운 추가 검사],
    [Prusti, Creusot, Verus], [연역적 형식 검증 도구], [핵심 구조의 기능적 정확성 증명],
  ),
  caption: [검증 도구 모음],
)

```rust
// Kani 하네스 예: 링 버퍼가 push/pop 뒤에도 길이 불변식을 지키는가
#[cfg(kani)]
#[kani::proof]
#[kani::unwind(5)]
fn ring_len_invariant() {
    let mut r: Ring<u8, 4> = Ring::new();
    let ops: [bool; 4] = kani::any();
    for push in ops {
        if push { let _ = r.push(kani::any()); } else { let _ = r.pop(); }
        assert!(r.len() <= 4);
    }
}
```

#tip[
  검증 도구는 비용 순서로 쌓는다. ① 표준 컬렉션과의 무작위 비교 테스트(몇 분이면 만든다) → ② `debug_assert!` 불변식 검사 → ③ Miri → ④ 동시성이면 loom → ⑤ 외부 입력을 받으면 퍼징 → ⑥ 정말 중요한 핵심부만 Kani나 형식 검증. 본문의 모든 crate는 ①과 ②를 기본으로 갖췄다.
]

== 본문 구현과 생태계 대응표

본문의 각 crate는 원리를 보이기 위한 구현이다. 같은 구조를 제품에서 쓰려면 아래 대응표에서 출발한다. "표준"은 표준 라이브러리로 충분하다는 뜻이다.

#figure(
  table(
    columns: (1.3fr, 1.1fr, 1.8fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*본문 구조 (장)*], [*본문 crate*], [*제품에서의 첫 후보*],
    [동적 배열 (5)], [`ch05-vec`], [표준 `Vec`, 짧으면 `smallvec`/`arrayvec`],
    [연결 리스트 (6)], [`ch06-list`], [대개 `Vec`/`VecDeque`. 침입형이 필요하면 `intrusive-collections`],
    [링 버퍼 (8)], [`ch08-queue`], [표준 `VecDeque`, 스레드 간이면 `crossbeam-queue::ArrayQueue`],
    [로프·갭 버퍼 (9)], [`ch09-text`], [`ropey`],
    [비트셋·랭크 (10)], [`ch10-bitset`], [`fixedbitset`, `bitvec`, 희소하면 `roaring`],
    [해시 테이블 (12–15)], [`ch12-chaining` 외], [표준 `HashMap`, `hashbrown::HashTable`, 순서가 필요하면 `indexmap`],
    [균형 트리 (18–21)], [`ch18-avl` 외], [표준 `BTreeMap`],
    [스킵 리스트 (22)], [`ch22-skiplist`], [단일 스레드면 `BTreeMap`, 동시성이면 `crossbeam-skiplist`],
    [이진·d-진 힙 (24–25)], [`ch24-heap` 외], [표준 `BinaryHeap`, 키 감소가 필요하면 `priority-queue` 계열],
    [세그먼트·펜윅 트리 (29–30)], [`ch29-segtree` 외], [직접 구현이 보통(수십 줄)],
    [그래프·유니온–파인드 (32–33)], [`ch32-graph` 외], [`petgraph`(`UnionFind` 포함)],
    [트라이·FST (36·40)], [`ch36-trie` 외], [`fst`, 접두사 맵이면 `BTreeMap::range`],
    [R-트리·k-d 트리 (41·43)], [`ch41-kdtree` 외], [`rstar`, `kiddo`],
    [블룸·필터 (46–47)], [`ch46-bloom` 외], [검증된 필터 크레이트(정적 집합이면 XOR·리본 계열)],
    [HyperLogLog 등 스케치 (48–49)], [`ch48-sketch` 외], [분석 엔진 내장 기능을 먼저 검토],
    [영속 구조 (50–51)], [`ch50-persistent` 외], [`imbl`, `rpds`],
    [락프리 큐·회수 (55–56)], [`ch55-lockfree` 외], [`crossbeam`],
    [동시성 맵 (54·57)], [`ch54-lockmap` 외], [`dashmap`, 읽기 위주면 `arc-swap`],
  ),
  caption: [본문 crate와 생태계 크레이트],
)

== 자주 밟는 API 함정

#figure(
  table(
    columns: (1.4fr, 2fr),
    inset: 5pt, stroke: tbl-stroke, fill: tbl-fill,
    [*함정*], [*설명과 해결*],
    [`v.remove(0)`을 반복], [매번 $O(n)$ 이동. 앞에서 꺼내려면 `VecDeque::pop_front`나 뒤집은 뒤 `pop`],
    [`contains_key` 뒤 `insert`], [해시·탐색 두 번. `entry` API를 쓴다],
    [`HashMap` 반복 순서에 의존], [실행마다 바뀐다. 테스트가 간헐적으로 깨지는 흔한 원인],
    [`BinaryHeap`을 최소 힙으로 착각], [최대 힙이다. `Reverse`로 감싼다],
    [`f64` 키], [`Ord`가 없다. `total_cmp` 래퍼나 `ordered-float`],
    [`sort` 대 `sort_unstable`], [안정성이 필요 없으면 `sort_unstable`이 대개 빠르고 추가 메모리가 없다],
    [`Vec::with_capacity(n)` 후 `v[i] = x`], [길이는 0이라 패닉. `push`하거나 `vec![0; n]`],
    [`clone()`이 깊은 복사], [`Vec`, `HashMap`의 `clone`은 원소 전체를 복사한다. 공유가 목적이면 `Arc`],
    [`Rc<RefCell<_>>` 순환], [참조 계수가 0이 되지 않아 누수. 부모 쪽은 `Weak`],
    [`RefCell` 이중 빌림], [실행 중 패닉(`BorrowMutError`). 빌림 범위를 짧게],
    [`Mutex` 보유 중 `await`·긴 작업], [경합과 교착의 원인. 값을 꺼내 락을 먼저 놓는다],
    [`DashMap` 참조 보유 중 같은 맵에 쓰기], [같은 조각이면 교착. 참조를 먼저 drop],
    [`usize` 인덱스 뺄셈], [`i - 1`이 0에서 넘침(디버그 빌드 패닉, 릴리스는 감싸기). `checked_sub`나 `saturating_sub`],
    [`chars().nth(i)`로 문자 접근], [UTF-8이라 $O(i)$. 반복 접근하면 `Vec<char>`나 바이트 인덱스를 미리 구한다(9장)],
  ),
  caption: [표준 컬렉션 사용 시 흔한 실수],
)

== `no_std`와 `alloc`

임베디드나 커널처럼 운영체제가 없는 환경에서는 `std`를 쓸 수 없다. 이때도 힙 할당자만 있으면 `alloc` 크레이트로 `Vec`, `VecDeque`, `BTreeMap`, `BinaryHeap`, `String`, `Box`, `Rc`, `Arc`를 그대로 쓸 수 있다. `HashMap`은 무작위 시드를 얻을 운영체제 기능이 필요해서 `alloc`에 없다. 대신 `hashbrown`을 직접 쓰고 해셔를 지정한다. 할당자조차 없으면 `heapless`나 `arrayvec`처럼 고정 용량 컬렉션을 쓴다. 리눅스 커널의 Rust 지원은 할당 실패를 패닉 대신 오류로 돌려받는 `try_` 계열 API(`try_reserve`, `try_push` 성격)를 중시한다는 점도 기억할 만하다. 표준 `Vec::try_reserve`와 `HashMap::try_reserve`는 안정판에서 쓸 수 있다.

== 더 읽을거리

- Rust 표준 라이브러리 문서, `std::collections` 모듈 개요("When Should You Use Which Collection?" 절).
- _The Rustonomicon_, Rust 공식 `unsafe` 안내서. 특히 "Implementing Vec" 장.
- Aria Beingessner(Gankra), _Learning Rust With Entirely Too Many Linked Lists_. 연결 리스트로 소유권·`unsafe`·Miri를 배우는 온라인 책.
- Mara Bos, _Rust Atomics and Locks_, O'Reilly, 2023. 메모리 순서와 락·채널 직접 구현.
- 각 크레이트의 docs.rs 문서: `hashbrown`, `indexmap`, `crossbeam`, `dashmap`, `petgraph`, `roaring`, `imbl`, `loom`.
- Miri 저장소 README(rust-lang/miri), loom 저장소 README(tokio-rs/loom), Kani 문서(model-checking/kani).
