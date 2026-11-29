#import "/theme/template.typ": *

= unsafe 자료구조의 감사와 검증

#objectives(
  [`unsafe` 블록이 컴파일러에 하는 *약속*을 안전 불변식(safety invariant)과 건전성(soundness)이라는 말로 정확히 설명한다.],
  [unsafe 자료구조를 감사(audit)하는 체크리스트를 익히고, `SAFETY:` 주석으로 각 블록을 정당화하는 법을 안다.],
  [Miri가 어떤 정의되지 않은 동작(undefined behavior, UB)을 잡고 무엇을 못 잡는지, Stacked Borrows와 Tree Borrows가 무엇인지 이해한다.],
  [커버리지 유도 퍼징, 차분 퍼징, 반례 축소의 원리를 알고 자료구조용 퍼징 하네스를 짠다.],
  [loom이 동시성 코드의 실행 순서를 전수 탐색하는 원리와 그 한계를 설명한다.],
  [Kani 같은 유계 모델 검사기(bounded model checker)가 "모든 입력"을 다루는 방식과 하네스 작성법을 익힌다.],
  [호어 논리, 분리 논리, RustBelt, Verus 같은 형식 검증 도구로 검증된 자료구조의 현재 수준을 개관한다.],
  [Rust로 unsafe 링 버퍼를 만들고, 표준 `VecDeque`와의 차분 퍼징, 반례 축소, 유계 전수 검사, drop 횟수 검사로 검증한다.],
)

#history[
  1988년 가을, 위스콘신 대학교의 바턴 밀러(Barton P. Miller) 교수는 폭풍우 치는 밤에 전화 모뎀으로 학교 유닉스 컴퓨터에 접속해 일하고 있었다. 번개 탓에 전화선에 잡음이 끼어들자, 그가 입력하지 않은 엉뚱한 문자들이 명령어에 섞여 들어갔고 평소 멀쩡하던 유닉스 프로그램들이 줄줄이 죽었다. 밀러는 이것을 연구 과제로 바꿨다. 대학원 수업 과제로 학생들에게 *무작위 문자열을 프로그램에 퍼부어 죽는지 보는 도구*를 만들게 했고, 그 이름을 잡음이라는 뜻의 "fuzz"라 붙였다. 1990년 _Communications of the ACM_에 실린 결과는 충격적이었다. 여러 유닉스 시스템의 기본 유틸리티 가운데 상당수가 무작위 입력만으로 멈추거나 죽었다. 원인의 다수는 배열 경계를 넘는 쓰기와 널 포인터였다. 자료구조의 경계 검사를 빼먹은 대가다.

  30년 가까이 지나 메모리 안전을 내세운 Rust의 표준 라이브러리에서도 같은 종류의 버그가 나왔다. 2018년에 CVE-2018-1000657로 공개된 결함은 양끝 큐 `VecDeque`의 `reserve` 함수에 있었다. 용량을 늘린 뒤 링 버퍼의 감긴 부분을 옮기는 `unsafe` 코드가 조건 하나를 잘못 계산해 버퍼 경계 밖에 쓸 수 있었다. 이미 Rust 1.22에서 고쳐졌지만, 이 일은 중요한 사실을 보여 준다. Rust의 안전 보장은 *안전한 코드*에 대한 것이고, 그 밑바닥의 `unsafe` 자료구조는 사람이 지킨 약속 위에 서 있다. 이 장은 그 약속을 어떻게 *검사*하고 *증명*하는지 다룬다.
]

#easy[
  놀이공원의 롤러코스터를 생각해 보자. 손님(안전한 코드)은 안전띠만 매면 아무 걱정 없이 탄다. 하지만 그 안전은 누군가 레일 볼트를 하나하나 조이고 점검했기 때문에 있는 것이다. Rust의 `unsafe`는 "이 구간의 볼트는 컴파일러 대신 *내가* 조였다"고 서명하는 점검표다.

  서명만 믿을 수는 없다. 그래서 점검을 여러 겹으로 한다.
  - *정비사의 눈 검사*(코드 감사): 볼트마다 왜 안전한지 적힌 메모가 있는지 본다.
  - *무작위 시운전*(퍼징): 빈 차, 꽉 찬 차, 갑자기 멈추는 차 등 온갖 상황으로 수천 번 돌린다.
  - *초정밀 센서*(Miri): 운행 중 볼트가 1밀리미터라도 헐거워지는 순간을 잡는다.
  - *동시 출발 시험*(loom): 두 열차가 같은 레일에 들어오는 모든 순서를 다 해 본다.
  - *설계도 수학 검산*(Kani, 형식 검증): 실제로 돌리지 않고, 가능한 모든 경우에 대해 계산으로 확인한다.

  뒤로 갈수록 비싸지만 더 확실하다. 이 장은 이 점검들을 자료구조 하나에 차례로 적용해 본다.
]

== unsafe는 약속이다

=== 안전한 Rust와 unsafe Rust

Rust 컴파일러는 *안전한 Rust*(safe Rust)로 쓴 코드에 대해 다음을 보장한다. 해제된 메모리를 쓰지 않는다(use-after-free 없음). 같은 메모리를 두 번 해제하지 않는다. 초기화되지 않은 값을 읽지 않는다. 배열 경계를 넘어 접근하지 않는다(넘으면 패닉한다). 스레드 사이 데이터 경합(data race)이 없다. 77장에서 본 것처럼 이 보장은 소유권과 빌림 검사기(borrow checker), 타입 시스템이 정적으로 만들어 낸다.

그러나 연결 리스트, 링 버퍼, 무잠금 큐, 아레나 같은 자료구조의 *밑바닥*은 이 규칙만으로는 표현하기 어렵다. 링 버퍼의 칸은 "논리적으로 차 있는 칸만 초기화되어 있다"는 성질을 가지는데, 이 성질은 `head`와 `len` 두 정수의 *값*에 달려 있어 타입으로는 드러나지 않는다. 그래서 Rust는 `unsafe` 블록을 둔다. `unsafe` 안에서는 다섯 가지 일을 더 할 수 있다. 원시 포인터 역참조, `unsafe` 함수 호출, 가변 정적 변수 접근, `unsafe` 트레이트 구현, 공용체(union) 필드 읽기다.

중요한 것은 `unsafe`가 규칙을 *끄는* 것이 아니라는 점이다. 빌림 검사는 `unsafe` 안에서도 그대로 돈다. 바뀌는 것은 *책임자*다. 위의 다섯 가지 연산이 정의되지 않은 동작을 일으키지 않는다는 것을 컴파일러가 아니라 프로그래머가 보장해야 한다.

#definition("정의되지 않은 동작")[
  *정의되지 않은 동작*(undefined behavior, UB)은 언어 명세가 의미를 정하지 않은 연산이다. 컴파일러는 UB가 *절대 일어나지 않는다*고 가정하고 최적화하므로, UB가 한 번이라도 일어나면 프로그램 전체의 동작에 대해 아무 보장도 남지 않는다. Rust에서 대표적인 UB는 다음과 같다.
  - 매달린(dangling) 포인터나 정렬이 어긋난(misaligned) 포인터 역참조
  - 초기화되지 않은 메모리를 정수·불리언·참조 같은 타입으로 읽기
  - 유효하지 않은 값 만들기(2인 `bool`, 널 참조, 범위를 벗어난 `enum` 판별값)
  - 별칭 규칙 위반: `&mut T`가 살아 있는 동안 다른 경로로 같은 메모리에 접근하기, `&T`가 가리키는 메모리를 (`UnsafeCell` 밖에서) 고치기
  - 데이터 경합
]

=== 건전성: 안전한 API는 어떤 사용에도 무너지지 않아야 한다

`unsafe`를 쓴 자료구조가 *건전하다*(sound)는 것은 다음을 뜻한다.

#definition("건전성")[
  어떤 모듈의 공개 API가 *건전하다*는 것은, 그 API를 안전한 코드만으로 *어떻게* 호출하더라도 정의되지 않은 동작이 일어나지 않는다는 뜻이다. 한 가지 호출 순서라도 UB를 일으킬 수 있으면 그 API는 *불건전하다*(unsound). 실제로 그 순서로 호출하는 사용자가 아직 없어도 마찬가지다.
]

이 정의는 매우 엄격하다. "정상적인 사용자라면 그렇게 안 부른다"는 변명이 통하지 않는다. 안전한 API를 쓰는 쪽은 `unsafe`라는 낱말을 한 번도 쓰지 않았으므로, 문제가 생기면 그 책임은 전적으로 API 작성자에게 있다. 그래서 Rust 생태계는 불건전성을 *보안 취약점*과 같은 무게로 다룬다. RustSec 권고 데이터베이스에는 실제로 악용 사례가 없더라도 불건전한 API가 보고되면 권고가 올라간다.

