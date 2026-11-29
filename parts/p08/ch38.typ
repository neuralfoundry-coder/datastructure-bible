#import "/theme/template.typ": *

= 압축 색인: BWT, FM-인덱스, 웨이블릿 트리

#objectives(
  [색인이 원문보다 커지는 문제를 이해하고, "압축 색인"과 "자기 색인(self-index)"의 뜻을 설명한다.],
  [버로우즈–휠러 변환(BWT)을 회전 행렬과 접미사 배열 두 가지 방법으로 계산하고, 왜 압축이 잘 되는지 설명한다.],
  [LF 매핑의 성질을 증명하고, 그것으로 BWT를 되돌린다.],
  [FM-인덱스의 후방 검색(backward search)을 손으로 따라가고, 패턴 출현 횟수를 텍스트 길이와 무관한 시간에 센다.],
  [표본 접미사 배열로 위치 찾기(locate)와 조각 복원(extract)을 하고, 공간과 시간의 교환 관계를 계산한다.],
  [rank/select 비트 벡터와 웨이블릿 트리를 구현하고, access·rank·select·구간 분위수 질의를 처리한다.],
  [유전체 검색 도구(BWA, Bowtie)가 FM-인덱스를 어떻게 쓰는지 설명한다.],
  [압축 색인이 개인정보 유출, 질의 폭주, 압축 해제기 취약점으로 무너지는 방식을 이해한다.],
)

#history[
  1983년 영국의 데이비드 휠러(David Wheeler)는 문자열의 회전을 정렬하면 같은 글자가 모이는 신기한 변환을 생각해 냈다. 그는 이 아이디어를 오랫동안 묵혀 두었다가, 1994년 마이클 버로우즈(Michael Burrows)와 함께 디지털 이큅먼트(DEC) 시스템 연구 센터의 기술 보고서 124호 "블록 정렬 무손실 데이터 압축 알고리즘(A Block-sorting Lossless Data Compression Algorithm)"으로 발표했다. 학회 논문도 아닌 사내 보고서였지만, 이 변환은 몇 년 안에 줄리언 시워드(Julian Seward)의 bzip2에 들어가 리눅스 소스 배포의 표준 압축 형식이 되었다.

  여섯 해 뒤인 2000년, 이탈리아의 파올로 페라지나(Paolo Ferragina)와 조반니 만치니(Giovanni Manzini)는 FOCS 학회에서 놀라운 사실을 보였다. BWT로 압축한 파일을 *풀지 않은 채로* 그 안에서 패턴을 셀 수 있다는 것이다. 압축과 색인이 하나가 된 이 구조는 두 사람의 이름을 따 FM-인덱스라 불린다.

  이 결과가 가장 큰 영향을 준 곳은 뜻밖에도 생물학이었다. 2000년대 후반 차세대 염기서열 분석기는 하루에 수억 개의 짧은 DNA 조각을 쏟아냈고, 그 조각들이 31억 글자짜리 인간 유전체의 어디에서 왔는지를 찾아야 했다. 2009년 벤 랭미드(Ben Langmead)의 Bowtie와 헝 리(Heng Li)·리처드 더빈(Richard Durbin)의 BWA가 FM-인덱스를 써서 이 문제를 노트북 메모리 안에서 풀었다. 압축 알고리즘으로 출발한 변환이 유전체학의 기반 시설이 된 것이다.
]

#easy[
  반 친구 30명의 이름표를 한 줄로 길게 이어 붙였다고 하자. "김민준이서연박지호..." 같은 긴 띠다. 이 띠에서 "지호"가 몇 번 나오는지 빨리 알고 싶다. 앞 장에서는 띠를 잘라 만든 꼬리 조각을 모두 정렬해 두었다. 그런데 꼬리 조각 목록이 원래 띠보다 몇 배나 크다. 가방에 넣을 수가 없다.

  그래서 마술 같은 일을 한다. 정렬된 꼬리 조각마다 *바로 앞 글자 하나*만 적어 둔다. 이 글자들을 이어 붙인 새 띠(BWT)는 원래 띠와 길이가 똑같다. 그런데 이상하게도 같은 글자가 줄줄이 모여 있다. "호" 앞에는 거의 늘 "지"가 오기 때문이다. 같은 글자가 모이면 "지 다섯 번"처럼 짧게 적을 수 있으니 띠가 작아진다.

  놀라운 점은 이 짧아진 띠 하나만 가지고도 (1) 원래 이름표를 그대로 되살릴 수 있고, (2) "지호"가 몇 번 나오는지 셀 수 있다는 것이다. "호" 앞에 "지"가 있는 경우를 세고, 그 앞을 다시 세는 식으로 *뒤에서 앞으로* 한 글자씩 거슬러 올라가면 된다. 작게 접은 지도를 펴지 않고도 길을 찾는 셈이다.
]

== 색인이 원문보다 크다는 문제

37장의 접미사 배열은 글자당 정수 하나, 즉 $n log_2 n$비트를 쓴다. 원문은 글자당 $log_2 sigma$비트면 된다. DNA라면 $sigma = 4$이므로 글자당 2비트, 31억 염기의 인간 유전체는 약 0.8GB다. 그런데 접미사 배열은 32비트로도 모자라(31억 > $2^(31)$ 근처) 40비트나 64비트 정수가 필요하고, 그러면 15–25GB다. 색인이 원문의 20–30배다.

#definition("압축 색인과 자기 색인")[
  텍스트 $T$에 대한 *압축 색인*(compressed index)은 $T$의 압축 크기(예: 경험적 엔트로피 $n H_k (T)$ 비트)에 비례하는 공간을 쓰면서 패턴 질의를 지원하는 자료구조다. 색인만으로 $T$의 임의 조각을 복원할 수 있어 원문을 따로 보관하지 않아도 되면 *자기 색인*(self-index)이라 한다.
]

