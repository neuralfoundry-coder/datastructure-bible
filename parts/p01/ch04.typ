#import "/theme/template.typ": *

= 데이터 구조를 위한 Rust

#objectives(
  [소유권(ownership), 이동(move), 빌림(borrowing)의 규칙을 말하고, 이 규칙이 자료구조의 모양을 어떻게 제한하는지 설명한다.],
  [`Box`, `Rc`, `Weak`, `RefCell`, `Cell`, `Arc`, `Mutex`가 각각 어떤 소유 관계를 표현하는지 구분하고 알맞은 것을 고른다.],
  [수명(lifetime) 매개변수가 반복자와 빌린 뷰에서 왜 필요한지 이해하고, 반복자 세 종류(`iter`, `iter_mut`, `into_iter`)를 직접 구현한다.],
  [`unsafe`가 허용하는 다섯 가지 일을 알고, `NonNull`과 `std::alloc`으로 원시 버퍼를 만들며 안전 불변식(safety invariant)을 문서로 적는다.],
  [포인터 대신 인덱스로 잇는 아레나(arena)와 세대 번호(generation)를 구현해 해제 후 사용 문제를 피한다.],
  [제네릭 컬렉션의 API를 표준 라이브러리 관례(`Default`, `FromIterator`, `IntoIterator`, `Deref`)에 맞춰 설계한다.],
  [Rust 자료구조가 누수, 패닉, 정의되지 않은 동작(UB), 스택 넘침으로 무너지는 방식과 방어법을 안다.],
)

#history[
  2006년, 모질라(Mozilla)에서 일하던 프로그래머 그레이던 호어(Graydon Hoare)는 아파트로 돌아왔다가 엘리베이터가 또 고장 난 것을 보았다. 21층까지 계단을 오르며 그는 투덜거렸다. 엘리베이터 제어 소프트웨어가 C나 C++로 짜여 있다면 메모리 오류 하나로 멈춘 것일지도 모른다고. 그는 그날 밤 개인 프로젝트로 새 언어를 만들기 시작했다. 이 이야기는 호어 자신이 여러 인터뷰에서 들려준 일화로 널리 알려져 있다. 이름은 녹병균(rust fungus)에서 따왔다고 한다. 끈질기게 살아남는 생물이다.

  모질라는 2009년부터 이 언어를 공식 후원했고, 브라우저 엔진 서보(Servo)를 Rust로 짜면서 언어를 다듬었다. 2015년 5월 15일 Rust 1.0이 나왔다. 1.0의 핵심 약속은 단순했다. "가비지 컬렉터 없이도 메모리 안전을 보장한다." 그 비결이 소유권과 빌림 검사기(borrow checker)다.

  재미있게도, Rust를 처음 배우는 사람이 가장 많이 부딪히는 벽이 바로 이 책의 주제인 자료구조다. "이중 연결 리스트 하나 짜는 데 왜 이렇게 힘든가?"라는 질문은 Rust 커뮤니티의 오래된 농담이 되었고, 아리아 베잉게스너(Aria Beingessner)는 아예 『Learning Rust With Entirely Too Many Linked Lists』라는 온라인 책을 썼다. 이 장은 그 벽을 넘는 지도다. 이 책의 나머지 모든 장이 여기서 배운 도구로 자료구조를 짠다.
]

#easy[
  도서관에서 책을 빌리는 장면을 떠올려 보자. 책에는 *주인*이 딱 한 명 있다. 도서관이다. 여러분은 책을 빌릴 수 있다. 빌리는 방법은 두 가지다.

  - *열람실에서 보기*: 여러 사람이 동시에 같은 책을 펼쳐 놓고 읽을 수 있다. 단, 아무도 책에 낙서하면 안 된다. 이것이 *공유 빌림*(`&T`)이다.
  - *대출해서 집에 가져가기*: 한 사람만 가져갈 수 있다. 가져간 사람은 밑줄을 그어도 된다. 그 사이 다른 사람은 그 책을 볼 수 없다. 이것이 *가변 빌림*(`&mut T`)이다.

  그리고 반납일이 있다. 빌린 책은 반드시 도서관이 문을 닫기(주인이 사라지기) 전에 돌려줘야 한다. 이것이 *수명*이다. 도서관이 책을 폐기했는데 누군가 그 책을 아직 들고 있다고 주장하면 큰일이 난다. C 언어에서는 이런 일이 실제로 일어나며, 이것을 *해제 후 사용*(use-after-free)이라 부른다. Rust의 사서(컴파일러)는 대출 장부를 꼼꼼히 확인해서 이런 일이 아예 생기지 않게 한다.

  책 한 권을 여러 동아리가 *함께 소유*하고 싶을 때도 있다. 그럴 때는 "공동 소유 명부"를 만든다. 명부에 이름이 하나도 남지 않으면 책을 버린다. 이것이 `Rc`(참조 카운트)다.
]

== 왜 자료구조에서 Rust가 어려운가

자료구조는 본질적으로 *포인터의 그물*이다. 연결 리스트는 노드가 다음 노드를 가리키고, 트리는 부모가 자식을, 때로는 자식이 부모를 가리킨다. 그래프는 아무 노드나 아무 노드를 가리킨다. C에서는 이 그물을 마음대로 엮는다. 대신 누가 언제 메모리를 해제하는지를 *프로그래머의 기억*에 맡긴다.

Rust는 이 책임을 *타입 시스템*으로 옮긴다. 그 대가로 그물의 모양이 제한된다. 소유 관계는 반드시 *나무(tree)* 모양이어야 한다. 모든 값은 정확히 한 소유자를 가지며, 소유자가 사라지면 값도 사라진다. 그래서 다음 세 가지 모양은 기본 도구만으로는 표현할 수 없다.

#figure(
  table(
    columns: (auto, 1fr, 1fr),
    inset: 7pt, stroke: tbl-stroke, fill: tbl-fill,
    [*모양*], [*예*], [*Rust의 해법*],
    [한 노드를 여럿이 가리킴], [DAG, 공유 부분 트리, 퍼시스턴트 구조], [`Rc`/`Arc`(공유 소유)],
    [순환(cycle)], [이중 연결 리스트, 부모 포인터 트리, 그래프], [`Weak`, 인덱스 아레나, `unsafe` 원시 포인터],
    [공유 중 변경], [캐시, 관찰자 목록, 그래프 갱신], [`Cell`/`RefCell`/`Mutex`(내부 가변성)],
  ),
  caption: [소유권 나무로 표현하기 어려운 모양과 해법],
)

이 장은 이 표의 오른쪽 열을 하나씩 익힌다. 결론부터 말하면, 실전 Rust 자료구조는 대체로 다음 넷 중 하나를 쓴다.