건전성을 따질 때 자주 놓치는 호출 경로는 다음과 같다.
- *패닉 경로*: 사용자 클로저나 `Clone`, `Drop`, `Ord` 구현이 중간에 패닉하면, 반쯤 바뀐 상태로 `drop`이 실행된다. 이때 불변식이 깨져 있으면 이중 해제가 난다.
- *악의적인 트레이트 구현*: `Ord::cmp`가 일관되지 않은 답을 주거나 `Hash`가 호출마다 다른 값을 주어도 UB가 나면 안 된다. 결과가 틀리는 것은 허용되지만 메모리 안전은 지켜야 한다.
- *재진입*: 콜백 안에서 같은 자료구조를 다시 부를 수 있는가.
- *영 크기 타입*(zero-sized type, ZST): `T = ()`이면 할당 크기가 0이 되어 포인터 산술이 달라진다.
- *정수 넘침*: 용량 × 원소 크기가 `isize::MAX`를 넘는 경우.
- *`Send`/`Sync`*: 자료구조를 다른 스레드로 보내도 되는가. 잘못된 `unsafe impl Sync`는 데이터 경합을 안전한 코드에 열어 준다.

#warning[
  "테스트가 다 통과한다"는 건전성의 증거가 아니다. UB는 겉보기에 정상 동작할 수 있다. 오늘의 컴파일러와 오늘의 최적화 수준에서 우연히 맞게 돌 뿐, 다음 버전 컴파일러나 다른 CPU에서 전혀 다른 결과가 나올 수 있다. 그래서 UB 자체를 *관찰*하는 도구가 필요하다. 그것이 다음에 볼 Miri다.
]

=== 안전 불변식과 SAFETY 주석

unsafe 자료구조를 감사할 수 있게 만드는 첫걸음은 *안전 불변식*을 글로 적는 것이다.

#definition("안전 불변식")[
  *안전 불변식*(safety invariant)은 자료구조의 모든 공개 연산이 시작할 때 참이라고 가정하고 끝날 때 다시 참으로 만들어 두는 성질 가운데, 그것이 깨지면 *정의되지 않은 동작*이 생길 수 있는 것이다. 결과가 틀리기만 하는 성질(정렬 상태 같은 *정확성 불변식*)과 구분한다.
]

이 장에서 감사할 링 버퍼의 안전 불변식은 세 줄이다.

```text
INV1  head < cap (cap > 0일 때),  len <= cap
INV2  논리 위치 i (0 <= i < len)의 원소는 물리 칸 (head + i) mod cap 에 있고,
      정확히 그 칸들만 초기화되어 있다
INV3  나머지 칸은 초기화되지 않았으므로 읽지도 drop하지도 않는다
```

그리고 모든 `unsafe` 블록 바로 위에 `// SAFETY:` 주석으로 *이 블록이 왜 UB가 아닌지*를 불변식만으로 설명한다. Rust 표준 라이브러리와 Clippy의 `undocumented_unsafe_blocks` 린트가 이 관례를 따른다. 주석이 불변식을 인용하지 못하고 "아마 괜찮다"고 적혀 있다면 그 블록이 감사의 출발점이다.

=== 감사 체크리스트

#figure(
  table(
    columns: (auto, 1fr, 1fr),
    stroke: tbl-stroke,
    fill: tbl-fill,
    align: left,
    [*범주*], [*질문*], [*흔한 사고*],
    [초기화], [읽는 칸이 반드시 초기화되었는가? `MaybeUninit`을 `assume_init` 하기 전에 쓰기가 있었는가?], [빈 칸 읽기, `mem::uninitialized` 사용],
    [소유권], [각 값이 정확히 한 번 drop되는가? `ptr::read`로 복사한 뒤 원본을 버렸는가?], [이중 해제, 누수],
    [별칭], [`&mut`가 살아 있는 동안 원시 포인터로 같은 곳을 만지는가?], [반복자 무효화, 가변 별칭],
    [경계], [인덱스·포인터 산술이 할당 범위 안인가? 넘침 검사는?], [감긴 인덱스 계산 실수, 용량 곱셈 넘침],
    [패닉], [사용자 코드가 패닉하면 불변식이 유지되는가?], [반쯤 옮긴 상태에서 drop],
    [스레드], [`Send`/`Sync` 구현이 내부 공유 상태와 맞는가? 메모리 순서는?], [잘못된 `unsafe impl Sync`, Relaxed 남용],
    [수명], [반환 참조의 수명이 저장소의 재할당·해제와 겹치지 않는가?], [재할당 뒤 매달린 참조],
    [ZST·정렬], [`size_of::<T>() == 0`, 큰 정렬 요구에서도 맞는가?], [0 나누기, 정렬 어긋남],
  ),
  caption: [unsafe 자료구조 감사 체크리스트.],
)

이 표의 항목 하나하나가 이 장 뒤에서 볼 도구와 이어진다. 초기화·소유권·별칭·경계는 Miri가, 패닉과 경계 사례는 퍼징이, 스레드는 loom이, 모든 입력에 대한 경계는 Kani가 각각 강하다.

== 감사 대상: unsafe 링 버퍼

=== 설계

이 장의 실습 대상 `RingBuf<T>`는 용량이 고정된 양끝 큐다. 8장에서 안전한 코드로 만든 원형 버퍼를 `unsafe`로 다시 짠 것이다. 저장소는 `Box<[MaybeUninit<T>]>`이다. `MaybeUninit<T>`는 "아직 `T`가 들어 있지 않을 수도 있는 칸"을 뜻하는 표준 타입으로, 이 칸을 읽으려면 `unsafe`인 `assume_init_read`나 `assume_init_ref`를 불러야 한다. 즉 "이 칸은 초기화되어 있다"는 약속을 프로그래머가 해야 한다.

#figure(image("/figures/ch79/ringbuf-states.svg", width: 94%), caption: [용량 4 링 버퍼의 연산별 상태. ③에서 `push_front`는 `head`를 칸 3으로 감는다. ④는 감기를 빼먹은 버그판으로, 논리 길이 3인데 실제로는 칸 하나가 비어 있다. unsafe 판이라면 그 칸을 읽는 순간 UB다.])

논리 위치 $i$의 물리 칸은 $("head" + i) mod "cap"$이다. `push_back`은 칸 $("head" + "len") mod "cap"$에 쓰고 `len`을 늘린다. `push_front`는 `head`를 $("head" + "cap" - 1) mod "cap"$으로 한 칸 *뒤로* 감고 그 칸에 쓴다. `pop_front`는 `head` 칸을 읽고 `head`를 한 칸 앞으로 옮긴다. 모든 연산이 $O(1)$이다.

=== 손으로 따라가기

용량 4에서 다음을 실행한다.

```text
연산              head  len  칸0  칸1  칸2  칸3   논리 내용
(처음)             0     0    .    .    .    .    []
push_back(a)       0     1    a    .    .    .    [a]
push_back(b)       0     2    a    b    .    .    [a, b]
push_front(c)      3     3    a    b    .    c    [c, a, b]
pop_back()  -> b   3     2    a    .    .    c    [c, a]
pop_front() -> c   0     1    a    .    .    .    [a]
```

`pop_back`에서 꺼낸 칸 1은 값을 *옮겨 나온* 뒤 "빈 칸"이 된다. 비트는 여전히 `b`처럼 보일 수 있지만, 불변식 INV3에 따라 이제 미초기화로 취급하고 다시 읽지 않는다. 이것이 `assume_init_read`(값의 비트 복사) 뒤에 반드시 `len`이나 `head`를 바꿔야 하는 이유다. 바꾸지 않으면 같은 `b`를 두 번 꺼내 두 번 drop하게 된다. `T`가 `String`이면 같은 힙 버퍼를 두 번 해제하는 이중 해제다.

=== 각 unsafe 블록의 정당화

실습 crate의 `ring.rs`에서 `unsafe`는 세 곳에만 있다.

+ `pop_front`의 `assume_init_read`: `len > 0`이므로 INV2에 의해 칸 `head`는 초기화되어 있다. 읽은 직후 `head`를 옮겨 그 칸을 빈 칸으로 만든다.
+ `pop_back`의 `assume_init_read`: 칸 $("head" + "len" - 1) mod "cap"$은 INV2에 의해 초기화되어 있다. `len`을 먼저 줄인 뒤 읽으므로 이후 빈 칸이다.
+ `get`의 `assume_init_ref`: $i < "len"$이므로 초기화되어 있다. 반환 참조의 수명은 `&self`에 묶여 있어, 그 참조가 살아 있는 동안 `&mut self`가 필요한 `pop`을 부를 수 없다. 빌림 검사기가 수명 부분을 대신 지켜 준다.

`Drop`은 `pop_front`를 반복해 남은 원소만 정확히 한 번씩 drop한다. `MaybeUninit`은 스스로 내용을 drop하지 않으므로, 이 `Drop` 구현이 없으면 누수가 나고(누수는 UB가 아니지만 자원 고갈을 부른다), 반대로 모든 칸을 drop하면 미초기화 칸을 drop하는 UB가 된다.