이 장의 목표는 정확히 이것이다. 원문보다 *작은* 구조 하나로 (1) 패턴 출현 횟수 세기(count), (2) 출현 위치 찾기(locate), (3) 원문 조각 꺼내기(extract)를 모두 한다. 이를 위해 세 가지 부품이 필요하다. 글자를 재배열해 압축이 잘 되게 하는 *BWT*, 비트 단위 순위를 상수 시간에 세는 *rank/select 비트 벡터*, 그리고 큰 알파벳에서 순위를 세는 *웨이블릿 트리*다.

#figure(
  table(
    columns: (auto, auto, auto, auto),
    stroke: tbl-stroke, fill: tbl-fill,
    [*구조*], [*공간 (비트)*], [*count*], [*인간 유전체 대략*],
    [원문 (2비트 부호)], [$2n$], [—], [0.8GB],
    [접미사 트리], [$Theta(n log n)$, 큰 상수], [$O(m)$], [수십 GB 이상],
    [접미사 배열 (+원문)], [$n log n + n log sigma$], [$O(m log n)$], [13–25GB],
    [FM-인덱스], [$n H_k + o(n log sigma)$ + 표본], [$O(m log sigma)$], [수 GB],
  ),
  caption: [인간 유전체 규모에서 색인 크기 비교. 수치는 구현과 표본 간격에 따라 크게 달라지는 대략값이다.],
)

== 버로우즈–휠러 변환

=== 회전 행렬로 정의하기

텍스트 $T$ 끝에 감시 문자 `$`(가장 작은 글자)를 붙인다. $T\$$의 모든 순환 회전(cyclic rotation)을 행으로 쓴 $n times n$ 행렬을 만들고, 행을 사전순으로 정렬한다. 정렬된 행렬의 첫 열을 $F$, 마지막 열을 $L$이라 하면 $L$이 *BWT*다.

#figure(image("/figures/ch38/bwt-matrix.svg", width: 95%), caption: [`banana$`의 BWT. 회전을 정렬한 행렬의 마지막 열 $L$ = `annb$aa`가 BWT다. 오른쪽의 SA 값은 각 행이 원문의 어느 위치에서 시작하는지를 나타낸다.])

정렬된 회전은 감시 문자 덕분에 정렬된 접미사와 순서가 같다. `$`가 유일하고 가장 작으므로, 두 회전의 비교는 `$`를 넘어서기 전에 결정된다. 따라서 행 $i$는 접미사 $"SA"[i]$로 시작하고, 그 행의 마지막 글자는 접미사 바로 *앞* 글자다.

#theorem("BWT와 접미사 배열")[
  $L[i] = T[("SA"[i] - 1) mod n]$. 즉 BWT는 정렬된 각 접미사의 바로 앞 글자를 모은 것이다.
]

이 관계 덕분에 BWT는 접미사 배열만 있으면 $O(n)$에 계산된다. 회전 행렬을 실제로 만들 필요가 없다. 이 장의 `bwt.rs`는 접두사 배가로 접미사 배열을 만든 뒤 이 공식을 쓰고, 테스트에서는 회전 행렬을 직접 정렬하는 나이브 구현과 비교한다.

=== 왜 압축이 잘 되는가

영어 텍스트에서 `he`로 시작하는 접미사들은 정렬된 행렬에서 한곳에 모인다. 그 접미사들의 앞 글자는 대부분 `t`(the, then, there)이거나 `s`(she), 공백이다. 즉 BWT는 *뒤 문맥이 같은 글자들*을 한곳에 모은다. 비슷한 문맥 앞에는 비슷한 글자가 오므로, $L$에는 같은 글자가 길게 이어지는 구간이 많이 생긴다.

이 성질을 수식으로 말하면, BWT를 문맥별 구간으로 나누어 각 구간을 0차 엔트로피 부호화하면 전체가 원문의 $k$차 경험적 엔트로피 $H_k$에 가까운 크기로 줄어든다. bzip2는 이것을 실용적으로 구현한다. 블록(최대 900KB)마다 BWT를 하고, *앞으로 옮기기*(move-to-front, MTF) 변환으로 "방금 본 글자"를 작은 수로 바꾸고, 0이 이어지는 구간을 연속 길이 부호화(run-length encoding)한 뒤, 허프만 부호화로 마무리한다.

```text
abracadabra 를 50번 반복한 텍스트(600바이트)
BWT 후 MTF 결과에서 0의 비율: 절반 이상 (테스트 mtf_clusters)
```

이 장의 `mtf` 함수와 테스트가 이 현상을 확인한다. 원문을 바로 MTF하면 0이 거의 없지만, BWT 뒤에 MTF하면 0이 절반을 넘는다.

=== LF 매핑과 역변환

BWT가 쓸모 있으려면 되돌릴 수 있어야 한다. 열쇠는 다음 정리다.

#theorem("LF 매핑")[
  $L$에서 $k$번째로 나타나는 글자 $c$와 $F$에서 $k$번째로 나타나는 글자 $c$는 원문의 *같은 위치*의 글자다. 따라서 행 $i$의 $L[i] = c$에 대해 $"LF"(i) = C[c] + "rank"_c (L, i)$로 정의하면, 행 $"LF"(i)$는 행 $i$의 회전을 오른쪽으로 한 칸 돌린 회전이다. 여기서 $C[c]$는 텍스트에서 $c$보다 작은 글자의 수, $"rank"_c (L, i)$는 $L[0..i)$에 있는 $c$의 개수다.
]