+ *소유권만*: `Box`와 `Option`으로 나무 모양을 짠다. 단일 연결 리스트, 이진 탐색 트리, 트라이.
+ *인덱스 아레나*: 노드를 `Vec`에 넣고 `usize`(또는 `u32`) 인덱스로 잇는다. 그래프, 순환 리스트, 컴파일러 AST.
+ *참조 카운트*: `Rc<RefCell<T>>`. 프로토타입이나 소유 관계가 진짜로 공유될 때.
+ *unsafe 원시 포인터*: `NonNull<T>`. 표준 라이브러리의 `Vec`, `LinkedList`, `BTreeMap`이 이렇게 짜여 있다. 안전한 API 뒤에 숨긴다.

== 소유권, 이동, 빌림

=== 세 가지 규칙

#definition("소유권 규칙")[
  (1) Rust의 모든 값에는 *소유자*(owner)라 불리는 변수가 하나 있다. (2) 소유자는 한 시점에 하나뿐이다. (3) 소유자가 범위(scope)를 벗어나면 값은 *버려진다*(drop). 즉 소멸자가 실행되고 메모리가 해제된다.
]

`let b = a;`처럼 값을 다른 변수에 대입하면, 값이 *복사*되는 것이 아니라 소유권이 *이동*(move)한다. 이동 후 `a`는 쓸 수 없다. 컴파일러가 막는다. `Box<T>`처럼 힙을 가리키는 값이 이동할 때 실제로 복사되는 것은 스택 위의 포인터 한 개(8바이트)뿐이다. 힙의 데이터는 제자리에 있다.

#figure(image("/figures/ch04/ownership-move.svg", width: 92%), caption: [`Box`의 이동. 스택의 포인터만 새 변수로 옮겨지고, 옛 변수는 무효가 된다. 힙 노드는 그대로다.])

이 규칙 덕분에 *이중 해제*(double free)가 불가능하다. 해제 책임을 지는 소유자가 언제나 정확히 하나이기 때문이다. `i32`, `f64`, `bool`, `char`, 그리고 이들만으로 된 튜플처럼 비트 복사가 안전한 타입은 `Copy` 트레이트를 구현하며, 이동 대신 복사된다. 힙을 소유한 타입(`Box`, `Vec`, `String`)은 결코 `Copy`가 될 수 없다. 복사하면 두 소유자가 생기기 때문이다. 명시적으로 깊은 복사를 원하면 `.clone()`을 부른다.

=== 빌림 규칙

소유권을 넘기지 않고 값을 쓰고 싶을 때 *참조*(reference)를 빌린다.

#definition("빌림 규칙(aliasing XOR mutability)")[
  어떤 값에 대해 한 시점에 다음 둘 중 *하나만* 존재할 수 있다. (가) 공유 참조 `&T`가 여러 개, 또는 (나) 가변 참조 `&mut T`가 정확히 하나. 그리고 모든 참조는 가리키는 값보다 오래 살 수 없다.
]