마지막으로 `Send`/`Sync`를 보자. `RingBuf<T>`는 `Box<[MaybeUninit<T>]>`와 정수 두 개만 가지므로 컴파일러가 자동으로 `T: Send`면 `Send`, `T: Sync`면 `Sync`로 만든다. 원시 포인터를 쓰지 않았기 때문에 이 자동 판단이 옳다. 만약 저장소를 `*mut T`로 바꾸면 자동 구현이 사라지므로, 그때는 `unsafe impl<T: Send> Send`를 직접 써야 하고 그 정당화도 적어야 한다. *자동 구현을 잃는 설계 변경*은 감사에서 꼭 다시 봐야 할 지점이다.

#tip[
  unsafe 범위를 최소로 줄이는 것이 감사 비용을 줄이는 가장 좋은 방법이다. 이 링 버퍼도 저장소를 `*mut T`로 직접 할당하면 조금 더 빠를 수 있지만, `Box<[MaybeUninit<T>]>`를 쓰면 할당·해제·경계 검사가 안전한 코드로 남아 감사할 줄이 세 블록으로 줄어든다. *unsafe 코드의 가치는 그것이 감싸는 안전한 API의 크기에 비례하고, 감사 비용은 unsafe 코드의 크기에 비례한다.*
]

== Miri: 정의되지 않은 동작을 잡는 해석기

=== Miri는 무엇인가

Miri는 Rust 컴파일러의 중간 표현인 MIR(Mid-level IR)를 *직접 해석해 실행하는* 도구다. 이름도 "MIR Interpreter"에서 왔다. 2016년 스콧 올슨(Scott Olson)의 학생 프로젝트로 시작했고, 그 해석 엔진은 지금 컴파일 시점 상수 평가(`const fn`)의 기반이 되었다. 이후 랄프 융(Ralf Jung)을 중심으로 Rust 프로젝트의 공식 도구로 자랐다. nightly 툴체인에서 `cargo miri test`로 기존 테스트를 그대로 Miri 위에서 돌린다.

Miri가 일반 실행과 다른 점은 메모리를 *추상 기계*(abstract machine)로 모델링한다는 데 있다. 실제 CPU에서 포인터는 그냥 64비트 정수지만, Miri에서 포인터는 "어느 할당에서 왔는가"(출처, provenance)와 "어떤 권한을 가졌는가"(빌림 태그)를 함께 들고 다닌다. 바이트 하나하나도 "초기화됨/안 됨"을 기록한다. 그래서 다음을 실행 중에 바로 잡는다.

- 해제된 할당이나 경계 밖 접근(use-after-free, 버퍼 넘침)
- 초기화되지 않은 바이트를 정수·포인터·`bool`로 해석하기
- 정렬이 어긋난 접근, 유효하지 않은 값(3인 `bool`, 널 참조)
- 별칭 규칙 위반(Stacked Borrows 또는 Tree Borrows 모델)
- 데이터 경합(Miri는 스레드를 흉내 내고 무작위로 전환한다)
- 메모리 누수(테스트가 끝났을 때 남은 할당을 보고)

#figure(
  table(
    columns: (auto, auto, auto, auto),
    stroke: tbl-stroke,
    fill: tbl-fill,
    align: left,
    [*도구*], [*방식*], [*잡는 것*], [*못 잡는 것*],
    [AddressSanitizer], [컴파일 시 계측 + 그림자 메모리], [경계 밖, 해제 후 사용], [별칭 위반, 미초기화 일부],
    [MemorySanitizer], [계측], [미초기화 읽기], [경계 밖],
    [ThreadSanitizer], [계측 + 해피비포 추적], [데이터 경합], [논리적 경쟁],
    [Valgrind], [이진 번역], [해제 후 사용, 미초기화 일부], [별칭 위반],
    [Miri], [MIR 해석, 추상 기계], [위 대부분 + 별칭 규칙 + 유효하지 않은 값], [FFI 너머, 실행 안 된 경로],
  ),
  caption: [UB 탐지 도구 비교. Miri는 Rust 언어 수준의 UB를 가장 넓게 잡지만 매우 느리다.],
)

=== 별칭 모델: Stacked Borrows와 Tree Borrows

C에서는 포인터 두 개가 같은 메모리를 가리켜도 대개 문제가 없다. Rust는 다르다. `&mut T`는 "지금 이 메모리에 접근하는 길은 나 하나뿐"이라는 *유일성*을 약속하고, 컴파일러는 이 약속을 근거로 LLVM에 `noalias` 정보를 넘겨 공격적으로 최적화한다. 그러니 `unsafe` 코드가 원시 포인터로 몰래 같은 메모리를 건드리면, 최적화된 기계어는 프로그래머가 예상하지 못한 값을 읽는다.

그런데 "몰래 건드린다"를 정확히 정의하기가 어렵다. 원시 포인터를 `&mut`에서 만들고, 그 `&mut`를 다시 쓰고, 다시 원시 포인터로 돌아오는 코드는 허용되는가? 이 규칙을 기계가 검사할 수 있는 형태로 처음 제시한 것이 *Stacked Borrows*(Jung, Dang, Kang, Dreyer, POPL 2020)다. 메모리 위치마다 *빌림 스택*을 두고, 참조를 만들 때마다 새 태그를 스택에 쌓는다. 어떤 태그로 접근하면 그 위의 태그들은 모두 스택에서 빠져 무효가 된다. 무효가 된 태그로 나중에 접근하면 UB다.

```text
let mut x = 0;           x의 스택: [Unique(x)]
let p = &mut x as *mut;  [Unique(x), Raw(p)]
let r = &mut x;          [Unique(x), Unique(r)]       ← x로 재빌림: p 위가 아니라 x 위에 쌓임, p는 빠짐
*r = 1;                  OK
unsafe { *p = 2 };       Raw(p)가 스택에 없음 → UB 보고
```

Stacked Borrows는 실전 코드 일부를 너무 엄격하게 거부했다. 예를 들어 슬라이스의 두 부분을 나눠 쓰는 패턴이나 두 단계 빌림(two-phase borrow) 일부가 그랬다. 그래서 스택 대신 *트리*로 빌림 관계를 추적하는 *Tree Borrows*가 나왔다(Villani, Hostert, Dreyer, Jung, PLDI 2025). 각 참조는 부모에게서 파생된 자식 노드가 되고, 노드의 상태(예약됨, 활성, 동결, 무효)가 접근에 따라 바뀐다. 현재 Miri는 기본으로 Stacked Borrows를 쓰고 `-Zmiri-tree-borrows` 플래그로 Tree Borrows를 고를 수 있다. 어느 쪽이 Rust의 공식 규칙이 될지는 아직 정해지지 않았다. 그래서 *두 모델 모두*에서 통과하는 코드를 쓰는 것이 가장 안전하다.

=== 링 버퍼에 Miri를 쓰면

이 장의 `RingBuf`에서 `pop_back`의 순서를 바꿔 실수로 `self.len`을 줄이기 *전에* `phys(self.len)`을 읽었다고 하자.

```rust
// 잘못된 pop_back: 마지막 원소가 아니라 그 다음 칸을 읽는다.
let p = self.phys(self.len);      // 빈 칸!
self.len -= 1;
Some(unsafe { self.buf[p].assume_init_read() })
```

용량에 여유가 있으면 칸 `p`는 한 번도 쓴 적 없는 미초기화 메모리다. 일반 `cargo test`는 이 코드에서 대개 엉뚱한 값을 돌려줄 뿐 멈추지 않는다. `T = u8`이면 아무 바이트나 나오고, 테스트가 그 값을 검사하지 않으면 통과한다. Miri는 `assume_init_read`가 미초기화 바이트를 `u8`로 읽는 순간 *초기화되지 않은 메모리 사용*으로 실행을 멈추고 해당 줄을 보고한다. `T = String`이었다면 쓰레기 포인터를 해제하려다 실제 실행에서는 운이 좋으면 즉시 충돌하고, 운이 나쁘면 힙을 조용히 망가뜨린다.

=== Miri의 한계

Miri는 *실행된 경로*만 검사한다. 테스트가 `push_front`로 감기는 경우를 한 번도 만들지 않으면, 감기 코드의 UB는 Miri도 못 본다. 또한 Miri는 일반 실행보다 수십에서 수백 배 느리므로 큰 무작위 테스트를 그대로 돌리기 어렵다. 실전에서는 테스트의 반복 횟수를 `cfg!(miri)`로 줄인다.

```rust
let rounds = if cfg!(miri) { 50 } else { 2000 };
```

C 라이브러리 호출(FFI)이나 인라인 어셈블리는 해석할 수 없어 멈춘다. 그래서 Miri는 *좋은 입력을 만들어 주는 도구*와 짝을 이뤄야 한다. 그 짝이 퍼징이다.