증명: $L$에서 $c$로 끝나는 두 행 $i < j$를 생각하자. 두 행을 오른쪽으로 한 칸 돌리면 각각 $c$로 *시작*하는 행 $c X$, $c Y$가 된다. 여기서 $X$, $Y$는 원래 행 $i$, $j$에서 마지막 글자를 뺀 것이다. 원래 행은 정렬되어 있었으므로 $X < Y$이고, 앞에 같은 $c$를 붙여도 $c X < c Y$이다. 따라서 $L$에서 $c$들의 상대 순서와 $F$에서 $c$들의 상대 순서가 같다. $F$에서 $c$들은 $C[c]$번 행부터 연속으로 놓이므로, $L$의 $k$번째 $c$는 $F$의 $C[c] + k$번 행으로 간다. $square$

역변환은 감시 문자로 시작하는 0행에서 출발해 $"LF"$를 반복한다. 행 $i$의 $L[i]$는 그 행이 나타내는 접미사 바로 앞의 글자이므로, LF를 따라가며 $L$ 값을 모으면 텍스트를 *뒤에서 앞으로* 읽게 된다.

`banana$`로 따라가 보자. $L$ = `a n n b $ a a`, $C$: `$`=0, `a`=1, `b`=4, `n`=5다.

#figure(
  table(
    columns: (auto, auto, auto, auto),
    stroke: tbl-stroke, fill: tbl-fill,
    [*행 $i$*], [*$L[i]$*], [*$"LF"(i) = C[L[i]] + "rank"$*], [*지금까지 복원 (뒤에서부터)*],
    [0], [a], [$1 + 0 = 1$], [a],
    [1], [n], [$5 + 0 = 5$], [na],
    [5], [a], [$1 + 1 = 2$], [ana],
    [2], [n], [$5 + 1 = 6$], [nana],
    [6], [a], [$1 + 2 = 3$], [anana],
    [3], [b], [$4 + 0 = 4$], [banana],
  ),
  caption: [LF 매핑으로 `annb$aa`를 `banana`로 되돌리는 과정. 행 4의 $L$은 `$`이므로 여섯 글자를 읽고 멈춘다.],
)

#code-file("/code/crates/ch38-fmindex/src/bwt.rs")

`inverse`는 $L$을 한 번 훑으며 각 위치의 "앞에 나온 같은 글자 수" `occ[i]`를 미리 세어 두므로 전체 $O(n + sigma)$이다. `with_sentinel`은 본문에 0 바이트가 있으면 거부한다. 감시 문자가 본문에 섞이면 LF 매핑의 전제가 깨져 엉뚱한 텍스트가 복원되기 때문이다.

== FM-인덱스와 후방 검색

=== 후방 검색

접미사 배열에서 패턴 $P$로 시작하는 접미사들은 연속 구간을 이룬다. FM-인덱스는 이 구간을 *패턴의 마지막 글자부터* 거꾸로 좁혀 간다. 이미 $P$의 접미사 $P[k..m)$로 시작하는 행 구간 $[s p, e p)$를 안다고 하자. 그 가운데 행의 마지막 글자 $L$이 $c = P[k-1]$인 것들만 골라 LF로 옮기면, $c P[k..m)$으로 시작하는 행 구간이 된다. LF 매핑은 같은 글자에 대해 순서를 보존하므로 결과도 연속 구간이다.

#theorem("후방 검색")[
  $[s p, e p)$가 문자열 $Q$로 시작하는 행 구간이면, $c Q$로 시작하는 행 구간은
  $ [C[c] + "rank"_c (L, s p), quad C[c] + "rank"_c (L, e p)) $
  이다. 구간이 비면 $c Q$는 텍스트에 없다.
]

시작 구간은 전체 $[0, n)$(빈 문자열)이다. 글자마다 rank 질의 두 번이므로, rank가 $O(1)$이면 count는 $O(m)$, 웨이블릿 트리로 $O(log sigma)$이면 $O(m log sigma)$다. *텍스트 길이 $n$이 시간에 나타나지 않는다.* 31억 글자 유전체에서 20글자 패턴을 세는 데 rank 질의 40번이면 된다.

#figure(image("/figures/ch38/backward-search.svg", width: 98%), caption: [`banana`에서 `ana`를 후방 검색하는 과정. 패턴을 오른쪽 글자부터 읽으며 행 구간을 좁힌다. 마지막 구간 $[2, 4)$의 두 행이 `ana`로 시작하는 접미사(위치 3, 1)다.])

그림을 숫자로 따라가 보자. 처음 구간은 $[0, 7)$이다. 마지막 글자 `a`: $C[a] = 1$, $"rank"_a (L, 0) = 0$, $"rank"_a (L, 7) = 3$이므로 $[1, 4)$. 다음 `n`: $C[n] = 5$, $"rank"_n (L, 1) = 0$, $"rank"_n (L, 4) = 2$이므로 $[5, 7)$. 마지막 `a`: $"rank"_a (L, 5) = 1$, $"rank"_a (L, 7) = 3$이므로 $[2, 4)$. 출현 횟수는 $4 - 2 = 2$다.

=== 위치 찾기: 표본 접미사 배열

count는 구간 크기만 알면 되지만, locate는 구간 안 각 행의 SA 값이 필요하다. 접미사 배열 전체를 두면 압축의 의미가 없다. 그래서 *텍스트 위치가 $s$의 배수인 접미사*의 SA 값만 저장한다(표본 간격 $s$). 행 $i$의 SA 값을 모르면 LF로 한 칸씩 옮긴다. LF는 텍스트에서 한 칸 앞 위치로 가는 것이므로 최대 $s - 1$번 안에 표본이 있는 행에 닿는다. 그 행의 표본 값에 걸음 수를 더하면 원래 행의 SA 값이다.