이 규칙은 흔히 "별칭(aliasing)과 변경(mutation)은 동시에 존재하지 않는다"로 요약된다. 왜 이것이 자료구조에서 중요한가? 동적 배열을 생각해 보자.

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];   // 공유 빌림
v.push(4);           // 가변 빌림 필요: 컴파일 오류!
println!("{first}");
```

`push`는 용량이 부족하면 버퍼를 새로 할당하고 옛 버퍼를 해제한다(5장). 그러면 `first`는 해제된 메모리를 가리킨다. C++에서는 이것이 유명한 *반복자 무효화*(iterator invalidation) 버그다. Rust에서는 `first`가 살아 있는 동안 `v`를 가변으로 빌릴 수 없으므로 컴파일 단계에서 거부된다. 자료구조의 수많은 버그 범주가 이 한 규칙으로 사라진다.

=== 비어휘적 수명과 재빌림

초기 Rust는 참조가 *블록 끝까지* 살아 있다고 보았다. 2018 에디션부터는 *비어휘적 수명*(non-lexical lifetimes, NLL)이 도입되어, 참조가 *마지막으로 쓰인 지점*까지만 살아 있다고 본다. 그래서 위 예에서 `println!`을 지우면 컴파일된다.

또 하나 알아야 할 개념이 *재빌림*(reborrow)이다. `&mut T`를 함수에 넘기면 원래 참조가 이동하는 것이 아니라 `&mut *r` 형태로 잠시 다시 빌려 준다. 함수가 끝나면 원래 참조를 다시 쓸 수 있다. 연결 리스트를 따라 내려가는 코드에서 "현재 링크에 대한 가변 참조"를 커서로 쓰는 관용구(6장)가 이 재빌림 덕분에 가능하다.

=== `Option::take`와 `mem::replace`: 소유권을 잠시 꺼내는 기술

자료구조 코드에서 가장 자주 만나는 컴파일 오류는 "빌린 것 뒤에서 값을 꺼낼 수 없다(cannot move out of borrowed content)"이다. 예컨대 `&mut self`만 가진 상태에서 `self.head`의 노드를 꺼내 새 노드의 `next`로 넣고 싶다. 하지만 `self.head`를 그냥 이동시키면 `self`가 잠시 "구멍 난" 상태가 된다. Rust는 구멍을 허용하지 않는다.

해법은 *뭔가를 대신 넣어 두고* 꺼내는 것이다.

- `opt.take()`: `Option`의 값을 꺼내고 그 자리에 `None`을 둔다.
- `std::mem::replace(&mut x, y)`: `x`에 `y`를 넣고 옛 값을 돌려준다.
- `std::mem::swap(&mut a, &mut b)`: 두 값을 맞바꾼다.
- `std::mem::take(&mut x)`: `x`에 `Default::default()`를 넣고 옛 값을 돌려준다.

```rust
pub fn push(&mut self, elem: T) {
    let next = self.head.take();          // head는 이제 None
    self.head = Some(Box::new(Node { elem, next }));
}
```

이 네 줄짜리 관용구가 이 책 전체에서 수백 번 나온다. 기억해 두자. *빌린 곳에서 소유권을 꺼내려면 무언가와 맞바꾼다.*

== 스마트 포인터 한눈에 보기

=== `Box<T>`: 단독 소유 힙 포인터

`Box<T>`는 힙에 `T`를 하나 할당하고 그것을 단독으로 소유한다. 크기는 포인터 하나다(`T`가 크기를 아는 타입일 때). 재귀 타입을 만들 때 꼭 필요하다.

```rust
enum List { Cons(i32, List), Nil }       // 오류: 크기가 무한
enum List { Cons(i32, Box<List>), Nil }  // 좋다: Box는 8바이트
```

컴파일러는 모든 타입의 크기를 컴파일 시점에 알아야 한다. `List`가 자기 자신을 직접 담으면 크기가 무한해진다. `Box`로 간접 참조하면 크기가 "정수 + 포인터"로 고정된다.

#tip[
  `Option<Box<T>>`는 `Box<T>`와 크기가 같다. `Box`는 결코 널이 아니므로, 컴파일러가 "널 포인터 값"을 `None`을 나타내는 데 쓴다. 이것을 *널 포인터 최적화*(null pointer optimization, 니치 최적화)라 한다. `Option<&T>`, `Option<NonNull<T>>`, `Option<NonZeroU32>`도 마찬가지다. 그래서 `Option<Box<Node>>`로 짠 연결 리스트의 링크는 C의 `Node*`와 똑같이 8바이트다.
]

=== `Rc<T>`와 `Weak<T>`: 참조 카운트 공유 소유

`Rc<T>`(reference counted)는 힙에 `T`와 함께 *강한 카운트*(strong count)와 *약한 카운트*(weak count)를 둔다. `Rc::clone(&a)`은 데이터를 복사하지 않고 강한 카운트만 1 늘린다. `Rc`가 버려지면 강한 카운트가 1 줄고, 0이 되면 `T`가 버려진다. 약한 카운트까지 0이 되면 할당 블록 자체가 해제된다.

`Rc`의 약점은 *순환*이다. A가 B를, B가 A를 `Rc`로 가리키면 둘 다 강한 카운트가 0이 되지 않아 영원히 해제되지 않는다. 이것이 *참조 순환 누수*다. 해법은 순환의 한쪽을 `Weak<T>`로 만드는 것이다. `Weak`는 강한 카운트를 늘리지 않으므로 대상을 붙잡지 않는다. 쓸 때는 `upgrade()`로 `Option<Rc<T>>`를 얻는다. 대상이 이미 사라졌다면 `None`이다.

#figure(image("/figures/ch04/rc-weak-tree.svg", width: 92%), caption: [부모 포인터 트리. 자식 방향은 강한 참조(`Rc`), 부모 방향은 약한 참조(`Weak`)다. 뿌리를 버리면 트리 전체가 연쇄적으로 해제된다.])

트리에서 규칙은 간단하다. *소유하는 방향(부모 → 자식)은 `Rc`, 거꾸로 올라가는 방향(자식 → 부모)은 `Weak`*. 그래프처럼 소유 방향이 분명하지 않으면 이 방법이 잘 맞지 않으며, 인덱스 아레나가 더 낫다.

`Rc`는 카운트를 원자적 연산 없이 바꾸므로 빠르지만 스레드 사이에 보낼 수 없다(`Send`가 아니다). 스레드 간 공유에는 원자적 카운트를 쓰는 `Arc<T>`(atomically reference counted)를 쓴다.

=== `Cell`과 `RefCell`: 내부 가변성

`Rc<T>`는 공유 참조만 내준다. 여러 소유자가 있으니 가변 참조를 주면 빌림 규칙이 깨진다. 그런데 그래프의 간선을 고치거나 캐시를 갱신하려면 공유 중에도 값을 바꿔야 한다. 이때 쓰는 것이 *내부 가변성*(interior mutability)이다.

- `Cell<T>`: 값을 통째로 `get`(복사)하거나 `set`한다. 참조를 내주지 않으므로 런타임 비용이 없다. `Copy` 타입 카운터에 알맞다.
- `RefCell<T>`: 빌림 규칙을 *런타임에* 검사한다. `borrow()`는 공유 빌림, `borrow_mut()`는 가변 빌림 가드를 돌려준다. 규칙을 어기면 *패닉*한다. `try_borrow_mut()`는 패닉 대신 `Err`를 돌려준다.
- `Mutex<T>`, `RwLock<T>`: 스레드 사이에서 같은 일을 잠금으로 한다.
- `OnceCell<T>`, `OnceLock<T>`: 한 번만 초기화되는 값.

#warning[
  `RefCell`은 컴파일 오류를 런타임 패닉으로 바꿀 뿐 규칙을 없애지 않는다. 반복자로 자식 목록을 `borrow()`한 채로 그 안에서 같은 노드를 `borrow_mut()`하면 패닉한다. 가드(`Ref`, `RefMut`)는 가능한 한 짧게 쥐고, 루프 안에서 가드를 쥔 채 다른 함수를 부르지 않는다.
]

=== 스마트 포인터 고르기

#figure(
  table(
    columns: (auto, auto, auto, 1fr),
    inset: 6pt, stroke: tbl-stroke, fill: tbl-fill,
    [*타입*], [*소유*], [*스레드*], [*쓰임*],
    [`Box<T>`], [단독], [`T`에 따름], [재귀 타입, 트리 노드, 트레이트 객체],
    [`Rc<T>`], [공유], [불가], [단일 스레드 공유 구조, 퍼시스턴트 리스트],
    [`Arc<T>`], [공유], [가능], [스레드 간 공유 읽기 전용 데이터],
    [`Weak<T>`], [비소유], [`Rc`/`Arc`와 같음], [부모 포인터, 캐시, 순환 끊기],
    [`Cell<T>`], [—], [불가], [`Copy` 값의 공유 중 변경],
    [`RefCell<T>`], [—], [불가], [런타임 빌림 검사],
    [`Mutex<T>`], [—], [가능], [스레드 간 배타적 변경],
    [`NonNull<T>`], [없음(unsafe)], [수동], [안전한 추상화 내부의 원시 포인터],
  ),
  caption: [Rust 포인터와 셀 타입 비교],
)

자주 쓰는 조합은 `Rc<RefCell<T>>`(단일 스레드 공유 + 변경)와 `Arc<Mutex<T>>`(다중 스레드 공유 + 변경)다. 하지만 이 조합이 코드 곳곳에 퍼지기 시작하면 설계를 다시 보라는 신호다. 대개 인덱스 아레나나 소유권을 한곳으로 모으는 설계가 더 단순하고 빠르다.

== 수명과 반복자

=== 수명 매개변수

수명(lifetime)은 "이 참조가 유효한 코드 구간"을 컴파일러가 추적하는 이름이다. 대부분은 *생략 규칙*(lifetime elision)으로 자동 추론되지만, 구조체가 참조를 담을 때는 명시해야 한다.

```rust
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}
```

이 선언은 "`Iter`는 수명 `'a` 동안 빌린 노드를 들고 있으므로, `'a`보다 오래 살 수 없다"는 뜻이다. `stack.iter()`가 `Iter<'_, T>`를 돌려주면, 반복자가 살아 있는 동안 `stack`은 공유 빌림 상태다. 그 사이 `stack.push()`를 부르면 컴파일 오류다. 반복자 무효화가 원천 차단된다.

=== 반복자 세 가지

Rust 컬렉션은 관례상 세 가지 반복자를 제공한다.