#tip[
  Miri를 CI에 넣는 표준 방법: nightly 툴체인에 `miri` 구성 요소를 설치하고(`rustup +nightly component add miri`), `cargo +nightly miri test`를 돌린다. 여러 대상 아키텍처를 흉내 낼 수 있으므로 `--target`으로 빅 엔디언(`s390x-unknown-linux-gnu`)이나 32비트 대상을 지정해 엔디언·포인터 폭 가정을 함께 점검하는 것도 좋다. 이 책의 빌드 환경은 nightly Miri를 설치하지 않았으므로 Miri 실행 출력은 싣지 않는다.
]

== 퍼징: 기계가 반례를 찾게 하기

=== 무작위에서 커버리지 유도로

밀러의 1990년 퍼저는 순수한 무작위 문자열을 넣었다. 이런 *블랙박스 퍼징*은 단순하지만 깊은 분기에 닿기 어렵다. 예를 들어 입력의 첫 4바이트가 특정 매직 넘버여야 들어가는 분기는 무작위로 맞힐 확률이 $2^(-32)$이다.

2013년 미하우 잘레프스키(Michał Zalewski)가 공개한 *AFL*(american fuzzy lop)은 판을 바꿨다. 프로그램을 컴파일할 때 분기마다 작은 계측 코드를 심어, 어떤 입력이 *새로운 분기 쌍*을 밟았는지 기록한다. 새 분기를 밟은 입력은 *말뭉치*(corpus)에 저장해 다음 변이의 씨앗으로 쓴다. 이것이 *커버리지 유도 퍼징*(coverage-guided fuzzing)이다. 매직 넘버도 한 바이트씩 맞출 때마다(비교 연산이 바이트 단위로 쪼개져 있으면) 새 커버리지가 생기므로 점진적으로 뚫린다. LLVM의 *libFuzzer*는 같은 원리를 프로세스 안 함수 호출로 구현해 훨씬 빠르게 돌리고, Rust에서는 `cargo-fuzz`가 libFuzzer를, `afl.rs`가 AFL++을 감싼다.

#figure(image("/figures/ch79/fuzz-loop.svg", width: 94%), caption: [커버리지 유도 퍼징의 순환. 새 분기를 밟은 입력이 말뭉치로 되먹임되고, 실패한 입력은 축소기를 거쳐 최소 반례가 된다.])

=== 자료구조를 퍼징하는 법: 구조화된 입력

파서는 바이트열을 그대로 받으므로 퍼징하기 쉽다. 자료구조는 *연산열*을 받는다. 그래서 퍼저가 만든 바이트열을 연산열로 *해석*하는 층을 둔다. 실습 crate의 `decode`는 바이트 2개를 연산 하나로 읽는다.

```text
바이트열  00 41  01 07  02 ff  03 00
연산열    PushBack(0x41), PushFront(7), PopBack, PopFront
```

이 방식의 장점은 퍼저의 *변이*(비트 뒤집기, 덩어리 복사)가 연산열의 의미 있는 변이로 이어진다는 점이다. 바이트 하나를 바꾸면 연산 하나의 종류나 값이 바뀐다. Rust에서는 `arbitrary` 크레이트가 이 해석을 `#[derive(Arbitrary)]`로 자동화한다. `cargo-fuzz` 하네스는 보통 다음 모양이다.

```rust
#![no_main]
use libfuzzer_sys::fuzz_target;
use std::collections::VecDeque;

#[derive(arbitrary::Arbitrary, Debug)]
enum Op { PushBack(u8), PushFront(u8), PopBack, PopFront }

fuzz_target!(|input: (u8, Vec<Op>)| {
    let cap = (input.0 % 8) as usize + 1;
    let mut ring = RingBuf::with_capacity(cap);
    let mut model = VecDeque::new();
    for op in input.1 {
        // 같은 연산을 두 구현에 적용하고 결과를 비교한다.
        // 어긋나면 assert!로 패닉 → 퍼저가 충돌로 기록한다.
    }
});
```

=== 차분 퍼징과 신탁

퍼저가 "버그"를 알아차리려면 *신탁*(oracle), 즉 정답 판정 기준이 필요하다. 가장 약한 신탁은 *충돌*이다. 패닉, 세그멘테이션 오류, 새니타이저 보고가 여기에 속한다. 자료구조에서는 이것만으로 부족하다. 링 버퍼가 엉뚱한 원소를 돌려줘도 충돌은 없기 때문이다.

그래서 *차분 퍼징*(differential fuzzing)을 쓴다. 같은 연산열을 *믿을 만한 기준 구현*(모델)에 함께 적용하고 매 단계의 결과와 전체 내용을 비교한다. 이 장의 기준 모델은 표준 라이브러리 `VecDeque`에 용량 제한을 덧씌운 것이다. 모델은 느리고 단순해도 되지만 *명백히 맞아야* 한다. 이 장 crate의 `first_divergence`가 이 비교를 한다. 반환값뿐 아니라 연산마다 `snapshot`으로 전체 내용을 비교하므로, 값이 조용히 덮어써지는 버그도 바로 그 연산에서 잡는다.

차분 신탁의 다른 형태도 있다.
- *불변식 신탁*: 연산마다 `check_invariant()`를 부른다. 균형 트리의 높이 조건, 힙 순서, 해시 테이블의 탐사 연쇄 무결성 등.
- *왕복 신탁*: 직렬화한 뒤 역직렬화하면 원래와 같아야 한다.
- *변성 신탁*(metamorphic): 입력을 의미 보존 변환(원소에 같은 수 더하기, 순서 섞기)했을 때 결과가 예측 가능하게 바뀌어야 한다.
- *drop 계수 신탁*: 만들어진 값의 수와 drop된 값의 수가 같아야 한다(누수·이중 해제 탐지). 실습 crate의 `every_value_dropped_exactly_once` 테스트가 이것이다.

=== 반례 축소

퍼저가 찾은 실패 입력은 보통 길고 지저분하다. 수백 개 연산 중 버그와 관련된 것은 두세 개뿐이다. *축소*(shrinking, minimization)는 실패를 유지하면서 입력을 줄인다. 대표 알고리즘은 젤러(Andreas Zeller)의 *델타 디버깅*(delta debugging, 1999년 FSE, 2002년 TSE)이다. 입력을 $n$ 조각으로 나눠 한 조각씩 지워 보고, 지워도 실패가 유지되면 지운 상태를 받아들이고, 아무 조각도 지울 수 없으면 조각을 더 잘게 나눈다.

실습 crate의 `shrink`는 이 생각을 단순화했다. 덩어리 크기를 입력 길이에서 시작해 절반씩 줄이며 지울 수 있는 덩어리를 모두 지우고, 마지막에 값들을 0으로 단순화해 본다. `BuggyRing`에 대해 퍼저가 찾은 20개짜리 연산열은 다음 두 줄로 줄어든다(테스트 `fuzzer_finds_and_shrinks_bug`가 확인한다).

```text
[PushBack(0), PushFront(0)]
```

빈 버퍼에 하나 넣고, 앞에 하나 넣는다. `head`가 0이므로 버그판은 감지 않고 칸 0에 덮어쓴다. 사람이 단번에 이해할 수 있는 반례다.

#theorem("델타 디버깅의 성질")[
  실패 판정 함수가 입력의 부분열에 대해 단조(monotone)이면, 덩어리 크기를 1까지 줄이는 축소는 *1-최소*(1-minimal) 결과를 준다. 즉 결과에서 어떤 원소 하나를 지워도 더는 실패하지 않는다. 최악의 경우 판정 호출 횟수는 입력 길이 $n$에 대해 $O(n^2)$이다.
]

1-최소가 *가장 짧은* 반례를 뜻하지는 않는다. 원소 두 개를 동시에 지워야 더 짧아지는 경우도 있다. 가장 짧은 반례가 필요하면 뒤에서 볼 유계 전수 검사를 쓴다.

=== 퍼징과 새니타이저의 결합

퍼징은 입력을, 새니타이저와 Miri는 신탁을 준다. 실전에서는 `cargo fuzz`가 기본으로 AddressSanitizer를 켜고 빌드한다. 따라서 링 버퍼가 경계 밖에 쓰면 그 즉시 충돌로 잡힌다. 하지만 미초기화 읽기는 ASan이 못 잡는다. 그래서 퍼저가 모은 말뭉치를 *Miri로 재생*하는 것이 좋다. 말뭉치는 이미 커버리지가 높은 입력 모음이므로, 느린 Miri로 돌려도 짧은 시간에 넓은 경로를 덮는다.

#warning[
  퍼징의 결론은 늘 "이만큼 돌려서 못 찾았다"이다. 증명이 아니다. 퍼저가 분기 커버리지 100%에 도달해도 *경로*와 *값*의 조합은 다 덮지 못한다. 링 버퍼에서 "용량 7, `head` = 6, 감기는 `push_back`"이 필요한 버그는 분기 커버리지가 이미 꽉 찬 뒤에도 남아 있을 수 있다.
]

== loom: 스레드 순서를 전부 돌려 보기

=== 동시성 버그는 왜 테스트로 안 잡히나