#theorem("표본 SA의 공간과 시간")[
  표본 간격이 $s$이면 표본은 $ceil(n slash s)$개, 공간은 $(n slash s) log n$비트에 "이 행이 표본인가" 비트 벡터 $n$비트를 더한다. 출현 하나의 위치를 찾는 데 LF를 최대 $s - 1$번 쓴다.
]

#figure(
  table(
    columns: (auto, auto, auto),
    stroke: tbl-stroke, fill: tbl-fill,
    [*표본 간격 $s$*], [*표본 공간 ($n = 3 times 10^9$, 32비트 값)*], [*위치 하나당 LF 최대*],
    [1 (전체 SA)], [12GB], [0],
    [4], [3GB], [3],
    [32], [375MB], [31],
    [128], [약 94MB], [127],
  ),
  caption: [표본 간격에 따른 공간–시간 교환. 실제 도구는 이 값을 설정으로 노출한다.],
)

같은 기법으로 *원문 조각 복원*도 한다. 텍스트 위치 $k s$마다 그 위치의 행 번호(역 SA)를 저장해 두면, 원하는 구간 $[a, b)$의 오른쪽 끝 이후 가장 가까운 표본에서 출발해 LF로 뒤로 걸으며 $L$ 글자를 읽으면 된다. 원문을 따로 보관하지 않아도 되므로 FM-인덱스는 자기 색인이 된다.

#code-file("/code/crates/ch38-fmindex/src/fm.rs")

`range`는 패턴에 감시 문자(0)가 있으면 빈 구간을 돌려준다. 이 검사가 없으면 감시 문자 행을 매칭해 "텍스트 끝을 넘는" 엉뚱한 결과가 나온다. `sa_at`은 표본 비트 벡터의 `rank1`로 표본 배열의 몇 번째 원소인지 찾는다. 표본 위치를 해시 맵에 두지 않고 비트 벡터 + rank로 찾는 것이 간결 자료구조(succinct data structure)의 전형적인 기법이다.

== rank와 select: 간결 비트 벡터

=== 문제

FM-인덱스의 모든 연산은 결국 "$L$의 앞 $i$칸에 글자 $c$가 몇 개인가"로 귀결된다. 먼저 이진 알파벳, 즉 비트 벡터에서 이 질문을 풀자.

#definition("rank와 select")[
  비트 벡터 $B[0..n)$에 대해
  - $"rank"_1 (B, i)$ = $B[0..i)$ 안의 1의 개수, $"rank"_0 (B, i) = i - "rank"_1 (B, i)$,
  - $"select"_1 (B, k)$ = $k$번째(0부터) 1의 위치.
  두 연산은 서로 역함수 관계다: $"rank"_1 (B, "select"_1 (B, k)) = k$.
]

=== 블록 누적과 popcount

나이브한 방법은 매번 앞에서부터 세는 것으로 $O(n)$이다. 모든 $i$의 답을 미리 저장하면 $O(1)$이지만 $n log n$비트로 원래 비트 벡터보다 훨씬 크다. 그 사이의 답이 *블록 누적*이다. 64비트 워드마다 "이 워드 앞까지의 1의 개수"를 저장하면, rank는 누적값 하나와 워드 안의 popcount 한 번으로 끝난다. 현대 CPU는 popcount를 명령어 하나(`POPCNT`, ARM의 `CNT`)로 처리한다.

이 장의 `BitVec`이 이 방식이다. 워드당 누적값 하나(64비트)를 저장하므로 보조 공간이 원래 크기와 같다. 실전 구현은 두 단계로 줄인다. 큰 블록(예: 512비트)마다 절대 누적값을, 그 안의 작은 블록(64비트)마다 *큰 블록 시작부터의* 상대 누적값을 짧은 정수(9–10비트)로 저장한다. 그러면 보조 공간이 원래의 수 % 수준으로 줄고 rank는 여전히 상수 시간이다. 이론적으로는 $n + o(n)$비트에 $O(1)$ rank·select가 가능하다(제이컵슨 Jacobson 1989, 클라크 Clark 1996).

#code-file("/code/crates/ch38-fmindex/src/bitvec.rs")

select는 rank 위의 이분 탐색으로 $O(log n)$이다. 실전에서는 1의 $k$번째마다 위치를 표본으로 저장해 탐색 범위를 줄이거나, 워드 안에서 $k$번째 1을 찾는 비트 연산(x86의 `PDEP` + `TZCNT`)을 쓴다.

== 웨이블릿 트리

=== 큰 알파벳에서의 rank

DNA처럼 $sigma = 4$이면 글자마다 비트 벡터를 하나씩 두어도 된다($sigma n$비트). 바이트($sigma = 256$)나 단어 ID($sigma$ = 수백만)에서는 너무 크다. 2003년 그로시(Roberto Grossi), 굽타(Ankur Gupta), 비터(Jeffrey Scott Vitter)가 제안한 *웨이블릿 트리*(wavelet tree)는 $n ceil(log_2 sigma)$비트로 임의 글자의 rank를 $O(log sigma)$에 답한다.

#definition("웨이블릿 트리")[
  알파벳 구간 $[a, b)$를 담당하는 노드는, 자기에게 온 부분 수열의 각 글자가 오른쪽 절반 $[m, b)$에 속하면 1, 왼쪽 절반 $[a, m)$이면 0인 비트 벡터를 저장한다. 0인 글자들을 순서대로 모아 왼쪽 자식에, 1인 글자들을 오른쪽 자식에 보낸다. 구간에 글자가 하나뿐이면 잎이다.
]