#figure(
  table(
    columns: (auto, auto, 1fr),
    inset: 7pt, stroke: tbl-stroke, fill: tbl-fill,
    [*메서드*], [*원소 타입*], [*의미*],
    [`iter(&self)`], [`&T`], [빌려 읽는다. 컬렉션은 그대로.],
    [`iter_mut(&mut self)`], [`&mut T`], [빌려 고친다. 각 원소를 한 번씩만 내준다.],
    [`into_iter(self)`], [`T`], [컬렉션을 소비하며 원소 소유권을 넘긴다.],
  ),
  caption: [컬렉션 반복자 관례],
)

`iter_mut`이 특히 흥미롭다. 가변 반복자는 `&mut T`를 *여러 번* 내주는데, 이것들이 모두 동시에 살아 있을 수 있다(`collect`로 모아 둘 수 있다). 빌림 규칙에 어긋나지 않을까? 어긋나지 않는다. 각 `&mut T`가 *서로 다른* 원소를 가리키기 때문이다. 구현에서는 `Option::take()`로 현재 노드 참조를 반복자에서 *빼내고*, 그 노드의 `next`를 새로 빌려 다음 상태로 둔다. 같은 노드를 두 번 내줄 길이 없다는 것을 컴파일러가 확인한다.

```rust
fn next(&mut self) -> Option<&'a mut T> {
    self.next.take().map(|node| {
        self.next = node.next.as_deref_mut();
        &mut node.elem
    })
}
```

`take()`를 빼먹고 `self.next.map(...)`이라 쓰면 "`&mut`는 `Copy`가 아니다"라는 오류가 난다. 공유 반복자 `Iter`에서는 `&T`가 `Copy`라서 `take()` 없이도 된다. 이 미묘한 차이가 공유와 가변의 차이를 정확히 보여 준다.

=== 반복자 트레이트와 생태계

`Iterator` 트레이트는 `next` 하나만 구현하면 `map`, `filter`, `zip`, `rev`, `sum` 등 70여 개 어댑터를 공짜로 얻는다. 컬렉션 쪽에서 구현하면 좋은 트레이트는 다음과 같다.

- `IntoIterator`(값, `&`, `&mut` 세 가지): `for x in &coll` 문법을 쓰게 한다.
- `FromIterator`: `iter.collect::<MyColl<_>>()`을 가능하게 한다.
- `Extend`: 다른 반복자의 원소를 덧붙인다.
- `DoubleEndedIterator`: 양쪽 끝에서 꺼낸다. `rev()`를 쓰게 한다.
- `ExactSizeIterator`: 정확한 길이를 안다. `len()`을 쓰게 한다.

반복자는 *지연 평가*(lazy)이며, 컴파일러가 루프로 펼쳐 인라인하므로 손으로 짠 인덱스 루프와 같은 기계어가 나오는 경우가 많다. 이것을 Rust 공동체는 "비용 없는 추상화(zero-cost abstraction)"라 부른다. 다만 이것은 보장이 아니라 최적화이므로, 성능이 중요한 곳은 측정해야 한다.

== 소유권만으로 짠 스택

이론을 코드로 옮겨 보자. 첫 실습은 `Box`로 짠 단일 연결 스택이다. 노드는 값과 다음 링크를 가지며, 링크는 `Option<Box<Node<T>>>`다. 이것은 *소유 관계가 완벽한 사슬*이므로 `unsafe`가 전혀 필요 없다.

#code-file("/code/crates/ch04-rustds/src/stack.rs")

코드에서 눈여겨볼 곳은 세 군데다.

*첫째, `as_deref()`.* `self.head`는 `Option<Box<Node<T>>>`다. `peek`에서 원하는 것은 `Option<&Node<T>>`다. `as_ref()`는 `Option<&Box<Node<T>>>`를 주고, `as_deref()`는 한 번 더 역참조해 `Option<&Node<T>>`를 준다. 가변 버전은 `as_deref_mut()`이다.

*둘째, 반복적 `Drop`.* `Drop`을 직접 구현하지 않으면 컴파일러가 만든 소멸자는 `head`를 버리고, `head`의 `Box`는 노드를 버리고, 노드는 `next`를 버리고 … 하는 식으로 *재귀*한다. 길이 100만인 리스트면 재귀 깊이 100만이 되어 스택이 넘친다(기본 메인 스레드 스택은 보통 8MiB, 새로 만든 스레드는 2MiB다). 반복적 `Drop`은 각 노드의 `next`를 `take()`로 끊어 낸 뒤 노드를 버리므로, 버려지는 노드에는 더 이상 꼬리가 없어 재귀가 일어나지 않는다. 테스트 `long_drop_does_not_overflow`가 이를 확인한다.

*셋째, 무작위 비교 테스트.* `random_ops_match_vec`은 2만 번의 무작위 `push`/`pop`을 우리 스택과 `Vec`(정답 모델)에 똑같이 적용하고 매번 길이와 맨 위 값을 비교한다. 이 책의 모든 자료구조는 이렇게 *믿을 만한 표준 구현과 무작위로 대조*하는 테스트를 둔다. 손으로 짠 경계 사례 몇 개보다 훨씬 많은 버그를 잡는다.

== 공유 소유권으로 짠 부모 포인터 트리

두 번째 실습은 `Rc`/`Weak`/`RefCell`로 짠 트리다. 각 노드는 값(`RefCell<T>`), 부모(`RefCell<Weak<_>>`), 자식 목록(`RefCell<Vec<Rc<_>>>`)을 가진다.

#code-file("/code/crates/ch04-rustds/src/shared.rs")

손으로 따라가 보자. `root`, `a`, `b`를 만들고 `root ← a ← b`로 이었다.

#figure(
  table(
    columns: (auto, auto, auto, 1fr),
    inset: 7pt, stroke: tbl-stroke, fill: tbl-fill,
    [*노드*], [*강한 카운트*], [*약한 카운트*], [*이유*],
    [`root`], [1], [1], [지역 변수 / `a`의 parent],
    [`a`], [2], [1], [지역 변수 + `root`의 children / `b`의 parent],
    [`b`], [2], [0], [지역 변수 + `a`의 children],
  ),
  caption: [테스트 `parent_links_and_counts`의 카운트],
)

이제 `root` 변수를 버리면 강한 카운트가 0이 되어 `root` 노드가 소멸하고, 그 `children` 벡터도 소멸하면서 `a`의 강한 카운트가 1로 준다. `a`의 부모 `Weak`를 `upgrade()`하면 `None`이 나온다. 테스트 `no_leak_when_root_dropped`가 이 흐름을 확인한다. 만약 부모 링크를 `Rc`로 짰다면 `root`와 `a`가 서로를 붙잡아 영원히 해제되지 않았을 것이다. *Rust는 메모리 누수를 "안전하지 않음"으로 보지 않는다*는 점을 기억하자. 누수는 정의되지 않은 동작이 아니므로 안전한 코드로도 만들 수 있다(`std::mem::forget`, `Box::leak`도 안전 함수다).