54장과 55장에서 본 락·무잠금 자료구조의 버그는 *특정한 스레드 실행 순서*에서만 드러난다. 운영체제 스케줄러는 대부분 같은 순서를 고르므로, 위험한 순서는 수백만 번에 한 번 나올 수 있다. 테스트를 백 번 돌려 통과해도 운영 서버에서 한 달에 한 번 깨질 수 있다.

loom은 Tokio 프로젝트(칼 러셔, Carl Lerche)가 만든 Rust 동시성 *모델 검사기*다. 테스트 코드에서 `std::sync::atomic`, `std::thread`, `Mutex`를 `loom`의 같은 이름 타입으로 바꾸면, loom이 스케줄러 역할을 맡아 *가능한 모든 실행 순서*를 하나씩 돌린다. 실행 순서는 원자 연산과 락 같은 *동기화 지점*에서만 갈라진다고 보고, 그 지점마다 어떤 스레드를 다음에 돌릴지 분기한다.

#figure(image("/figures/ch79/loom-tree.svg", width: 94%), caption: [두 스레드가 각각 "읽고 더해서 쓰기"를 할 때의 실행 순서 나무. 여섯 순서 중 넷이 갱신 하나를 잃는다. loom은 이 나무를 깊이 우선으로 모두 돈다.])

```rust
#[test]
fn lost_update() {
    loom::model(|| {
        let len = Arc::new(AtomicUsize::new(0));
        let h: Vec<_> = (0..2).map(|_| {
            let len = len.clone();
            loom::thread::spawn(move || {
                let v = len.load(Ordering::Acquire);   // 분기점
                len.store(v + 1, Ordering::Release);   // 분기점
            })
        }).collect();
        for t in h { t.join().unwrap(); }
        assert_eq!(len.load(Ordering::Relaxed), 2);    // 실패하는 순서가 있다
    });
}
```

loom은 실패하는 순서를 찾으면 그 순서를 출력하고 재현할 수 있게 해 준다. `load`/`store`를 `fetch_add` 하나로 바꾸면 분기점이 스레드마다 하나가 되어 모든 순서에서 2가 나온다.

=== 메모리 순서까지 탐색한다

loom은 실행 순서뿐 아니라 C++11/Rust의 *약한 메모리 모델*도 흉내 낸다. `Relaxed`로 읽은 원자 변수는 다른 스레드의 "최신" 값이 아니라 수정 순서상 *허용되는 옛 값*을 볼 수 있다. loom은 각 `load`에서 허용되는 값들을 모두 시도한다. 그래서 `Release`/`Acquire`를 `Relaxed`로 잘못 바꾼 무잠금 큐가 "쓴 데이터를 다른 스레드가 못 보는" 실행을 실제로 만들어 보여 준다. 이 설계는 노리스와 뎀스키의 CDSChecker(Norris, Demsky, OOPSLA 2013) 논문에 바탕을 둔다.

=== 상태 폭발과 부분 순서 줄이기

스레드 $t$개가 각각 동기화 지점 $k$개를 가지면 실행 순서의 수는 다항 계수 $frac((t k)!, (k!)^t)$이다. $t = 2, k = 2$이면 6이지만 $t = 3, k = 5$면 756,756이다. 그래서 loom은 *동적 부분 순서 줄이기*(dynamic partial order reduction, DPOR, Flanagan과 Godefroid, POPL 2005)를 쓴다. 서로 다른 메모리를 만지는 두 연산은 순서를 바꿔도 결과가 같으므로 한 순서만 탐색한다. 그래도 loom 테스트는 *스레드 2–3개, 연산 몇 개*의 작은 시나리오로 짜야 한다. `LOOM_MAX_PREEMPTIONS` 환경 변수로 선점 횟수를 묶어 탐색을 더 줄일 수도 있다. 대부분의 동시성 버그는 선점 두세 번 안에서 드러난다는 경험칙에 기댄 것이다.

#warning[
  loom은 `loom::` 타입으로 바꾼 동기화만 본다. `std::sync`를 직접 쓴 코드나 운영체제 호출은 탐색 대상이 아니다. 그래서 라이브러리는 보통 `#[cfg(loom)]`으로 `loom::sync`와 `std::sync`를 바꿔 끼우는 얇은 층을 둔다. 또한 loom은 `SeqCst` 연산을 완전히 모델링하지 못하는 부분이 있다고 문서에 밝힌다. 검사기의 가정을 읽지 않고 "loom을 통과했다"고 말하면 안 된다.
]

== Kani: 모든 입력을 기호로 다루기

=== 유계 모델 검사

퍼징이 입력을 *하나씩* 만들어 본다면, *모델 검사*(model checking)는 입력을 *기호*로 두고 모든 값을 한꺼번에 다룬다. Kani는 AWS가 공개한 Rust용 *유계 모델 검사기*로, Rust 코드를 C 검증 도구 CBMC(Clarke, Kroening, Lerda, TACAS 2004)의 입력으로 번역한다. CBMC는 프로그램의 루프를 정해진 횟수만큼 *펼치고*(unwind), 전체 실행을 하나의 거대한 논리식으로 바꾼 뒤, SAT/SMT 풀이기로 "단언이 깨지는 입력이 존재하는가"를 묻는다. 풀이기가 "없다"고 답하면, *그 유계 안에서는* 모든 입력에 대해 단언이 성립한다는 *증명*이 된다. "있다"고 답하면 구체적인 반례 입력을 준다.

Kani 하네스는 테스트와 비슷하게 생겼다.

```rust
#[cfg(kani)]
#[kani::proof]
#[kani::unwind(6)]
fn ring_matches_model() {
    let cap: usize = kani::any();
    kani::assume(cap >= 1 && cap <= 3);
    let mut r = RingBuf::with_capacity(cap);
    let mut m = Model::new(cap);
    for _ in 0..4 {
        let op: u8 = kani::any();     // 임의의 연산
        let v: u8 = kani::any();      // 임의의 값
        match op % 4 {
            0 => assert_eq!(r.push_back(v).is_ok(), m.push_back(v)),
            1 => assert_eq!(r.push_front(v).is_ok(), m.push_front(v)),
            2 => assert_eq!(r.pop_back(), m.pop_back()),
            _ => assert_eq!(r.pop_front(), m.pop_front()),
        }
    }
}
```

`kani::any()`는 "아무 값이나"를 뜻하는 기호 값이다. 이 하네스는 용량 1–3, 길이 4인 *모든* 연산열과 *모든* 바이트 값(256가지)에 대해 결과가 모델과 같은지 확인한다. 이 경우의 수는 $3 times (4 times 256)^4 approx 3.3 times 10^12$이다. 열거로는 어림없는 크기지만, 풀이기는 대칭과 구조를 이용해 실용적인 시간 안에 끝내는 경우가 많다. 더불어 Kani는 사용자가 쓰지 않은 단언도 자동으로 검사한다. 산술 넘침, 경계 밖 인덱스, 널 역참조, 그리고 `unsafe` 안의 포인터 유효성 일부다.

=== 유계 전수 검사: Kani를 흉내 내기

이 책의 빌드 환경에는 Kani가 없으므로, 실습 crate의 `bounded.rs`는 같은 생각을 *열거*로 흉내 낸다. 연산 알파벳을 다섯 개(`PushBack(1)`, `PushBack(2)`, `PushFront(3)`, `PopBack`, `PopFront`)로 줄이고, 길이 $0$부터 $k$까지의 연산열을 *모두* 모델과 비교한다. 경우의 수는 $sum_(j=0)^k 5^j = frac(5^(k+1) - 1, 4)$이다.

#figure(
  table(
    columns: (auto, auto, auto),
    stroke: tbl-stroke,
    fill: tbl-fill,
    align: center,
    [*최대 길이 $k$*], [*연산열 수*], [*의미*],
    [2], [31], [`BuggyRing`의 최단 반례(길이 2)를 찾기에 충분],
    [4], [781], [용량 3을 한 번 채우고 감기 시작],
    [6], [19,531], [실습 crate의 `bounded_exhaustive_ok` 테스트],
    [10], [12,207,031], [열거로는 무거워지기 시작],
  ),
  caption: [유계 전수 검사의 규모. 길이가 하나 늘 때마다 다섯 배가 된다.],
)

전수 검사는 길이 순서로 돌므로 *처음 찾은 반례가 가장 짧은 반례*다. `bounded_finds_shortest_bug` 테스트가 `BuggyRing`에서 길이 2 반례를 찾는 것을 확인한다. 값의 알파벳을 줄인 근거는 *데이터 독립성*(data independence)이다. 링 버퍼의 제어 흐름은 원소 값에 따라 갈라지지 않으므로, 순서를 구분할 수 있는 서로 다른 값 몇 개면 모든 값에 대한 행동을 대표한다. 이 논증이 깨지는 자료구조(예: 값에 따라 갈라지는 정렬 트리)라면 값 알파벳도 늘려야 한다.