#figure(image("/figures/ch38/wavelet-tree.svg", width: 92%), caption: [`abracadabra`의 웨이블릿 트리. 각 노드는 글자 열(회색, 실제로는 저장하지 않는다)과 비트 열만 가진다. 아래로 내려가며 rank로 위치를 옮겨 `r`의 개수를 센다.])

=== 연산

- *access(i)*: 루트에서 $B[i]$를 보고 0이면 왼쪽, 1이면 오른쪽으로 간다. 자식에서의 위치는 $"rank"_0 (B, i)$ 또는 $"rank"_1 (B, i)$다. 잎에 닿으면 그 글자다.
- *rank(c, i)*: $c$가 속한 쪽으로 내려가며 $i arrow.l "rank"_(b) (B, i)$로 바꾼다. 잎에서의 $i$가 답이다.
- *select(c, k)*: 잎까지 내려가 경로를 기록한 뒤, 올라오며 $k arrow.l "select"_(b) (B, k)$로 바꾼다.
- *quantile(l, r, k)*: 구간 $[l, r)$의 $k$번째 작은 값. 노드에서 구간 안 0의 개수 $z$를 rank 두 번으로 구하고, $k < z$이면 왼쪽, 아니면 $k arrow.l k - z$로 오른쪽으로 간다.

모두 트리 높이만큼, 즉 $O(log sigma)$번의 rank(또는 select)다. quantile은 웨이블릿 트리가 FM-인덱스 밖에서도 인기 있는 이유다. "배열 구간의 중앙값", "구간에서 $x$ 이하 값의 개수", "구간의 서로 다른 값 상위 $k$개" 같은 질의를 정적 배열에서 $O(log sigma)$에 답한다. 대회 프로그래밍에서는 영속 세그먼트 트리의 가벼운 대안으로 쓰인다.

#code-file("/code/crates/ch38-fmindex/src/wavelet.rs")

이 구현은 알파벳을 바이트 값의 중간점으로 나누므로 최대 높이 8이다. 실제로 나타나지 않는 글자 구간에는 노드를 만들지 않는다(`build`가 빈 수열이면 `None`). 테스트는 무작위 바이트 수열에서 access, rank, select, quantile을 모두 나이브 계산과 비교한다.

=== 변형: 웨이블릿 행렬과 허프만 모양

포인터로 연결된 트리는 노드마다 비트 벡터가 따로 있어 작은 노드가 많으면 낭비가 크다. 클로드(Francisco Claude)와 나바로(Gonzalo Navarro)의 *웨이블릿 행렬*(wavelet matrix, 2012)은 각 층의 비트를 하나의 길이 $n$ 비트 벡터에 모으고, 0인 원소를 모두 앞쪽, 1인 원소를 뒤쪽으로 안정 분할하는 방식으로 층을 쌓는다. 포인터가 없고 층이 정확히 $ceil(log_2 sigma)$개라 큰 알파벳에서 빠르다.

또 하나의 변형은 *허프만 모양 웨이블릿 트리*다. 트리 모양을 균형 이진 트리 대신 글자 빈도의 허프만 트리로 만들면, 자주 나오는 글자는 얕은 곳에 놓여 전체 비트 수가 $n (H_0 + 1)$ 정도로 줄어든다. BWT를 웨이블릿 트리에 담을 때 문맥별로 나눠 압축하면 $n H_k$에 가까운 공간을 얻는다. 이것이 FM-인덱스가 "압축된" 색인이 되는 원리다.

#figure(
  table(
    columns: (auto, auto, auto, auto),
    stroke: tbl-stroke, fill: tbl-fill,
    [*rank 구조*], [*공간*], [*rank 시간*], [*적합한 경우*],
    [글자별 비트 벡터], [$sigma n$ + o], [$O(1)$], [DNA처럼 $sigma$가 매우 작을 때],
    [글자별 누적 표본(Occ 표)], [$(sigma n slash s) log n$], [$O(s)$], [단순 구현, 작은 $sigma$],
    [균형 웨이블릿 트리], [$n log sigma$ + o], [$O(log sigma)$], [일반 알파벳],
    [웨이블릿 행렬], [$n log sigma$ + o], [$O(log sigma)$], [큰 알파벳(단어 ID 등)],
    [허프만 웨이블릿 트리], [$n (H_0 + 1)$ + o], [평균 $O(H_0)$], [빈도 편중이 클 때],
  ),
  caption: [BWT 위의 rank를 지원하는 구조 비교.],
)

== 유전체 검색

=== 짧은 조각 정렬 문제

차세대 염기서열 분석기는 DNA를 무작위로 잘게 부숴 길이 100–300 염기 정도의 *짧은 읽기*(short read)를 대량으로 읽는다. 사람 한 명의 유전체를 30배 깊이로 읽으면 읽기가 수억 개다. 각 읽기가 참조 유전체(약 31억 염기)의 어디에서 왔는지 찾는 일이 *읽기 정렬*(read alignment) 또는 *매핑*(mapping)이다. 읽기에는 측정 오류와 개인 간 차이가 섞여 있으므로 정확히 일치하는 위치뿐 아니라 몇 글자 다른 위치도 찾아야 한다.

FM-인덱스는 이 문제에 거의 맞춤형이다. 참조 유전체는 한 번 색인하면 수년간 바뀌지 않고, 질의는 수억 번이다. 색인이 수 GB이므로 일반 서버 메모리에 들어간다. count가 $O(m)$이라 읽기 길이에만 비례한다.