`subtree_sum`은 재귀 대신 명시적 스택으로 순회한다. 트리가 한쪽으로 길게 늘어진 경우(사실상 연결 리스트) 재귀 순회는 스택 넘침의 위험이 있기 때문이다. 이 습관은 신뢰할 수 없는 입력으로 트리를 만드는 모든 코드(파서, 직렬화기)에서 중요하다.

== 인덱스 아레나와 세대 번호

`Rc<RefCell<_>>`는 노드마다 힙 할당이 따로 일어나고, 카운트 갱신과 런타임 빌림 검사가 붙는다. 노드가 수백만 개인 그래프에서는 느리고 메모리가 흩어진다. 실전 Rust 코드(컴파일러, 게임 엔진, ECS)가 즐겨 쓰는 대안이 *아레나*(arena)다.

#definition("인덱스 아레나")[
  모든 노드를 하나의 `Vec`(아레나)에 저장하고, 노드끼리는 포인터 대신 *아레나 안의 인덱스*로 가리키는 방식. 소유자는 아레나 하나뿐이므로 소유 관계는 나무 모양을 유지하면서, 인덱스로는 순환·공유를 자유롭게 표현한다.
]

인덱스 방식의 위험은 C 포인터와 비슷한 *매달린 인덱스*(dangling index)다. 노드 3을 지우고 그 칸에 새 노드를 넣었는데, 옛 인덱스 3을 들고 있던 코드가 새 노드를 옛 노드로 착각할 수 있다. 메모리 안전은 깨지지 않지만(인덱스는 항상 범위 안의 *어떤* 값을 가리킨다) 논리 오류가 된다. 이것은 동시성 자료구조의 *ABA 문제*와 같은 모양이다.

해법은 각 칸에 *세대 번호*를 두는 것이다. 칸이 해제될 때마다 세대를 1 올리고, 핸들은 (인덱스, 세대) 쌍으로 만든다. 접근할 때 세대가 다르면 `None`을 돌려준다.

#figure(image("/figures/ch04/arena-generation.svg", width: 92%), caption: [세대 번호 아레나의 동작. 칸 1이 해제되었다가 재사용되면 세대가 0에서 1로 바뀌어, 옛 핸들은 거부된다.])

#code-file("/code/crates/ch04-rustds/src/arena.rs")

빈 칸은 *빈 칸 목록*(free list)으로 잇는다. 빈 칸 자체의 `next_free` 필드에 다음 빈 칸 번호를 저장하므로 추가 메모리가 들지 않는다. 이것은 6장의 침입형(intrusive) 연결 리스트의 한 예다. 삽입은 빈 칸 목록의 머리를 꺼내 쓰고(없으면 `Vec` 끝에 붙이고), 삭제는 칸을 빈 칸 목록 머리에 넣는다. 둘 다 $O(1)$이다.

세대 번호를 `u32`로 두었으므로 같은 칸이 $2^(32)$번 재사용되면 세대가 한 바퀴 돌아 옛 핸들이 다시 맞을 수 있다(`wrapping_add`). 실무 라이브러리들은 이를 받아들이거나, 세대가 한계에 닿은 칸을 영구 폐기하는 방식을 택한다. 연습문제에서 다룬다.

== `unsafe`와 원시 포인터

=== `unsafe`가 허용하는 것

`unsafe` 블록은 "빌림 검사를 끈다"는 뜻이 *아니다*. 빌림 검사, 타입 검사는 그대로 동작한다. `unsafe`가 추가로 허용하는 일은 다섯 가지뿐이다.

+ 원시 포인터(`*const T`, `*mut T`) 역참조
+ `unsafe` 함수나 메서드 호출(`ptr::read`, `alloc::alloc` 등)
+ 가변 정적 변수(`static mut`) 접근·변경
+ `unsafe` 트레이트 구현(`Send`, `Sync` 등)
+ `union`의 필드 읽기

이 다섯 가지를 쓸 때 컴파일러가 확인할 수 없는 조건을 *프로그래머가 보증*한다. 그 조건이 틀리면 *정의되지 않은 동작*(undefined behavior, UB)이 일어난다. UB는 "잘못된 값이 나온다"보다 훨씬 나쁘다. 컴파일러는 UB가 없다고 가정하고 최적화하므로, 겉보기에 상관없는 코드까지 망가질 수 있다.

=== 안전한 추상화

`unsafe`의 핵심 철학은 *안전한 추상화*(safe abstraction)다. `Vec<T>`의 내부는 `unsafe`로 가득하지만 공개 API는 전부 안전 함수다. 어떤 안전한 코드로 `Vec`을 어떻게 불러도 UB가 날 수 없도록, 내부 *불변식*(invariant)을 모든 메서드가 지킨다. 그래서 `unsafe` 코드를 짤 때는 세 가지를 반드시 문서로 남긴다.

- 타입의 *안전 불변식*: 구조체 필드 사이에 항상 성립해야 하는 관계.
- 각 `unsafe` 블록의 `// SAFETY:` 주석: 왜 이 연산의 전제 조건이 성립하는지.
- `unsafe fn`의 `# Safety` 문서 절: 호출자가 지켜야 할 조건.

#figure(
  table(
    columns: (auto, 1fr),
    inset: 7pt, stroke: tbl-stroke, fill: tbl-fill,
    [*UB의 예*], [*자료구조에서 나타나는 모습*],
    [매달린 포인터 역참조], [해제된 노드의 `next`를 읽음],
    [초기화되지 않은 메모리 읽기], [`Vec`의 `len..cap` 구간을 `T`로 읽음],
    [같은 값을 두 번 drop], [`ptr::read`로 꺼낸 값과 원래 칸을 모두 drop],
    [`&mut` 별칭 위반], [같은 노드에 `&mut` 두 개를 동시에 만듦],
    [정렬되지 않은 포인터 역참조], [바이트 버퍼를 `*const u64`로 캐스팅],
    [잘못된 값], [`bool`에 2, `enum`에 없는 판별값, 널 `&T`],
  ),
  caption: [자료구조 구현에서 자주 만나는 정의되지 않은 동작],
)

=== `NonNull<T>`와 `std::alloc`

`NonNull<T>`는 "널이 아님이 보장된 `*mut T`"다. `Option<NonNull<T>>`가 포인터 하나 크기라 연결 구조에 알맞고, `*mut T`와 달리 `T`에 대해 *공변*(covariant)이라 `&'static str` 리스트를 `&'a str` 리스트로 쓸 수 있다. `std::alloc::{alloc, dealloc, realloc}`은 `Layout`(크기와 정렬)을 받아 원시 메모리를 다룬다. 할당 실패 시 널을 돌려주므로 `handle_alloc_error`로 처리한다.