=== 작은 범위 가설

유계 검사가 쓸모 있는 이유는 경험적 관찰 하나에 있다. *대부분의 버그는 작은 반례를 가진다.* 대니얼 잭슨(Daniel Jackson)은 Alloy 도구를 설계하며 이를 *작은 범위 가설*(small scope hypothesis)이라 불렀다. 링 버퍼의 감기 버그는 용량 1–2에서 이미 드러나고, 해시 테이블의 삭제 표시 버그는 버킷 2–3개에서 드러난다. 그래서 "용량 3, 길이 6까지 전부"는 "용량 1000, 무작위 백만 번"보다 강한 경우가 많다. 다만 가설일 뿐이다. 정수 넘침처럼 *큰 값*에서만 나는 버그는 작은 범위가 못 잡는다. 이런 버그는 Kani의 기호 값(`usize` 전체 범위)이 잡는다.

== 형식 검증된 자료구조

=== 명세와 증명

검증의 마지막 단계는 *유계 없는* 증명이다. 자료구조의 각 연산에 *명세*(specification)를 붙이고, 코드가 명세를 만족함을 기계가 확인하는 증명을 쓴다. 명세의 기본 틀은 호어(C. A. R. Hoare)가 1969년 _CACM_ 논문 "An Axiomatic Basis for Computer Programming"에서 제시한 *호어 삼중쌍*이다.

$ {P} space C space {Q} $

사전 조건 $P$가 성립하는 상태에서 명령 $C$를 실행하면 끝난 뒤 사후 조건 $Q$가 성립한다는 뜻이다. 링 버퍼의 `push_back`이라면 다음과 같다.

```text
{ 추상 내용 = s,  |s| < cap,  INV }
    r.push_back(v)
{ 추상 내용 = s ++ [v],  INV,  반환 = Ok }
```

여기서 *추상 내용*(abstract state)은 구체적인 `buf`·`head`·`len`을 수학적 수열로 해석한 값이다. 이 해석 함수 $alpha("buf", "head", "len") = ["buf"[("head" + i) mod "cap"] | 0 <= i < "len"]$를 *추상화 함수*(abstraction function)라 하며, 차분 테스트의 `snapshot`이 바로 그것을 실행 가능한 코드로 만든 것이다. 테스트와 증명은 같은 명세를 서로 다른 강도로 확인할 뿐이다.

=== 분리 논리와 포인터 자료구조

연결 리스트나 트리처럼 포인터로 엮인 구조에서는 "이 노드를 고쳐도 저 노드는 그대로인가"가 늘 문제다. 레이놀즈(John C. Reynolds)와 오헌(Peter O'Hearn) 등이 2000년 전후에 정립한 *분리 논리*(separation logic)는 힙을 *겹치지 않는 조각*으로 나눠 말하는 연산자 $P * Q$("$P$인 힙과 $Q$인 힙이 따로 있다")를 도입했다. 그러면 리스트를 다음처럼 귀납적으로 정의할 수 있다.

$ "list"(p, []) = (p = "null") $
$ "list"(p, x :: s) = exists q. space p |-> (x, q) * "list"(q, s) $

$*$ 덕분에 "리스트의 머리 노드를 고치는 연산은 꼬리 리스트에 영향을 주지 않는다"는 *틀 규칙*(frame rule)이 공짜로 따라온다. 흥미롭게도 Rust의 소유권은 분리 논리와 아주 닮았다. `&mut T`는 "이 힙 조각은 나만 가진다"는 분리 논리의 소유권 주장을 타입으로 만든 것이다. 그래서 안전한 Rust 코드는 분리 논리 증명의 상당 부분을 타입 검사기가 이미 해 둔 셈이다.

=== RustBelt: 안전한 API가 건전함을 증명하기

*RustBelt*(Jung, Jourdan, Krebbers, Dreyer, POPL 2018)는 Rust 타입 시스템의 의미를 분리 논리 프레임워크 Iris로 정의하고, Coq 증명 보조기로 다음을 증명했다. 안전한 Rust 코드는 UB를 일으키지 않는다. 그리고 `Arc`, `Rc`, `Cell`, `RefCell`, `Mutex`, `RwLock` 같은 표준 라이브러리의 `unsafe` 구현이 *건전하다*, 즉 그 안전한 API를 어떻게 써도 UB가 없다. 이 작업 중에 실제 표준 라이브러리 버그(`MutexGuard`의 `Sync` 구현 결함)를 찾아 고친 것으로도 유명하다. 이 장 첫머리에서 정의한 "건전성"을 수학적으로 정식화한 것이 RustBelt다.

=== Rust 검증 도구들

#figure(
  table(
    columns: (auto, auto, 1fr),
    stroke: tbl-stroke,
    fill: tbl-fill,
    align: left,
    [*도구*], [*방식*], [*특징*],
    [Prusti], [Viper 백엔드, 분리 논리 기반], [Rust 주석으로 사전·사후 조건을 쓴다(ETH 취리히, OOPSLA 2019)],
    [Creusot], [Why3로 번역, 예언 변수], [가변 빌림을 "끝날 때의 값" 예언으로 다룬다],
    [Aeneas], [순수 함수형 모델로 번역], [Lean 등 증명 보조기에서 증명],
    [Verus], [SMT(Z3) 기반, 선형 고스트 타입], [시스템 코드 규모의 검증을 목표로 한다(OOPSLA 2023)],
    [Kani], [유계 모델 검사(CBMC)], [완전 자동, 유계 안에서만 증명],
  ),
  caption: [Rust 코드를 검증하는 주요 도구.],
)

Verus 스타일로 링 버퍼 `push_back`의 명세를 쓰면 대략 다음 모양이 된다(문법은 단순화했다).

```rust
spec fn view(&self) -> Seq<T> {
    Seq::new(self.len, |i| self.buf[(self.head + i) % self.cap()])
}
fn push_back(&mut self, v: T) -> (r: Result<(), T>)
    requires old(self).inv()
    ensures self.inv(),
        old(self).view().len() < old(self).cap()
            ==> r.is_ok() && self.view() == old(self).view().push(v),
{ ... }
```

=== 검증된 자료구조의 현재

형식 검증은 더 이상 장난감 예제에만 머물지 않는다.
- *seL4*(Klein 외, SOSP 2009): C로 쓴 마이크로커널 전체의 기능적 정확성을 Isabelle/HOL로 증명했다. 커널 안의 연결 리스트, 능력(capability) 트리, 스케줄러 큐가 모두 증명 대상이다.
- *CompCert*(Leroy, CACM 2009): 검증된 C 컴파일러. 레지스터 할당의 간섭 그래프, 맵 자료구조가 Coq 안에서 증명되었다.
- *검증된 균형 트리*: 앤드루 아펠(Andrew Appel)은 Coq로 효율적인 레드–블랙 트리를 검증해 2011년 보고서로 냈고, Coq 표준 라이브러리의 `FMap`·`MSet`은 AVL 트리 기반의 검증된 유한 맵·집합을 제공한다.
- *IronFleet*(Hawblitzel 외, SOSP 2015)와 *VeriBetrKV*(OSDI 2020): 분산 키–값 저장소와 $B^epsilon$-트리 기반 저장 엔진을 Dafny로 검증했다.

공통된 교훈은 *증명 비용이 코드의 몇 배*라는 것이다. seL4는 수천 줄의 C에 대해 수십만 줄 규모의 증명을 썼다. 그래서 실무는 위험이 큰 작은 핵심(할당자, 링 버퍼, 무잠금 큐, 암호 원시 연산)에 증명을, 나머지에는 퍼징과 Miri를 쓰는 *계층 전략*을 택한다.

#figure(image("/figures/ch79/spectrum.svg", width: 94%), caption: [검증 도구의 사다리. 위로 갈수록 보장이 강해지고 비용도 커진다. 한 도구로 끝내지 말고 위험에 맞춰 층을 쌓는다.])

#figure(
  table(
    columns: (auto, auto, auto, auto, auto),
    stroke: tbl-stroke,
    fill: tbl-fill,
    align: left,
    [*도구*], [*입력 범위*], [*신탁*], [*결론의 성격*], [*자동화*],
    [단위 테스트], [사람이 고른 것], [단언], [사례 확인], [완전],
    [퍼징], [기계가 찾은 많은 입력], [충돌·차분·새니타이저], [반례 발견], [완전],
    [Miri], [실행된 경로], [UB 정의 전체], [그 경로의 UB 부재], [완전],
    [loom], [작은 시나리오의 모든 순서], [단언·경합], [그 시나리오의 증명], [완전],
    [Kani], [유계 안 모든 입력], [단언·자동 검사], [유계 증명], [거의 완전],
    [Verus 등], [모든 입력], [명세], [무조건 증명], [사람이 증명 작성],
  ),
  caption: [검증 도구별 결론의 강도.],
)

== Rust로 구현하기