=== 불일치 허용: 후방 검색의 가지치기

후방 검색은 한 글자씩 구간을 좁히는 과정이므로, 각 단계에서 "패턴 글자 대신 다른 글자"를 넣어 보는 *백트래킹*으로 불일치를 허용할 수 있다. 불일치를 $k$개까지 허용하면 탐색 트리가 $O((3m)^k)$로 커지지만, 구간이 비는 순간 가지를 자르므로 실제로는 훨씬 작다. Bowtie는 이 방식에 "앞쪽 절반은 정확히 일치" 같은 휴리스틱을 더했고, BWA는 참조의 *뒤집힌* 문자열의 FM-인덱스를 함께 써서 가지치기에 쓸 하한을 계산했다.

=== 씨앗과 확장

현대 도구(BWA-MEM, Bowtie2)는 *씨앗과 확장*(seed-and-extend) 전략을 쓴다. 읽기에서 참조와 정확히 일치하는 긴 조각(씨앗)을 FM-인덱스로 찾는다. BWA-MEM은 더 늘릴 수 없는 최대 정확 일치(SMEM, supermaximal exact match)를 씨앗으로 쓴다. 씨앗 위치마다 locate로 참조 좌표를 얻고, 그 주변에서 동적 계획법(스미스–워터먼 정렬, 『알고리즘 바이블』의 동적 계획법 장)으로 오류를 허용하는 정밀 정렬을 한다. FM-인덱스는 후보를 빠르게 줄이는 거름망이고, 정밀 비교는 작은 영역에서만 한다.

이 구조에서 시간이 많이 드는 곳은 세 군데다. 씨앗 찾기(후방 검색, rank 질의의 메모리 접근), 위치 찾기(표본 SA까지 LF 걷기), 그리고 정밀 정렬이다. rank 질의는 거대한 색인의 무작위 위치를 읽으므로 캐시 미스가 지배한다. 그래서 실전 FM-인덱스는 글자별 Occ 값과 BWT 조각을 한 캐시 라인(64바이트)에 함께 넣는 배치를 쓴다.

=== 반복이 많은 컬렉션과 r-인덱스

수천 명의 유전체를 함께 색인하면 서로 99.9% 같으므로 BWT에 같은 글자의 긴 연속(run)이 생긴다. 연속 구간 수를 $r$이라 하면 BWT는 $O(r)$ 공간으로 연속 길이 부호화된다. 문제는 표본 SA였다. 표본 간격 $s$의 SA는 여전히 $n slash s$에 비례한다. 가기(Travis Gagie), 나바로, 프레차(Nicola Prezza)는 2018년 SODA에서 *연속 구간의 경계에서만* SA 값을 저장해도 locate가 가능함을 보여, 전체 공간이 $O(r)$ 워드인 *r-인덱스*를 제안했다. 판유전체(pangenome) 색인 연구의 출발점이 된 결과다.

#lab("압축 색인 조립하기")[
  `code/crates/ch38-fmindex`는 네 모듈로 이루어진다.
  - `bwt.rs`: 감시 문자 처리, 접미사 배열 기반 BWT, 나이브 회전 정렬 BWT, LF 역변환, MTF.
  - `bitvec.rs`: 워드 누적 + popcount rank, 이분 탐색 select.
  - `wavelet.rs`: access, rank, select, quantile을 지원하는 웨이블릿 트리.
  - `fm.rs`: 웨이블릿 트리 위의 FM-인덱스. `count`, `locate`, `extract`, 표본 간격 `step`.

  `./scripts/ctest.sh ch38-fmindex`로 검사한다. 테스트는 (1) 무작위 문자열의 BWT를 나이브 회전 정렬과 비교하고 역변환으로 원문이 돌아오는지, (2) 비트 벡터의 모든 위치에서 rank와 select가 직접 센 값과 같은지, (3) 웨이블릿 트리의 네 연산이 나이브 계산과 같은지, (4) FM-인덱스의 `locate`와 `extract`가 무작위 표본 간격(1–8)에서 원문 직접 검색과 같은지 확인한다.

  ```text
  running 8 tests
  ........
  test result: ok. 8 passed; 0 failed; 0 ignored
  ```

  더 해 볼 것: 표본 간격 `step`을 1, 4, 16, 64로 바꿔 가며 길이 $10^6$ 무작위 DNA에서 `locate`의 시간과 색인 크기를 재고 표로 그려라.
]

#case("인텔 — BWA-MEM2")[
  *문제.* BWA-MEM은 유전체 분석 파이프라인에서 가장 많이 쓰이는 정렬 도구 가운데 하나이고, 대규모 분석에서 계산 시간의 큰 몫을 차지한다. 원 구현은 단일 스레드 성능과 메모리 접근 패턴을 현대 다중 코어 CPU에 맞춰 최적화한 코드가 아니었다.

  *시도.* 인텔 연구진(Vasimuddin Md, Sanchit Misra)은 BWA 저자 헝 리, 그리고 스리니바스 알루루와 함께 출력은 원본과 같게 유지하면서 세 핵심 커널을 다시 설계했다. 씨앗 찾기(SMEM, FM-인덱스 후방 검색), 접미사 배열 조회(SAL, 위치 찾기), 띠 스미스–워터먼(BSW)이다. FM-인덱스는 캐시 라인 단위로 재배치해 rank 질의 한 번이 캐시 미스 한 번 정도가 되게 했고, SAL은 표본 SA 대신 *압축하지 않은 전체 접미사 배열*을 써서 LF 걷기를 없앴다. 정렬 커널은 SIMD로 벡터화했다.

  *지표와 결과.* IPDPS 2019 논문은 커널별로 SMEM 2배, SAL 183배, BSW 8배의 속도 향상을 보고했다. 독립 평가(DNAnexus, 2020)에서는 클라우드 인스턴스에서 전체 실행이 약 2배 빨라졌지만, 색인이 (압축 아카이브 기준) 약 3.3GiB에서 약 30GiB로 커졌다. 커널 속도와 전체 파이프라인 속도는 다르며, 공간을 시간과 바꾼 전형적인 설계다. 이후 bwa-mem2 프로젝트는 색인 형식을 바꿔 디스크 크기를 8배, 메모리 크기를 4배 줄였다고 밝혔다. 이 장의 표본 간격 표에서 $s = 1$을 고른 것이 SAL 183배의 정체이고, 그 대가가 색인 크기라는 점을 기억하자.
]