다음 `RawBuf<T>`는 고정 용량 버퍼다. 5장의 `MyVec<T>`로 가는 징검다리다. 불변식 (I1)–(I3)을 문서 주석에 적고, 각 `unsafe` 블록이 어느 불변식에 기대는지 `SAFETY` 주석으로 밝혔다.

#code-file("/code/crates/ch04-rustds/src/rawbuf.rs")

`pop`에서 `len`을 *먼저* 줄이는 이유를 생각해 보자. `ptr::read`는 칸의 비트를 복사해 소유권을 꺼낼 뿐, 원래 칸을 지우지 않는다. 만약 `len`을 줄이지 않으면 그 칸은 여전히 "초기화됨"으로 간주되어 나중에 `Drop`이 그 칸을 다시 버린다. *이중 drop*이다. 불변식 (I2)를 지키는 순서가 곧 안전성이다. 테스트 `drop_runs_for_each_element`는 `Rc`의 강한 카운트로 drop이 정확히 한 번씩 일어났는지 센다. 이 "카운트로 drop 세기" 기법은 `unsafe` 컬렉션 테스트의 표준 도구다.

=== Miri로 UB 잡기

Rust 프로젝트는 *Miri*라는 해석기를 제공한다. 야간판(nightly) 도구 체인에서 `cargo miri test`로 테스트를 해석 실행하면 초기화되지 않은 메모리 읽기, 매달린 포인터, 정렬 위반, 빌림 모델 위반을 런타임에 잡아낸다. 일반 테스트가 통과해도 UB가 숨어 있을 수 있으므로, `unsafe` 자료구조는 Miri로 한 번 더 돌리는 것이 관례다. Miri가 검사하는 별칭 규칙이 다음 논문 노트의 *Stacked Borrows*와 *Tree Borrows*다.

#paper("RustBelt와 빌림 모델")[
  R. Jung, J.-H. Jourdan, R. Krebbers, D. Dreyer, "RustBelt: Securing the Foundations of the Rust Programming Language," _POPL 2018_. Iris 분리 논리(separation logic) 위에서 Rust 타입 시스템의 의미론적 모델을 세우고, `Rc`, `RefCell`, `Mutex`, `Arc` 같은 `unsafe` 내부를 가진 표준 라이브러리 타입이 안전한 추상화임을 기계 검증한 첫 연구다. "안전한 추상화"라는 철학이 직관이 아니라 증명 가능한 성질임을 보였다.

  R. Jung, H.-H. Dang, J. Kang, D. Dreyer, "Stacked Borrows: An Aliasing Model for Rust," _POPL 2020_. `unsafe` 코드에서 어떤 별칭 사용이 허용되는지 정하는 연산적 모델을 제안하고 Miri에 구현했다. 공저자 강지훈은 서울대학교에서 박사 학위를 받았고, 이후 KAIST 전산학부에서 동시성·메모리 모델을 연구했다. 후속 연구인 N. Villani 외, "Tree Borrows"(_PLDI 2025_)는 스택 대신 트리로 빌림 관계를 추적해 실제 크레이트에서 거짓 양성을 줄였다.
]

== 제네릭 컬렉션 설계

=== 트레이트 경계는 필요한 곳에만

컬렉션 구조체에는 트레이트 경계를 걸지 않는 것이 관례다. `struct Stack<T>`이지 `struct Stack<T: Clone>`이 아니다. 경계는 그것이 필요한 `impl` 블록에만 건다. 예컨대 `MyVec<T>`의 `Clone` 구현에만 `T: Clone`을, 정렬 메서드에만 `T: Ord`를 건다. 그래야 `Clone`이 아닌 타입도 담을 수 있다.

=== 표준 트레이트 구현 목록

#figure(
  table(
    columns: (auto, 1fr),
    inset: 7pt, stroke: tbl-stroke, fill: tbl-fill,
    [*트레이트*], [*얻는 것*],
    [`Default`], [`MyColl::default()`, `#[derive(Default)]`된 구조체 안에 넣기],
    [`Debug`], [`{:?}` 출력. 원소가 `Debug`일 때만 조건부로 구현],
    [`Clone`, `PartialEq`, `Eq`, `Hash`], [값 의미론. 원소에 조건부로 위임],
    [`FromIterator`, `Extend`], [`collect()`, `extend()`],
    [`IntoIterator` (세 가지)], [`for` 루프],
    [`Index`, `IndexMut`], [`coll[i]` 문법],
    [`Deref<Target=[T]>`], [연속 메모리 컬렉션이 슬라이스 메서드 전부를 얻음],
    [`Send`, `Sync`], [원시 포인터를 쓰면 자동 구현되지 않으므로 `unsafe impl`],
    [`Drop`], [자원 해제. 반복적으로 구현해 스택 넘침 방지],
  ),
  caption: [컬렉션이 구현하면 좋은 표준 트레이트],
)

=== `PhantomData`와 drop 검사

원시 포인터 `NonNull<Node<T>>`만 필드로 가진 구조체는, 컴파일러가 보기에 `T`를 *소유하지 않는다*. 그러면 두 가지 문제가 생긴다. 첫째, 소유하지도 않는 `T`에 대한 변성(variance)을 잘못 추론할 수 있다. 둘째, *drop 검사기*(drop checker)가 "이 구조체가 버려질 때 `T`의 소멸자가 불릴 수 있다"는 사실을 모른다. 그래서 `PhantomData<Box<Node<T>>>` 같은 크기 0짜리 표식 필드를 넣어 "나는 `T`를 소유한다"고 알린다. 6장의 `DList<T>`가 이렇게 한다.

=== 크기 0 타입과 정렬

`()` 같은 크기 0 타입(zero-sized type, ZST)은 할당할 필요가 없다. `Vec<()>`은 실제로 메모리를 할당하지 않고 길이만 센다. `std::alloc::alloc`에 크기 0인 `Layout`을 넘기면 UB이므로, 직접 짠 컬렉션은 ZST를 특별 취급하거나 이 책의 예제처럼 거부한다. 또 `Layout::array::<T>(n)`은 `n * size_of::<T>()`가 `isize::MAX`를 넘으면 오류를 돌려준다. 이 검사를 빼먹으면 정수 넘침으로 작은 버퍼를 할당하고 큰 범위에 쓰는 버퍼 넘침이 생긴다(5장의 보안 절).