#lab("unsafe 링 버퍼와 검증 도구 상자")[
  `code/crates/ch79-audit`는 외부 의존성 없이 표준 라이브러리만으로 구현한다.

  - `ring.rs`: `Box<[MaybeUninit<T>]>` 위의 고정 용량 양끝 큐. 안전 불변식 세 줄과 모든 `unsafe` 블록의 `SAFETY` 주석.
  - `fuzz.rs`: 바이트열 → 연산열 해석기, `VecDeque` 기준 모델, 일부러 버그를 심은 `BuggyRing`, 차분 비교기 `first_divergence`, 반례 축소기 `shrink`, 결정적 난수 생성기.
  - `bounded.rs`: 길이 $k$ 이하 모든 연산열을 검사하는 유계 전수 검사기.
]

=== 감사 대상

#code-file("/code/crates/ch79-audit/src/ring.rs")

=== 차분 퍼저와 축소기

`Deque` 트레이트 하나로 진짜 구현, 기준 모델, 버그판을 같은 방식으로 다룬다. 이 장에서 퍼저는 `cargo-fuzz` 대신 결정적 난수(xorshift64\*)로 바이트열을 만들어 쓴다. 커버리지 되먹임은 없지만 해석·비교·축소의 구조는 실제 퍼징 하네스와 같다. 같은 `decode`와 `first_divergence`를 `fuzz_target!` 안에 그대로 넣으면 libFuzzer 하네스가 된다.

#code-file("/code/crates/ch79-audit/src/fuzz.rs")

=== 유계 전수 검사

`code`를 5진수로 읽어 연산열 하나를 만든다. 길이 순으로 돌기 때문에 처음 찾은 반례가 가장 짧다.

#code-file("/code/crates/ch79-audit/src/bounded.rs")

=== 테스트

`lib.rs`의 테스트는 이 장의 도구들을 하나씩 적용한다.
- `edge_cases`: 용량 0과 1. 용량 0에서 `phys`의 나머지 연산이 0으로 나누기가 되지 않도록 모든 경로가 먼저 `len`과 용량을 비교하는지 확인한다.
- `random_ops_match_vecdeque`: 용량 1–7, 연산 32개짜리 무작위 연산열 2,000개를 `VecDeque` 모델과 차분 비교한다.
- `bounded_exhaustive_ok`: 용량 3에서 길이 6 이하 19,531개 연산열 전부가 모델과 같다.
- `bounded_finds_shortest_bug`, `fuzzer_finds_and_shrinks_bug`: 같은 버그를 두 방법으로 찾는다. 퍼저는 20개 연산의 반례를 두 개로 줄인다.
- `every_value_dropped_exactly_once`: drop 횟수를 세는 값으로 누수와 이중 해제를 동시에 검사한다. 가득 찬 버퍼가 `Err(v)`로 돌려준 값, 꺼낸 값, 버퍼와 함께 사라지는 값이 모두 정확히 한 번씩 drop되어야 한다.

#code-file("/code/crates/ch79-audit/src/lib.rs")

=== 실행 결과

```text
$ ./scripts/ctest.sh ch79-audit
running 6 tests
......
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

#tip[
  이 테스트들을 Miri로 돌리면 `every_value_dropped_exactly_once`와 `random_ops_match_vecdeque`가 `unsafe` 세 블록을 모든 감기 상태에서 실행하므로, INV2를 어기는 수정을 하면 Miri가 미초기화 읽기로 즉시 멈춘다. 반복 횟수는 `cfg!(miri)`로 줄이는 것이 좋다. 연습문제 6에서 직접 해 본다.
]

== 실전 사례

#case("AWS")[
  *문제.* AWS는 서버리스 서비스를 받치는 가상 머신 모니터 Firecracker와 QUIC 프로토콜 구현 s2n-quic을 Rust로 만들었다. 둘 다 신뢰할 수 없는 입력(게스트 VM의 장치 요청, 인터넷의 패킷)을 받는 경계에 있으므로, 그 안의 버퍼·링·파서 자료구조에 숨은 단 하나의 경계 버그가 격리를 깰 수 있다.

  *시도.* AWS는 자체 개발한 Kani를 이 코드에 적용했다. 단위 테스트를 Kani 하네스로 바꿔 `kani::any()`로 입력을 기호화하고, 가상 I/O 장치의 큐 처리나 패킷 버퍼 처리 같은 작은 핵심 함수에 대해 "패닉 없음, 산술 넘침 없음, 인덱스가 경계 안"을 증명했다. s2n-quic은 같은 하네스를 `bolero`라는 프레임워크로 묶어, 같은 코드를 퍼저와 Kani 양쪽에서 돌린다. 퍼저는 빠르게 넓게, Kani는 느리지만 빠짐없이 덮는다.

  *결과.* AWS 공식 블로그와 Kani 문서는 이 과정에서 테스트로는 드러나지 않던 경계 버그를 찾아 고쳤다고 보고한다. 2024년에는 AWS가 Rust 재단과 함께 *Rust 표준 라이브러리 검증 챌린지*를 열어, 표준 라이브러리의 `unsafe` 함수들에 계약(contract)을 붙이고 Kani 등 도구로 증명하는 공개 과제를 내놓았다. 표준 라이브러리 자료구조의 `unsafe`를 하나씩 정식 증명으로 바꾸려는 시도다.

  *교훈.* 검증 도구를 도입하는 가장 현실적인 길은 *기존 테스트를 하네스로 바꾸는 것*이다. 테스트와 증명이 같은 명세를 공유하면 비용이 크게 줄어든다.
]

#case("Google")[
  구글은 2016년 *OSS-Fuzz*를 열어 주요 오픈 소스 프로젝트를 무료로 상시 퍼징하기 시작했다. 프로젝트가 하네스와 빌드 스크립트만 올리면, 구글의 클러스터가 libFuzzer·AFL++·Honggfuzz와 ASan·MSan·UBSan 조합으로 쉬지 않고 돌리고, 찾은 충돌을 축소·중복 제거해 버그 추적기에 비공개로 올린다. 고쳐지면 공개한다. Rust 크레이트도 `cargo-fuzz` 하네스로 참여한다. OSS-Fuzz는 퍼징의 효과가 *돌린 시간*에 크게 좌우된다는 사실을 산업 규모로 보여 줬다. 개발자가 한 번 돌려 보고 끝내는 퍼징과, 말뭉치를 쌓으며 몇 년씩 도는 퍼징은 전혀 다른 수준의 커버리지에 닿는다. 최근에는 대형 언어 모델로 하네스를 자동 생성해 커버리지를 넓히는 실험도 공개했다.
]

#paper("RustBelt: Securing the Foundations of the Rust Programming Language")[
  Ralf Jung, Jacques-Henri Jourdan, Robbert Krebbers, Derek Dreyer. POPL 2018. Rust의 타입을 Iris 분리 논리 안의 *의미 술어*로 해석하고, 안전한 코드가 UB를 일으키지 않음과 표준 라이브러리 `unsafe` 구현들의 건전성을 Coq로 기계 검증했다. "unsafe 코드가 안전한 API를 지킨다"는 비공식적인 약속을 처음으로 증명 가능한 명제로 바꿨다는 데 의의가 있다.
]

#paper("Stacked Borrows와 Tree Borrows")[
  Ralf Jung, Hoang-Hai Dang, Jeehoon Kang(강지훈, KAIST), Derek Dreyer, "Stacked Borrows: An Aliasing Model for Rust", POPL 2020. Neven Villani, Johannes Hostert, Derek Dreyer, Ralf Jung, "Tree Borrows", PLDI 2025. 두 논문은 Rust 참조의 별칭 규칙을 *실행 가능한 동적 검사*로 정의해, 컴파일러 최적화의 정당성을 증명하는 동시에 Miri가 그 위반을 실제 코드에서 잡을 수 있게 했다. Tree Borrows는 Stacked Borrows가 거부하던 실전 패턴 상당수를 받아들이면서도 주요 최적화를 정당화한다.
]

#paper("Rudra: Finding Memory Safety Bugs in Rust at the Ecosystem Scale")[
  Yechan Bae, Youngsuk Kim, Ammar Askar, Jungwon Lim, Taesoo Kim(김태수). SOSP 2021. 조지아 공대 연구진이 Rust 컴파일러의 중간 표현을 정적으로 분석해, `unsafe` 코드에서 반복되는 세 가지 불건전 패턴(패닉 안전성 결함, 상위 호출자에 대한 잘못된 가정, 잘못된 `Send`/`Sync` 전파)을 찾아내는 도구를 만들었다. crates.io 전체를 훑어 표준 라이브러리를 포함한 다수의 버그와 RustSec 권고를 이끌어 냈다. 이 장의 감사 체크리스트에서 "패닉"과 "스레드" 항목이 바로 이 세 패턴이다.
]

== 안전과 신뢰

검증 도구 자체도 공격 대상이자 실패 원인이 된다. 이 절은 "검증했다"는 말이 무너지는 방식을 모은다.

#security[
  *명세가 틀리면 증명도 틀린다.* 형식 검증은 "코드가 명세를 만족한다"를 증명할 뿐, 명세가 *원하는 것*인지는 증명하지 않는다. 링 버퍼의 사후 조건에서 `self.view() == old.view().push(v)`를 빼먹으면, 아무 일도 하지 않는 `push_back`도 증명을 통과한다. 명세 자체를 *사람이 감사*해야 하고, 명세로부터 테스트를 만들어 직관과 맞는지 확인해야 한다.
]

#security[
  *유계와 가정의 함정.* Kani의 `unwind(6)`이나 `kani::assume(cap <= 3)`은 증명 범위를 제한한다. 범위 밖에서 나는 버그(용량 × 원소 크기의 넘침)는 보이지 않는다. 퍼저의 `decode`가 특정 연산을 만들 수 없게 짜여 있으면(예: 값의 범위를 `% 16`으로 자르면) 그 연산 경로는 영원히 시험되지 않는다. 가정 하나하나를 *위협 모델*로 적어 두어야 한다.
]

#security[
  *검사기를 속이는 코드.* `#[cfg(miri)]`나 `#[cfg(kani)]`로 검사 중일 때만 다른 경로를 타는 코드는, 의도가 없더라도 검사 결과를 무의미하게 만든다. 반복 횟수 조절 외의 목적으로 이런 분기를 쓰지 않는다. 의존성 공급망 공격도 같다. 빌드 스크립트(`build.rs`)나 절차적 매크로가 검증 환경을 감지해 행동을 바꿀 수 있으므로, 검증한 바이너리와 배포한 바이너리가 같은지(재현 가능 빌드) 확인한다.
]