#paper("BWT에서 r-인덱스까지")[
  - M. Burrows, D. J. Wheeler, "A Block-sorting Lossless Data Compression Algorithm", DEC SRC Research Report 124, 1994. 회전 정렬 변환과 MTF를 결합한 압축기를 제안했다.
  - P. Ferragina, G. Manzini, "Opportunistic data structures with applications", FOCS 2000(저널판 "Indexing compressed text", _Journal of the ACM_ 52(4), 2005). BWT 위의 후방 검색과 표본 SA로 압축된 공간에서 count·locate를 지원하는 FM-인덱스를 제시했다.
  - R. Grossi, A. Gupta, J. S. Vitter, "High-order entropy-compressed text indexes", SODA 2003. 웨이블릿 트리를 도입해 큰 알파벳에서 $n H_k$에 가까운 공간을 달성했다.
  - B. Langmead, C. Trapnell, M. Pop, S. L. Salzberg, "Ultrafast and memory-efficient alignment of short DNA sequences to the human genome", _Genome Biology_ 10, 2009 (Bowtie). H. Li, R. Durbin, "Fast and accurate short read alignment with Burrows–Wheeler transform", _Bioinformatics_ 25(14), 2009 (BWA).
  - T. Gagie, G. Navarro, N. Prezza, "Optimal-time text indexing in BWT-runs bounded space", SODA 2018(저널판 _Journal of the ACM_, 2020). 연속 구간 수 $r$에 비례하는 공간의 r-인덱스.
  - Vasimuddin Md, S. Misra, H. Li, S. Aluru, "Efficient architecture-aware acceleration of BWA-MEM for multicore systems", IPDPS 2019.
]

== 안전과 신뢰

*질의 폭주(locate DoS).* count는 텍스트 길이와 무관하게 빠르지만, locate는 출현 수 $"occ"$에 비례하고 출현 하나마다 LF를 최대 $s$번 걷는다. 유전체에서 `A` 한 글자, 영어 텍스트에서 `e` 한 글자로 locate를 요청하면 출현이 수억 개다. 공개 검색 서비스라면 공격자가 짧은 패턴만 반복 요청해 서버를 묶어 둘 수 있다. 먼저 count로 출현 수를 확인하고 한도를 넘으면 거절하거나 일부만 돌려주며(페이지 나누기), 최소 패턴 길이를 정해야 한다.

*개인정보: 색인은 원문이다.* 자기 색인은 원문을 완전히 복원할 수 있다. "압축된 색인만 공유했으니 원문은 공유하지 않았다"는 주장은 성립하지 않는다. 유전체는 본인과 가족을 식별하는 극도로 민감한 정보다. 유전체 색인 파일은 원본 데이터와 같은 수준으로 접근 통제와 암호화를 적용해야 한다. 색인이 아니라 질의 결과(count)만 공개하는 경우에도, 충분히 많은 질의를 조합하면 특정인의 변이를 추정할 수 있다는 연구들이 있으므로 질의 수와 정밀도를 제한해야 한다.

*압축 해제기의 메모리 오류.* BWT 기반 압축기는 역변환 중에 입력에서 읽은 값(원점 행 번호, 허프만 표, 선택자 수)으로 배열을 인덱싱한다. 이 값을 검증하지 않으면 조작된 압축 파일이 범위 밖 쓰기를 일으킨다. bzip2도 이 계열의 취약점이 여러 차례 보고되어 패치되었다. 신뢰할 수 없는 압축 파일을 다루는 코드는 경계 검사가 강제되는 언어로 쓰거나, 모든 헤더 값을 검증하고 퍼징(fuzzing)으로 검사해야 한다. 이 장의 `inverse`는 Rust의 경계 검사 덕분에 잘못된 입력에서 패닉으로 멈추지 메모리를 망가뜨리지 않지만, 서비스에서는 패닉도 장애이므로 `Result`로 검증하는 판을 두는 것이 좋다.

*감시 문자와 입력 검증.* 감시 문자가 본문에 섞이면 BWT가 되돌려지지 않는다. 사용자 입력을 색인할 때는 알파벳을 검증하고, 감시 문자 후보를 본문에서 제외해야 한다. 이 장의 `with_sentinel`은 0 바이트를 거부한다.

#security[
  - *locate 상한*: count로 출현 수를 먼저 보고, 한도를 넘는 locate는 거절하거나 나눠서 돌려준다. 최소 패턴 길이를 둔다.
  - *색인 = 원문*: 자기 색인은 원문 복원이 가능하므로 원문과 같은 보호 등급을 적용한다.
  - *질의 결과 누출*: 민감 데이터의 count 질의도 횟수·정밀도를 제한한다.
  - *역변환 입력 검증*: 원점 행 번호가 범위 안인지, 글자 빈도의 합이 블록 길이와 같은지 확인한 뒤 역변환한다. 퍼징을 상시로 돌린다.
  - *알파벳 검증*: 감시 문자가 본문에 없음을 확인한다.
  - *정수 폭*: 표본 SA와 C 배열의 정수 폭이 입력 길이를 감당하는지 확인한다.
]