#lab("데이터 구조를 위한 Rust 실습 crate")[
  `code/crates/ch04-rustds`는 네 모듈로 이루어진다. `stack`(소유권만의 스택), `shared`(`Rc`/`Weak` 트리), `arena`(세대 번호 아레나), `rawbuf`(`NonNull` 원시 버퍼). 다음 명령으로 형식 검사와 테스트를 돌린다.

  ```text
  $ ./scripts/ctest.sh ch04-rustds
  running 10 tests
  ..........
  test result: ok. 10 passed; 0 failed; 0 ignored
  ```

  실험 과제: (1) `Stack`의 `Drop` 구현을 지우고 `long_drop_does_not_overflow`를 돌려 보라. 디버그 빌드에서 스택 넘침으로 프로세스가 죽는다. (2) `shared.rs`에서 `parent`를 `Weak` 대신 `Rc`로 바꾸고 `no_leak_when_root_dropped`가 왜 실패하는지 카운트로 설명하라. (3) 야간판이 있다면 `cargo +nightly miri test`로 `rawbuf`를 검사하고, `pop`에서 `len -= 1`을 `ptr::read` 뒤로 옮겨도 Miri가 무엇을 잡는지 보라(힌트: 그 자체로는 UB가 아니다. 그러면 어떤 테스트가 이중 drop을 드러내는가?).
]

#case("구글 안드로이드")[
  *문제.* 안드로이드는 수억 줄의 C·C++ 코드로 이루어져 있고, 오랫동안 보안 취약점의 다수가 메모리 안전 버그(버퍼 넘침, 해제 후 사용)였다. 업계 전반에서도 "심각한 보안 버그의 약 70%가 메모리 안전 문제"라는 통계가 마이크로소프트와 크롬 팀에서 각각 보고되었다.

  *시도.* 구글은 2019년 무렵부터 안드로이드 플랫폼의 *새* 코드를 메모리 안전 언어(Rust, 자바, 코틀린)로 쓰는 방향을 택했다. 핵심 통찰은 "옛 코드를 모두 다시 쓸 필요는 없다"는 것이었다. 취약점은 주로 새로 쓰거나 최근 바뀐 코드에서 나오므로, 새 코드만 안전한 언어로 써도 시간이 지나면 위험이 줄어든다.

  *지표와 결과.* 구글 보안 블로그의 2025년 11월 글 "Rust in Android: move fast and fix things"(Jeff Vander Stoep)는 안드로이드 전체 취약점 가운데 메모리 안전 취약점의 비율이 2025년에 처음으로 20% 아래로 내려갔다고 보고했다. 또 Rust 코드의 메모리 안전 취약점 밀도가 C·C++ 코드보다 약 1000분의 1 수준이라고 밝혔다. 같은 글은 Rust 변경이 롤백되는 비율과 코드 리뷰에 걸리는 시간도 더 낮았다고 전했다.

  *교훈.* 이 장의 소유권·빌림·안전한 추상화가 실험실 이야기가 아니라 운영체제 규모에서 효과가 측정된 기술이라는 것이다. 동시에 안드로이드의 Rust 코드도 하드웨어나 C 라이브러리와 맞닿는 곳에서는 `unsafe`를 쓴다. 그 경계를 좁고 잘 문서화된 모듈에 가두는 것이 설계의 핵심이었다.
]

#case("Rust 컴파일러(rustc)의 아레나")[
  Rust 컴파일러 자체도 이 장의 아레나 기법을 쓴다. `rustc`는 타입, AST, 중간 표현(MIR)을 컴파일 세션 동안 사는 *타입 있는 아레나*(`rustc_arena` 크레이트의 `TypedArena`, `DroplessArena`)에 할당하고, 그 아레나의 수명 `'tcx`를 가진 참조로 서로를 가리킨다. 수많은 작은 객체를 하나하나 해제하는 대신 세션이 끝날 때 아레나를 통째로 버린다. 또 컴파일러 곳곳은 `IndexVec<I, T>`라는 "타입 있는 인덱스로만 접근하는 Vec"을 쓴다. `BasicBlock` 인덱스로 `Local` 배열을 실수로 읽는 일을 타입 검사기가 막는다. 인덱스 아레나에 타입 안전을 한 겹 더 입힌 것이다.
]

== 안전과 신뢰

Rust는 많은 버그 범주를 없애지만 모두를 없애지는 않는다. Rust 자료구조가 실제로 무너지는 방식을 정리하자.

*1. 누수.* `Rc` 순환, `mem::forget`, `Box::leak`, 끝없이 커지는 캐시. 누수는 안전하지만, 장시간 도는 서버에서는 메모리 고갈로 서비스 거부(DoS)가 된다. 방어: 순환 한쪽을 `Weak`로, 캐시에 용량 상한(6장 LRU), 장기 실행 테스트에서 메모리 사용량 감시.

*2. 패닉.* `RefCell` 이중 빌림, 범위 밖 인덱싱(`v[i]`), `unwrap()`, 정수 넘침(디버그 빌드). 패닉은 UB가 아니지만 서버 프로세스나 요청 처리 스레드를 죽인다. 방어: 신뢰할 수 없는 인덱스에는 `get()`, 빌림에는 `try_borrow_mut()`, 산술에는 `checked_*`.

*3. 패닉 안전성(panic safety).* `unsafe` 컬렉션 메서드 도중 사용자 코드(비교 함수, `Clone`, `Drop`)가 패닉하면, 불변식이 반쯤 깨진 상태로 언와인딩(unwinding)이 일어나 소멸자가 실행된다. 이때 이중 drop이나 초기화되지 않은 메모리 drop이 생길 수 있다. 실제로 표준 라이브러리에서도 이런 버그가 여러 번 발견되어 고쳐졌다. 방어: 사용자 코드를 부르기 *전에* 불변식을 안전한 상태로 만든다(예: `len`을 먼저 줄여 두는 "누수 증폭(leak amplification)" 기법. 패닉하면 원소를 drop하지 않고 그냥 누수시킨다. 누수는 안전하다).

*4. 깊은 재귀로 인한 스택 넘침.* 컴파일러가 만든 `Drop`, 재귀 순회, 재귀적 `Debug`/`PartialEq` 파생 구현. 공격자가 깊게 중첩된 JSON이나 긴 연결 리스트를 보내면 서버가 죽는다. 방어: 반복적 `Drop`, 명시적 스택, 깊이 제한.

*5. `unsafe` 내부의 UB.* 불변식 위반, `Send`/`Sync`의 잘못된 수동 구현(스레드 간 데이터 경쟁), 별칭 규칙 위반. 방어: 불변식 문서화, `SAFETY` 주석, Miri, 무작위 비교 테스트, `unsafe` 범위 최소화, `#![forbid(unsafe_code)]`로 필요 없는 크레이트에서는 아예 금지.