#security[
  *퍼징 하네스가 여는 공격 면.* 퍼징 중 발견한 충돌 입력과 말뭉치는 그 자체로 *익스플로잇 재료*다. 고치기 전에 공개 저장소에 올리면 제로데이를 배포하는 셈이다. OSS-Fuzz가 버그를 수정될 때까지 비공개로 두는 이유다. 또한 퍼저가 만든 입력이 디스크나 네트워크를 건드리는 하네스는 격리된 환경에서만 돌린다.
]

#security[
  *unsafe 예산.* 큰 프로젝트에서는 `#![forbid(unsafe_code)]`를 기본으로 하고, `unsafe`가 필요한 모듈만 예외로 둔다. `cargo-geiger`로 의존성 트리의 `unsafe` 사용량을 측정하고, `cargo-vet`이나 `cargo-crev`로 누가 어느 버전을 감사했는지 기록한다. *감사되지 않은 unsafe가 어디에 몇 줄 있는가*가 보안 지표가 된다.
]

== 요약

- `unsafe`는 규칙을 끄는 것이 아니라 *책임자를 바꾸는* 것이다. unsafe 자료구조는 *건전*해야 한다. 안전한 API를 어떻게 불러도 UB가 없어야 한다.
- 감사의 핵심은 *안전 불변식*을 글로 적고 모든 `unsafe` 블록을 그 불변식만으로 정당화하는 `SAFETY` 주석이다. 패닉 경로, 악의적 트레이트 구현, ZST, 넘침, `Send`/`Sync`를 따로 점검한다.
- Miri는 추상 기계 위에서 MIR를 해석해 미초기화 읽기, 해제 후 사용, 별칭 위반(Stacked/Tree Borrows), 데이터 경합을 잡는다. 실행된 경로만 본다.
- 퍼징은 입력을 기계가 찾게 한다. 자료구조는 바이트열을 연산열로 해석하고 기준 모델과 *차분 비교*하며, 실패 입력은 *델타 디버깅*으로 1-최소 반례로 줄인다.
- loom은 작은 동시성 시나리오의 모든 실행 순서와 약한 메모리 모델의 허용 값을 DPOR로 줄여 가며 전수 탐색한다.
- Kani는 입력을 기호로 두고 CBMC와 SAT/SMT로 *유계 안 모든 입력*을 증명한다. 작은 범위 가설이 그 실용성을 받친다.
- 호어 논리, 분리 논리, RustBelt, Verus 같은 형식 검증은 무조건 증명을 주지만 비용이 크다. 위험한 작은 핵심에 증명을, 나머지에 퍼징과 Miri를 쓰는 계층 전략이 실무의 답이다.

#exercises(
  [`RingBuf`의 안전 불변식 INV1–INV3 가운데 `push_front`가 의존하는 것과 다시 성립시키는 것을 각각 적어라. 용량이 0일 때 `push_front`가 0으로 나누기를 하지 않는 이유도 설명하라.],
  [두 스레드가 각각 동기화 지점 3개를 가질 때 가능한 실행 순서의 수를 구하라. 스레드 3개, 각각 3개라면?],
  [다음 중 *불건전한* API를 고르고 이유를 써라. (가) 인덱스를 검사하지 않는 `pub unsafe fn get_unchecked`, (나) 인덱스를 검사하지 않는 `pub fn get_fast`, (다) `Ord`가 일관되지 않으면 결과가 틀리는 정렬 함수.],
  [`shrink`가 1-최소 결과를 주지만 가장 짧은 반례를 주지 않는 실패 판정 함수의 예를 만들어라.],
  [`BuggyRing`의 버그를 `push_front` 대신 `pop_front`에 심어(`head`를 감지 않음) `bounded_finds_shortest_bug`가 찾는 최단 반례의 길이를 예측하고, 테스트로 확인하라.],
  [(코딩) `cfg!(miri)`를 써서 `random_ops_match_vecdeque`의 반복 횟수를 줄이고, nightly Miri가 있는 환경에서 `cargo +nightly miri test`를 돌려라. 그런 다음 `pop_back`의 `self.len -= 1`과 `phys` 계산의 순서를 바꿔 Miri가 보고하는 오류를 기록하라.],
  [(코딩) `RingBuf`에 용량을 두 배로 늘리는 `grow`를 추가하라. 감긴 원소를 새 버퍼로 옮기는 `unsafe` 코드에 SAFETY 주석을 달고, CVE-2018-1000657과 같은 종류의 실수를 차분 퍼저가 잡는지 확인하라.],
  [(코딩) `fuzz.rs`의 연산 알파벳에 `Clear`와 `Get(i)`를 추가하고, `every_value_dropped_exactly_once`가 `Clear` 경로에서도 drop 횟수를 지키는지 검사하라.],
  [loom 문서의 예제를 참고해 54장의 티켓 락을 loom 테스트로 감싸라. `serving.fetch_add`를 `Relaxed`로 바꿨을 때 loom이 찾는 실행 순서를 설명하라.],
  [(서술) 팀의 unsafe 자료구조 열 개 가운데 세 개에만 형식 검증 예산이 있다. 어떤 기준으로 고를지, 나머지는 어떤 도구 조합으로 지킬지 위협 모델과 함께 제안하라.],
)

=== 더 읽을거리

- The Rustonomicon(Rust 공식 문서): `unsafe`, 미초기화 메모리, `Vec` 직접 구현.
- Miri 저장소(github.com/rust-lang/miri)의 README와 플래그 설명.
- R. Jung 외, "Stacked Borrows", POPL 2020. N. Villani 외, "Tree Borrows", PLDI 2025.
- R. Jung 외, "RustBelt", POPL 2018. R. Jung, _Understanding and Evolving the Rust Programming Language_, 박사 학위 논문, 자를란트 대학교, 2020.
- B. P. Miller, L. Fredriksen, B. So, "An Empirical Study of the Reliability of UNIX Utilities", _CACM_ 33(12), 1990.
- A. Zeller, R. Hildebrandt, "Simplifying and Isolating Failure-Inducing Input", _IEEE TSE_ 28(2), 2002.
- B. Norris, B. Demsky, "CDSChecker: Checking Concurrent Data Structures Written with C/C++ Atomics", OOPSLA 2013. loom 문서(docs.rs/loom).
- C. Flanagan, P. Godefroid, "Dynamic Partial-Order Reduction for Model Checking Software", POPL 2005.
- E. Clarke, D. Kroening, F. Lerda, "A Tool for Checking ANSI-C Programs", TACAS 2004. Kani 문서(model-checking.github.io/kani).
- C. A. R. Hoare, "An Axiomatic Basis for Computer Programming", _CACM_ 12(10), 1969. J. C. Reynolds, "Separation Logic: A Logic for Shared Mutable Data Structures", LICS 2002.
- G. Klein 외, "seL4: Formal Verification of an OS Kernel", SOSP 2009. A. Lattuada 외, "Verus: Verifying Rust Programs using Linear Ghost Types", OOPSLA 2023.
- Y. Bae 외, "Rudra", SOSP 2021. D. Jackson, _Software Abstractions_, MIT Press(작은 범위 가설).
- AWS 오픈 소스 블로그의 Kani 관련 글, Google OSS-Fuzz 문서(google.github.io/oss-fuzz).
- 다음 장: 무결성과 프라이버시를 지키는 구조.