== 요약

- 접미사 배열은 원문의 수십 배 공간을 쓴다. 압축 색인은 원문의 압축 크기에 가까운 공간으로 count·locate·extract를 지원한다.
- BWT는 정렬된 회전의 마지막 열이며, 정렬된 접미사 각각의 바로 앞 글자다. 같은 문맥 앞의 글자를 모아 압축이 잘 된다.
- LF 매핑은 $L$과 $F$에서 같은 글자의 순서가 같다는 성질로, BWT를 $O(n)$에 되돌린다.
- FM-인덱스의 후방 검색은 패턴을 뒤에서부터 읽으며 rank 질의 두 번씩으로 구간을 좁힌다. count 시간은 텍스트 길이와 무관하다.
- 표본 SA는 locate와 extract를 가능하게 하며, 표본 간격이 공간과 시간을 맞바꾼다.
- rank/select 비트 벡터는 블록 누적과 popcount로 상수 시간 rank를 준다. 웨이블릿 트리는 이를 큰 알파벳으로 넓혀 $O(log sigma)$의 rank, select, 구간 분위수를 준다.
- BWA와 Bowtie는 FM-인덱스로 유전체 읽기 정렬을 노트북 메모리 안에서 가능하게 했다.
- 압축 색인은 locate 폭주, 원문 유출, 역변환 메모리 오류로 무너질 수 있다.

#exercises(
  [`mississippi$`의 BWT를 회전 행렬로 구하고, 접미사 배열 공식 $L[i] = T["SA"[i] - 1]$로도 구해 같은지 확인하라.],
  [BWT `ard$rcaaaabb`를 LF 매핑으로 되돌려라.],
  [`mississippi`에서 `ssi`를 후방 검색하라. 각 단계의 $[s p, e p)$를 적어라.],
  [표본 간격이 $s$일 때 locate 한 번의 최악 시간과 평균 시간을 구하라. 왜 텍스트 위치 기준 표본이 행 번호 기준 표본보다 좋은가?],
  [이 장의 `BitVec`을 2단 블록(512비트 큰 블록, 64비트 작은 블록, 작은 블록 누적은 `u16`)으로 바꿔 보조 공간을 줄이고, 기존 테스트가 통과하는지 확인하라.],
  [웨이블릿 트리로 "구간 $[l, r)$에서 값이 $x$ 이하인 원소의 개수"를 $O(log sigma)$에 구하는 함수를 작성하라.],
  [*(코딩)* `FmIndex`에 불일치를 최대 $k$개 허용하는 count를 백트래킹 후방 검색으로 구현하고, 무작위 텍스트에서 나이브한 해밍 거리 검색과 비교하라.],
  [*(코딩)* 웨이블릿 행렬을 구현하고, `WaveletTree`와 무작위 연산 시퀀스로 결과를 비교하라. $sigma = 2^(16)$인 정수 수열에서 두 구조의 메모리를 비교하라.],
  [*(코딩)* bzip2 축소판을 만들어라: 블록 BWT → MTF → 0 연속 길이 부호화 → 정적 허프만 부호. 영어 텍스트에서 압축률을 재고, 역변환에 들어가는 모든 헤더 값을 검증하라.],
  [BWT의 연속 구간 수 $r$을 세는 함수를 작성하고, 같은 문자열을 1번, 10번, 100번 이어 붙였을 때 $n slash r$이 어떻게 변하는지 관찰하라. r-인덱스가 왜 반복 컬렉션에 유리한지 설명하라.],
)

=== 더 읽을거리

- G. Navarro, _Compact Data Structures: A Practical Approach_, Cambridge University Press, 2016. rank/select, 웨이블릿 트리, FM-인덱스를 가장 체계적으로 다룬 교과서.
- V. Mäkinen, D. Belazzougui, F. Cunial, A. I. Tomescu, _Genome-Scale Algorithm Design_, Cambridge University Press, 2015. BWT와 FM-인덱스의 생물정보학 응용.
- M. Burrows, D. J. Wheeler, "A Block-sorting Lossless Data Compression Algorithm", DEC SRC Research Report 124, 1994.
- P. Ferragina, G. Manzini, "Opportunistic data structures with applications", FOCS 2000.
- R. Grossi, A. Gupta, J. S. Vitter, "High-order entropy-compressed text indexes", SODA 2003.
- G. Jacobson, "Space-efficient static trees and graphs", FOCS 1989.
- F. Claude, G. Navarro, "The wavelet matrix", SPIRE 2012.
- H. Li, R. Durbin, "Fast and accurate short read alignment with Burrows–Wheeler transform", _Bioinformatics_ 25(14), 2009.
- B. Langmead et al., "Ultrafast and memory-efficient alignment of short DNA sequences to the human genome", _Genome Biology_ 10, 2009.
- T. Gagie, G. Navarro, N. Prezza, "Optimal-time text indexing in BWT-runs bounded space", SODA 2018.
- Vasimuddin Md, S. Misra, H. Li, S. Aluru, "Efficient architecture-aware acceleration of BWA-MEM for multicore systems", IPDPS 2019 (arXiv:1907.12931).
- DNAnexus 블로그, "BWA-MEM2 review", 2020-03-10.
- bwa-mem2 GitHub 저장소 README (github.com/bwa-mem2/bwa-mem2).