#security[
  *사례: 누수가 UB로 번진 2015년 "Leakpocalypse".* Rust 1.0 직전, 표준 라이브러리의 범위 스레드 API `thread::scoped`는 반환된 가드가 drop될 때 스레드를 join한다는 가정 위에 서 있었다. 그런데 `Rc` 순환이나 `mem::forget`으로 가드를 *drop하지 않고 누수시키면* 스레드가 빌린 스택 데이터보다 오래 살아남아 해제 후 사용이 가능했다. 결론은 "안전한 코드에서 소멸자 실행은 보장되지 않는다"는 원칙의 공식화였고, `mem::forget`은 안전 함수가 되었으며 `thread::scoped`는 1.0에서 빠졌다(범위 스레드는 이후 클로저 기반의 `thread::scope`로 1.63에서 다시 들어왔다). 자료구조 설계 교훈은 분명하다. *`unsafe` 코드의 안전성을 `Drop`이 반드시 실행된다는 가정에 걸지 마라.*

  *방어 체크리스트.* (1) `unsafe` 블록마다 `SAFETY` 주석. (2) 공개 API는 모두 안전 함수로. (3) 사용자 콜백 호출 전 불변식 복구. (4) 원시 포인터 컬렉션의 `Send`/`Sync`는 내부 원소 조건(`T: Send`)을 정확히 따라 수동 구현. (5) 크기 계산은 `checked_mul`·`Layout::array`로. (6) CI에서 Miri와 퍼징(`cargo fuzz`) 실행.
]

== 요약

- Rust는 소유권(값마다 소유자 하나), 이동, 빌림 규칙(공유 여럿 *또는* 가변 하나)으로 해제 후 사용, 이중 해제, 반복자 무효화, 데이터 경쟁을 컴파일 단계에서 막는다. 대가로 소유 관계가 나무 모양이어야 한다.
- `Option::take`, `mem::replace`, `mem::swap`은 빌린 곳에서 소유권을 꺼내는 기본 도구다.
- `Box`(단독), `Rc`/`Arc`(공유), `Weak`(비소유), `Cell`/`RefCell`/`Mutex`(내부 가변성)를 조합해 공유와 순환을 표현한다. 순환의 한쪽은 `Weak`로 만든다.
- 수명은 빌린 뷰와 반복자가 원본보다 오래 살지 못하게 한다. 컬렉션은 `iter`, `iter_mut`, `into_iter` 세 반복자와 `FromIterator`, `Extend`, `Default` 등을 구현한다.
- 인덱스 아레나는 노드를 `Vec`에 두고 인덱스로 잇는다. 세대 번호로 매달린 인덱스(ABA)를 잡는다.
- `unsafe`는 원시 포인터 역참조 등 다섯 가지를 허용할 뿐 검사를 끄지 않는다. 불변식을 문서화하고 안전한 추상화 뒤에 숨기며, Miri로 검사한다.
- Rust 자료구조도 누수, 패닉, 패닉 안전성 위반, 재귀 drop의 스택 넘침, `unsafe` 내부 UB로 무너질 수 있다.

#exercises(
  [다음 코드가 컴파일되지 않는 이유를 빌림 규칙으로 설명하고, 컴파일되도록 고쳐라. `let mut v = vec![1]; let r = &v[0]; v.push(2); println!("{r}");`],
  [`Option<Box<u64>>`, `Option<u64>`, `Option<NonNull<u8>>`, `Option<Rc<String>>`의 크기를 `std::mem::size_of`로 출력하고, 널 포인터 최적화가 적용되는 것과 아닌 것을 구분해 이유를 설명하라.],
  [`Stack<T>`에 `peek`만 있는 상태에서 `iter_mut`을 구현할 때 `self.next.map(...)`을 쓰면 왜 컴파일 오류가 나는지, `take()`가 왜 필요한지 설명하라.],
  [부모 포인터 트리에서 부모 링크를 `Rc`로 바꾸면 노드 3개짜리 트리에서 각 노드의 강한 카운트가 어떻게 되는지 표로 그리고, 지역 변수를 모두 버린 뒤 남는 카운트를 계산하라.],
  [*(코딩)* `Stack<T>`에 `IntoIterator for &Stack<T>`와 `&mut Stack<T>`를 구현해 `for x in &s`와 `for x in &mut s`가 동작하게 하라. `Extend<T>`도 구현하라.],
  [*(코딩)* `Arena<T>`의 세대 번호가 `u32::MAX`에 닿은 칸은 빈 칸 목록에 넣지 않고 영구 폐기하도록 고쳐라. 이 정책에서 낡은 핸들이 절대 다시 맞지 않음을 논증하라.],
  [*(코딩)* `Arena`를 이용해 노드 수 $n$, 간선 수 $m$인 방향 그래프를 만들고 순환이 있는지 판정하는 함수를 작성하라. `Rc<RefCell<_>>`로 짠 버전과 노드 100만 개에서 실행 시간과 메모리를 비교하라.],
  [*(코딩)* `RawBuf<T>`에 `insert(i, v)`를 추가하라. 원소를 한 칸씩 옮길 때 `ptr::copy`와 `ptr::copy_nonoverlapping` 중 무엇을 써야 하는지, 그리고 `T: Drop`인 원소를 옮길 때 왜 drop이 불리지 않아도 안전한지 `SAFETY` 주석으로 설명하라.],
  [`Vec::retain`처럼 사용자 술어(predicate)를 부르는 `unsafe` 메서드에서 술어가 패닉할 때 무엇이 잘못될 수 있는지 시나리오를 쓰고, "누수 증폭"으로 어떻게 막는지 설명하라.],
)

=== 더 읽을거리

- S. Klabnik, C. Nichols, _The Rust Programming Language_, No Starch Press. 4장(소유권), 10장(제네릭·수명), 15장(스마트 포인터). doc.rust-lang.org/book 에서 무료로 읽을 수 있다.
- _The Rustonomicon_ (doc.rust-lang.org/nomicon). `unsafe`, 변성, drop 검사, `PhantomData`, `Vec` 구현을 다룬다.
- A. Beingessner, _Learning Rust With Entirely Too Many Linked Lists_ (rust-unofficial.github.io/too-many-lists).
- J. Gjengset, _Rust for Rustaceans_, No Starch Press, 2021.
- R. Jung, J.-H. Jourdan, R. Krebbers, D. Dreyer, "RustBelt: Securing the Foundations of the Rust Programming Language," _POPL 2018_.
- R. Jung, H.-H. Dang, J. Kang, D. Dreyer, "Stacked Borrows: An Aliasing Model for Rust," _POPL 2020_.
- N. Villani et al., "Tree Borrows," _PLDI 2025_.
- J. Vander Stoep, "Rust in Android: move fast and fix things," Google Security Blog, 2025.
- Rust 표준 라이브러리 문서, `std::rc`, `std::cell`, `std::ptr::NonNull`, `std::alloc` 모듈.
- Miri 저장소, github.com/rust-lang/miri.
