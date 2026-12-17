# 자아(Self) 모델 제안서 v0.2 — 파일만이 세계이고, 나머지는 자아다

상태: **제안(2026-12-14). 2026-12-14 사용자 결정 17개와 §11의 O1·O2·O3·O4·O6 결정을 본문으로 삼았다. 코드·규범 명세는
바꾸지 않았다.** 「가칭」으로 적은 저장 칸·도구 이름과 §11의 남은 미결 항목(O5·O7·O8)은 결정이 아니다.

두 벤치마크 run에서 본 관리 행동과 그 보완 제안은 [자아 기억 관리 보완안 v0.1](Self_Memory_Use_And_Confirmation_v0.1.md)에
있다(2026-12-15, 제안).

이 문서는 [v0.1](Self_Knowledge_Memory_Objects_v0.1.md)을 대체한다. 결정의 원문과 그에 이른 검토는
[자아 중심 Step 검토](Self_Centered_Step_Audit_v0.1.md) 맨 앞 「2026-12-14 사용자 결정」 절에 있다. 이 문서에서
「결정 n」은 그 절의 번호를 가리킨다.

약어 풀이: 세계 = 파일시스템. 작업 폴더 = 지금 살아 있는 세계. 세계 판 = GIL이 보관한 Snapshot(바뀌지 않는 과거의 세계).
Existence = 프로젝트 안에서 모델·세션을 넘어 지속되는 행동 주체. Journey = 그 주체의 append-only 기록. Node = Chain·Cycle·Step.
Verify = 작업 폴더에서 실행·관측하는 Step. revisit = 과거 지점으로 돌아가 세계를 그 판으로 복원하는 일.

---

## 0. 한눈에

```text
세계  =  파일시스템. 작업 폴더와 그 보관 판(Snapshot)뿐이다.             (결정 1 — 변하지 않는 원칙)
자아  =  그 밖의 모든 기록.
         ├─ Node 고정 기록   각 Step이 그 자리에 남기는, 다시 봐도 같은 기록
         ├─ Knowledge        출처가 특정 세계 판·특정 위치·특정 파일인 명제        (결정 10)
         ├─ Memory           출처가 세계 밖인 명제, 그리고 행동 규약              (결정 6·10)
         ├─ Relations        출처의 등록부 — 사용자, 외부 자료·도구·평가자        (결정 4·10)
         └─ Will             지금 하려는 행동 하나
         Knowledge와 Memory는 장기·단기 기억 풀에 있고, 매 Step 닫을 때 관리한다  (결정 11–12)

하나의 버전  =  (세계 판 W_n, 자아 판 S_n)   ← Node가 이미 지닌 snapshot_ref · journey_ref
```

---

## 1. 왜 다시 쓰는가

v0.1은 지금 구현의 경계를 받아들였다. Report와 Graph는 세계(Lineage) 쪽에 두고, 자아는 거기 적힌 `lesson`을 가리키는
색인만 가지게 했다. 검토([자아 중심 Step 검토](Self_Centered_Step_Audit_v0.1.md))에서 드러난 것은 셋이다.

1. **기본 명세는 처음부터 파일만 복원했다.** §2의 세 기록은 Existence(유지), Reasoning·Knowledge(축적), Artifact(복원)이다.
   세계를 Report와 Graph까지 넓힌 것은 Time Model §9(「Report는 Lineage에 속한다」)였다. 사용자는 이 확장이 프로토타입을
   세계 쪽으로 치우치게 했다고 판단했다(결정 1).
2. **네 Cycle 가운데 Survey와 Explore의 기록은 거의 전부가 자아다.** 지금 GIL은 그것을 세계 Graph의 한 자리에 둔다.
   그래서 Chain을 넘으면 사라지고 출처도 지워진다.
3. **프로토타입은 이미 이름 없는 자아를 쓰고 있다.** `surveyed`·`explored`·`planned`·`first_way`(`src/approved_plan.rs`)는
   이전 Step의 Report 칸을 「가장 최근 것」으로 다시 읽는다. 이 조회들은 Chain에서 끊기고, 최근 값이 앞의 값을 가리고,
   출처를 버린다. `switch_when`은 기본 명세 §3.2의 Prospective Memory를 Hypothesis 칸으로 재발명한 것이다.

---

## 2. 세계와 자아의 경계

### 2.1 세계는 파일시스템이다 (결정 1)

세계는 둘로만 이루어진다.

| | 무엇 | 성질 |
|---|---|---|
| **작업 폴더** | 지금 살아 있는 세계 | Verify만 실행·관측·변경한다 |
| **세계 판** | GIL이 보관한 Snapshot | 바뀌지 않는다. 읽는 것은 기록을 읽는 것이다 |

Report, Graph, 판정, 세계에 대한 서술, 승인, 문답은 세계가 아니다. Monitor 그림, 시각 증거의 표시 정보도 세계가 아니다.
시각 증거 **파일**은 세계 판 안에 있으므로 세계다.

### 2.2 단계 원칙의 재해석 (결정 13)

> **모든 Step은 자아를 읽고 쓴다. 작업 폴더를 실행·관측·변경하는 Step은 Verify뿐이다.**

- 「Define은 쓰기만 하고 실행하지 않는다」는 「Define은 자아를 쓰고 세계를 실행하지 않는다」로 읽는다. 기억 관리(§5)도
  자아를 쓰는 일이므로 모든 Step이 한다.
- 세계 판(Snapshot)을 읽는 일은 기록을 읽는 일이다. 예를 들어 Analysis가 Verify의 증거 파일을 인용하는 것은 허용된다.
  작업 폴더를 새로 관측하는 일은 Verify의 몫이다.
- 기본 명세 §23 규칙 5(「Artifact를 변경하고 snapshot을 확정할 수 있는 Step은 Verify뿐」)는 그대로다.

### 2.3 하나의 버전

Node는 이미 `snapshot_ref`(세계 판, Verify만 직접 저장하고 나머지는 유도)와 `journey_ref`(자아 판)를 지닌다.
**이 짝이 「하나의 버전」이다.** 저장 구조를 새로 만들 필요가 없고, 그 의미만 바로 세운다.

```text
V_n = ( W_n = 그 Node가 서 있는 세계 판 ,  S_n = 그 Node를 닫으며 확정한 자아 판 )
```

### 2.4 추적 정책은 세계의 경계 정의다 (결정 8)

`.gilignore`의 승인 정책은 「무엇이 세계인가」를 정한다. 세계는 하나이므로 정책은 Existence마다 다를 수 없다.
그래서 정책은 **자아도 세계 내용도 아닌, 프로젝트 수준의 세계 경계 정의**로 둔다. 승인 원장과 그 계약(전이 계약 §5)은
그대로이고, 소속 설명만 바꾼다. Artifact Model §3의 「기록은 자아의 시간선을 따른다」는 「프로젝트의 경계 원장을 따른다」로
고친다. 원장이 앞으로만 갱신되고 복원 때 되감기지 않는다는 성질은 바뀌지 않는다.

---

## 3. 자아의 구성

### 3.1 Node 고정 기록

각 Step이 닫힐 때 남기는 기록이다. 잣대(Define의 문제·성공 조건, Hypothesis의 가설·변경·guardrail), 관측 서술(Verify의
실행·결과), 판정(Analysis의 적합·충족, Outcome의 verdict), 이동(next_direction), 문답 원문(Question)이 여기에 든다.

- **그 Node에서 바뀌지 않는다.** Time Model §17의 Lineage Invariant(같은 Closed Node는 언제 봐도 같다)는 자아가
  append-only이기 때문에 그대로 지켜진다. 바뀌는 것은 이 기록의 소속(세계 → 자아)뿐이다.
- **기억 풀에 들어가지 않는다.** 승격·망각의 대상이 아니다. Context에는 지금처럼 거리에 따른 해상도(Context Model §2)로
  투영한다.
- 증거 없는 해석도 여기 남는다(결정 7). 이것이 Knowledge가 되려면 파일을 출처로 가져야 한다.

### 3.2 Knowledge — 추적 세계에 출처를 둔 명제 (결정 7·10)

> **Knowledge 항목은 출처가 특정 세계 판의 특정 위치의 특정 파일인 명제다.**

```yaml
- id: K12
  text: "sales.csv의 currency 열에는 KRW와 USD 두 값만 있다"
  source:
    snapshot: snapshot:A3                 # 특정 세계 판
    path: evidence/currency-count.txt     # 특정 파일
    at: L1-L3                             # 특정 위치 — 텍스트 파일의 줄 범위
  formed_at: step:C2/S4
```

출처의 꼴은 파일 종류에 따라 둘이다(O1 결정).

| 파일 | 출처 | 예 |
|---|---|---|
| 텍스트 | 세계 판 + 파일 경로 + 줄 범위(`at`) | `{ snapshot: snapshot:A3, path: evidence/currency-count.txt, at: L1-L3 }` |
| 이미지·바이너리 | 세계 판 + 파일 위치 + 파일 이름 (`at` 없음) | `{ snapshot: snapshot:A6, path: evidence/charts/weekly.png }` |

- **객관성의 뜻은 「누구든 그 판의 그 파일로 다시 확인할 수 있다」이다.** Core는 `snapshot`이 실재하는지, 그 판의
  manifest에 `path`가 있는지를 검사한다. 명제가 그 위치의 내용과 맞는지는 Core가 판정하지 않는다. 그것은 모델과 사람이
  다시 확인할 수 있게 열어 두는 것이다.
- Knowledge는 「추적 세계에 X가 있다·보인다」이다. 「바깥에서 X가 참이다」가 아니다. 웹 문서를 프로젝트에 저장했다면
  「저장한 문서에 X라고 적혀 있다」는 Knowledge이고, X의 진위는 Memory(출처: 그 웹 자료)다.
- 출처 판이 지금 세계 판과 달라도 Knowledge는 여전히 객관적이다. 「A3에서 본 것」이기 때문이다. 다만 지금 세계에 더는
  해당하지 않으면 에이전트가 매 Step 관리에서 내려놓는다(결정 11).

### 3.3 Memory — 세계 밖에 출처를 둔 명제와 규약 (결정 6·10)

| 꼴 | 뜻 | 출처 | 예 |
|---|---|---|---|
| `claim` | 세계 밖에서 온 명제 | Relation(누가·어디서) | 「마감은 금요일이다」(U1), 「라이브러리 2.x는 API가 다르다」(문서 URL) |
| `rule` | 행동 규약 (Retrospective) | 스스로 형성(반성) 또는 합의(U1) | 「통화를 먼저 환산한다」(반성), 「보고는 짧게」(U1) |
| `when` | 조건부 규약 (Prospective) | 스스로 형성 또는 합의 | 「측정이 n²로 늘면 → 색인 방식으로 옮긴다」(반성), 「릴리즈 직전 → 전체 테스트」(U1) |

```yaml
- id: M7
  form: claim
  text: "마감은 금요일 18시다"
  source: { relation: relation:R1, said_in: step:C1/S2 }    # U1의 원문 응답
  formed_at: step:C1/S3
- id: M9
  form: rule
  text: "통화가 섞인 입력은 집계 전에 먼저 환산한다"
  source: { reflected_in: step:C3/S9 }                       # 스스로 형성한 규약
  formed_at: step:C3/S9
- id: M10
  form: when
  when: "같은 입력에서 측정 시간이 입력 크기의 제곱으로 는다"
  text: "색인 방식으로 옮긴다"
  source: { reflected_in: step:C4/S3 }
  formed_at: step:C4/S3
```

- **반성(Outcome의 `lesson`)은 스스로 형성한 규약이다**(결정 6). 반성 가운데 파일 증거가 있는 사실 부분은 Knowledge로 간다.
- **사용자 출처 Memory는 특별히 보호한다**(결정 11e, §5.4).
- 사용자와의 합의는 **Existence별**이다(결정 4). 다른 Existence는 이 Memory를 물려받지 않는다.
- Prospective Memory의 조건이 왔는지 판정하는 자동 장치는 두지 않는다. 모델이 판단하고, 그 근거로 Will을 건다.

### 3.4 Relations — 출처의 등록부 (결정 4·10)

```yaml
relations:
  - id: R1
    with: participant:U1
    description: "프로젝트를 함께 만드는 동등한 협력자. 사용자가 알려 준 호칭으로 불린다"
  - id: R2
    with: "pandas 2.2 공식 문서 (https://…)"
    description: "참조 자료"
  - id: R3
    with: "과제 채점기"
    description: "결과를 판정하는 외부 존재. 판정 척도는 M12"
```

- Relations는 **누구·무엇과 관계하는가**만 적는다. 그들에게서 들은 내용은 Memory이고, Memory의 `source`가 Relation을
  가리킨다.
- 관계 사건의 원문(Question의 문답, Synthesis의 승인)은 Node 고정 기록이다. Memory의 `said_in`이 그 자리를 가리킨다.
- Existence별이다(결정 4). Existence Model §4의 최소 꼴(`with`, `description`)을 그대로 쓴다.

### 3.5 Will과 Existence State

- **Will**은 바꾸지 않는다(Will Model).
- **Existence State**는 이 제안의 범위 밖이다. 이번 결정들은 그 내용을 정하지 않았다(§11).

---

## 4. 기억 풀 — 장기·단기 (결정 11–11e)

### 4.1 상태와 전이

Knowledge와 Memory는 출처만 다를 뿐 같은 성질이다. 모든 항목은 아래 셋 중 한 상태에 있다.

```text
                  승격
      ┌─────────────────────────┐
      │                         ▼
   [단기] ◀───── 강등 ────── [장기]
    │  ↺ 유지                      ✕ 바로 망각할 수 없다
    │ 망각
    ▼
  [망각] ───── 회상 ─────▶ [단기]
```

| 전이 | 누가·언제 | 규칙 |
|---|---|---|
| (생성) → 단기 | 매 Step | 새 항목은 단기로 시작한다. 같은 닫기에서 바로 승격할지는 에이전트가 판단한다(O2 결정) |
| 단기 → 장기 (승격) | 매 Step | 중요하거나 Cycle·Chain을 넘어 지닐 가치가 있을 때 |
| 단기 → 단기 (유지) | 매 Step | |
| 단기 → 망각 | 매 Step | 더는 필요 없을 때. 사용자 출처 Memory는 §5.4 |
| 장기 → 단기 (강등) | 매 Step | 수정이 필요하거나, 더는 장기로 지닐 필요가 없을 때 |
| 장기 → 망각 | **불가** | 강등을 거쳐야 한다. 같은 Step 안에서 강등과 망각을 함께 할 수 없다 |
| 망각 → 단기 (회상) | 필요하거나 요구가 있을 때 | §4.3 |

- **단위가 없다**(결정 11). 기억에 Chain·Cycle 범위가 없고, 저절로 일어나는 전이도 없다. 모든 전이는 자아를 갱신하는
  닫기(Step 닫기, 그리고 Cycle·Chain 닫기 — §5.3)의 기억 관리에서 에이전트가 고른다.
- **망각은 삭제가 아니다.** 항목과 전이 기록은 append-only로 남는다. 망각된 항목은 Context에 실리지 않을 뿐이다.

### 4.2 수정 (결정 11b)

이미 아는 것을 출처를 바꾸지 않고 고쳐야 할 때가 있다. revisit 뒤, 또는 실험이 실패해 앞의 해석이 틀렸음을 알았을 때다.

```text
K4 (장기) ── 강등하며 수정 ──▶ K4′ (단기, replaces: K4)        K4 → 대체됨 (투영 중단, 기록 유지)
```

- 수정은 덮어쓰기가 아니라 **대체하는 새 항목**이다. 대체된 항목은 망각과 같이 투영에서 빠지고, 회상할 수 있다.
- 장기 항목을 고치면 고친 항목은 **단기에서 다시 시작한다.** 고친 앎은 다시 쓸모를 보여야 장기로 돌아간다.
- 단기 항목의 수정도 같은 꼴이다(대체하는 새 단기 항목).

### 4.3 회상 (결정 11c·11d)

- **망각된 전체를 보지 않는다.** Context에는 망각된 항목의 원문도 목록도 싣지 않는다.
- 회상은 두 경우에만 한다. (1) 에이전트가 지금 일에 필요한 것이 있다고 판단할 때, (2) 사용자나 다른 요구가 있을 때.
- 회상 도구(가칭 `gil_self_recall`)는 질의에 맞는 망각·대체 항목을 **원문 그대로** 돌려준다. 순위 점수나 요약은
  돌려주지 않는다. 회상한 항목은 다음 Step 닫기에서 단기로 되돌린다.

### 4.4 무엇이 부풀림을 막는가

- **단기:** 단기 항목은 Step 닫기가 승격·망각·수정으로 정할 때까지 단기로 남는다(§5.2, 2026-12-15 개정). 영수증과
  Context가 닫을 때마다 단기 목록을 보여 주므로, 남아 있는 목록 자체가 정리 압력이 된다. Chain을 닫기 전에는 모두 정하라고
  안내한다.
- **장기:** 매 Step 강등을 고려한다(결정 11c). 장기 → 망각은 두 Step 이상을 거쳐야 하므로, 중요한 것을 실수로 잃지 않는다.
- **망각:** Context에 없다. 회상할 때만 꺼낸다.
- 숫자 상한은 없다. 무엇을 지닐지는 모델이 고른다(매직넘버 없음 원칙).

---

## 5. 매 Step 닫기 (결정 12·13)

### 5.1 한 번의 닫기가 확정하는 것

```text
gil close (모든 Step)
  1. Node 고정 기록            그 Step 종류의 문법 칸
  2. 새 자아 항목              Knowledge · Memory (단기로 생성) · Relation
  3. 기억 관리                 단기 항목마다 승격·유지·망각 / 장기 강등(+수정) / 회상한 항목 되돌림
  4. Will 종료                 지금처럼
  5. 새 Journey 판             위 전부를 담는다
  (Verify만) 작업 폴더 → 새 세계 판
```

1–5는 하나의 state 교체로 확정한다. 하나라도 거절되면 아무것도 저장되지 않는다(Existence Model §4의 원자성).

### 5.2 기억 관리 칸 (가칭)

```yaml
self:
  new:
    - { kind: knowledge, text: "...", source: { snapshot: snapshot:A5, path: evidence/run.txt, at: L4-L9 } }
    - { kind: memory, form: rule, text: "...", source: { reflected_in: this } }
  manage:
    promote: [K9]                  # 단기 → 장기
    keep:    [K11, M8]             # 단기 유지
    forget:  [K10]                 # 단기 → 망각
    demote:                        # 장기 → 단기
      - id: K4
        revise: { text: "...", source: { snapshot: snapshot:A5, path: data/sales.csv, at: L1 } }
    recall:  [K2]                  # 망각 → 단기
```

- **단기 항목은 한 닫기에서 많아야 한 곳에 나온다.** 두 번 나오면 닫기를 거절한다. **적지 않은 단기 항목은 유지(`keep`)로
  본다**(2026-12-15 개정). `keep`은 명시해도 되지만 의무가 아니다.
  - 개정 전에는 단기 항목이 빠지면 닫기를 거절했다(「단기 전수 응답」). 벤치마크 run 49300871992(gpt-6-luna, 9 trial)에서
    이 규칙은 결정을 만들지 못하고 부담만 만들었다. 단기를 계속 유지한 trial 셋은 유지만 적은 닫기가 98–155번, 그로 인한
    거절이 trial마다 약 12번이었고, 계획 제안(`gil_plan_propose`)은 `self`를 실을 수 없어 막혔다(run 49293387317).
- **자아 항목은 종류를 붙여 부른다**: `memory:M1`, `knowledge:K2`. 계획의 주요 문제도 `M1`, `M2`라서, 영수증·거절·Context는
  늘 종류를 붙여 보여 준다. 입력은 `M1`도 받는다.
- `demote`·`recall`은 필요할 때만 적는다. `new`도 없을 수 있다.
- 같은 Step 안에서 `demote`한 항목은 `forget`할 수 없다(§4.1).
- 이 칸은 모든 Step 종류에 공통이다. Step 종류마다 다른 것은 1번 고정 기록의 칸뿐이다.

### 5.3 Journey 판

모든 Step 닫기는 고정 기록을 남기므로 자아를 바꾼다. 그래서 **모든 Step 닫기가 Journey 판을 하나 올린다.** 기억 관리의
결정은 그 판 안에 기록한다. 어느 판에서든 그 시점의 기억 풀(무엇이 장기·단기·망각이었나)을 처음부터 되짚어 계산할 수 있다.
Node의 `journey_ref`가 그 판을 가리키므로, **「이 결정을 내릴 때 무엇을 지니고 있었나」가 결정적으로 재현된다.**

**Cycle·Chain 닫기도 판을 올린다(O3 결정).** Cycle·Chain Report는 자아의 고정 기록이기 때문이다. 이 닫기도 같은 `self` 칸과
같은 규칙(한 닫기에 한 번, 장기는 바로 망각 불가, 사용자 출처 보호)으로 기억을 관리한다.

**기억 소각.** 한 Cycle이나 Chain을 닫으면, 그 범위의 일을 위해서만 지녔던 단기 항목이 쓸모를 다하는 일이 많다. 그 단기
항목들을 망각하는 것을 기억 소각이라 부른다. GIL은 **소각을 유도한다.**

- 닫기 안내(receipt·Context의 다음 행동 줄)는 닫히는 Cycle·Chain 안에서 형성된 단기 항목을 짚고, 그 범위를 넘어 지닐
  이유가 없으면 망각하라고 권한다.
- 유도일 뿐 자동이 아니다. 무엇을 소각할지는 에이전트가 고른다(결정 11 — Cycle 단위의 자동 망각은 두지 않는다).
- 소각은 망각과 같은 전이다. 항목과 기록은 남고 회상할 수 있다. 장기 항목과 사용자 출처 Memory는 소각 대상이 아니다
  (장기는 강등을 먼저 거치고, 사용자 출처는 §5.4를 따른다).

### 5.4 사용자 출처 Memory의 보호 (결정 11e)

출처가 사용자 Relation인 Memory를 `forget`하려면 근거가 둘 중 하나여야 한다.

- **물어서 얻은 답:** 사용자에게 망각해도 되는지 물은 Question의 응답 자리.
- **사용자의 계약 파기:** 사용자가 그 약속을 철회하거나 바꾸겠다고 말한 원문 자리.

```yaml
forget:
  - { id: M7, basis: step:C6/S2 }    # 사용자 응답·철회 원문이 있는 Question 자리
```

Core는 `basis`가 닫힌 Question 자리를 가리키는지 검사한다. 그 원문이 정말 철회인지는 모델과 사람이 읽고 판단한다.
**강등은 보호하지 않는다.** 강등해도 단기로 Context에 남기 때문이다.

---

## 6. 네 Cycle의 기록이 가는 곳

[검토](Self_Centered_Step_Audit_v0.1.md) §3을 결정에 맞춰 고친 것이다. 「고정」은 Node 고정 기록, 「K」는 Knowledge 후보,
「M」은 Memory 후보다. **후보라고 쓴 것은 그 칸이 자동으로 항목이 된다는 뜻이 아니다.** 그 칸에 적힌 내용 가운데 출처가
있는 명제를 에이전트가 `self.new`로 올린다는 뜻이다.

### 6.1 Survey

| Step | 기록 | 가는 곳 |
|---|---|---|
| question | 질문·선택지·원문 응답 | 고정 (관계 사건의 원문) |
| interpretation | `told_given` · `real_input` · `how_much` 류 | **M·claim** (출처 U1). 뒤에 Explore가 파일로 확인하면 K가 생기고, `told_vs_seen`이 둘을 잇는다 |
| | `keep_out` · `deadline` | **M·rule** (출처 U1, 보호) |
| | `look_first` | **M·when** (출처 U1, 보호) |
| | `judged_by` · `reference` | **Relation** + **M·claim** |
| | `user_unknown` | **R1의 description** 또는 **M·claim** |
| outcome | `lesson` | **M·rule** (반성) |
| | verdict · 방향 | 고정 |

### 6.2 Explore

| Step | 기록 | 가는 곳 |
|---|---|---|
| verify | 실행·결과 서술 | 고정 |
| | 증거 파일 | **세계** (그 판) |
| analysis | `given` · `input_kinds` · `by_answer` · `measure` · `only_at_run_time` · `before_judged` | **K** (각 서술이 증거 파일을 인용할 때) |
| | `ran` | 고정 |
| | `how_much` | 요청이 **추적 파일**에 있으면 K, 대화로 받았으면 M·claim(U1). 같은 내용도 출처가 갈래를 정한다 |
| | `reference` | Relation + 돌려 본 결과는 K |
| | `not_seen` · `cannot_be_seen` · `unanswered` | 고정 (모른다는 서술은 출처 파일이 없다). 볼 방법은 M·when 후보 |
| | `told_vs_seen` | 고정 + K와 M·claim의 연결 |
| outcome | `lesson` | M·rule |

### 6.3 Interview

| Step | 기록 | 가는 곳 |
|---|---|---|
| question | 원문 문답 | 고정 (관계 사건). 최초 Interview의 호칭은 R1 |
| interpretation | 읽기 · `unresolved` | 고정 |
| | 계획 초안 (`major_problems` 등) | 고정 (Chain의 잣대) |
| synthesis | 제안·승인 | 고정 (관계 사건) |
| | 승인된 규약 | **M·rule / M·when** (출처 U1, 합의, 보호) |
| outcome | `lesson` | M·rule |

### 6.4 Experiment

| Step | 기록 | 가는 곳 |
|---|---|---|
| define | 문제 · 성공 조건 | 고정 (잣대) |
| hypothesis | 가설 · 변경 · guardrail · `on_arrival` | 고정 (잣대) |
| | `asks` · `other_ways` | M·rule 후보 (문제에 대한 스스로의 앎) |
| | `switch_when` | **M·when** (반성). `first_way` 조회를 대체한다 |
| | `switch_answer` | 고정 (그 M·when을 대어 본 기록) |
| verify | 실행·결과 서술 | 고정 |
| | 변경된 파일·증거 파일 | **세계** (새 판) |
| analysis | 판정 칸 · 증거 품질 칸 | 고정 |
| | `interpretation` 중 증거 파일을 인용한 세계 서술 | **K** (결정 3·7) |
| outcome | verdict · 방향 | 고정 |
| | `lesson` | M·rule, 그 안의 증거 있는 사실은 K |
| | `changed` | 쓰지 않는다 (세계 판 둘의 차이로 계산된다) |

### 6.5 숨은 자아 조회의 대체

| 지금 | 바뀐 뒤 |
|---|---|
| `surveyed(field)` | 장기·단기 기억 풀의 M·claim(출처 U1) |
| `explored(field)` | 기억 풀의 K |
| `first_way(item, "switch_when")` | 기억 풀의 M·when |
| `write_failed_cycles` (실패 Cycle 누적 투영) | 매 Step 기억 관리가 실패에서 지닐 것을 고른다. 전환 기간에는 둘을 함께 두고 측정한 뒤 정한다(§11) |

---

## 7. Context

```text
═══ 자아 (existence:X1 · journey:X1@J48) ═══
[장기]
  M2  rule  (U1·합의) 보고는 짧게, 약어는 풀어 쓴다
  M9  rule  (반성 C3/S9) 통화가 섞인 입력은 집계 전에 먼저 환산한다
  K4′ (snapshot:A5 data/sales.csv L1) 열은 date, region, amount, currency
[단기]  ← 이번 닫기에서 하나하나 승격·유지·망각을 답한다
  K11 (snapshot:A6 evidence/timing.txt L2-L8) 10만 행에서 집계 41초
  M10 when (반성 C4/S3) 측정 시간이 제곱으로 늘면 → 색인 방식
═══ 지금 자리 (거리에 따른 해상도) ═══
  … 현재 Cycle의 Step 고정 기록, 계보의 Cycle Report …
```

- 자아 축(장기·단기 원문과 출처)과 자리 축(고정 기록, 거리에 따른 해상도)을 나눈다.
- 망각된 항목은 싣지 않는다.
- 투영은 판단하지 않는다. 출처가 서로 다른 항목이 어긋나면 둘 다 싣는다.

---

## 8. Monitor (결정 5·9)

| 보기 | Node | 모양 |
|---|---|---|
| **세계** | 세계 판(Snapshot) | 판의 나무. W0 → W1 → W2, W1에서 갈라진 W2′ → W3 |
| **자아** | Journey 판 | **한 가닥.** 시간으로는 끊기지 않고, 되돌아갈 때 「꼬여」 세계 가지의 자리로 옮겨 간다 |
| **자아+세계 (기본)** | Step | Node를 위아래로 나눈다. 위 = 그 닫기의 자아 변화(새 항목, 승격·강등·망각·회상), 아래 = 세계(새 판이면 바뀐 파일, Verify가 아니면 「변화 없음」) |

- 드롭다운으로 고른다. 기본은 자아+세계다.
- 합친 보기에서 Verify가 아닌 Node의 아랫칸은 대부분 「변화 없음」이다. 이것을 박스가 아니라 이어지는 선으로 그리면
  세계가 어디서 움직였는지가 한눈에 보인다.
- README의 `docs/assets/world-self-versions.svg`(세계는 가지 치고, 자아는 S0→S5로 나아간다)가 이 화면의 정적 그림이 된다.

---

## 9. 저장

### 9.1 무엇이 물리적으로 바뀌는가

| | 지금 | v0.2 |
|---|---|---|
| Node 고정 기록 (Report) | `state.yaml`의 Node | **그대로.** 소속의 의미만 바뀐다. 옮기지 않는다 |
| Snapshot | 객체 저장소 | 그대로 |
| Journey | `active_will` · `ended_wills` · `revisions` | 더해서 `knowledge` · `memory` · `relations` 항목 목록, 각 판의 `manage` 기록 |
| 판의 머리 | `knowledge_head_ref` 등이 늘 `null` | 마지막 항목을 가리킨다. 기억 풀 상태는 `manage` 기록을 되짚어 계산한다 |

```yaml
existences:
  X1:
    current_journey_ref: journey:X1@J48
    journey:
      active_will: null
      ended_wills: [...]
      knowledge: [ {id: K1, ...}, ... ]        # append-only 항목
      memory:    [ {id: M1, ...}, ... ]
      relations: [ {id: R1, ...}, ... ]
      revisions:
        J48:
          existence_state_ref: state:ES0
          knowledge_head_ref: knowledge:K12
          memory_head_ref: memory:M10
          relations_head_ref: relation:R3
          will_head_ref: will:W48
          new: [K12]
          manage: { promote: [K9], keep: [K11, M8], forget: [K10], demote: [], recall: [] }
```

- ID는 Will ID처럼 **프로젝트 전역**으로 발급한다(Existence가 늘어도 재사용하지 않는다).
- 기억 풀 상태를 따로 저장하지 않는다. 두 자리에 적으면 한쪽이 낡는다. 판의 `manage`를 처음부터 되짚으면 된다.

### 9.2 형식

**형식 12로 간다(O6 결정).** 시각 등록부가 있는 꼴은 기존 짝·홀 관례대로 13이다. 12/13 = 10/11의 꼴 + 자아 기억 풀이다.

- **이전 형식들을 버리지 않는다.** 이 기능을 켠 빌드도 4–11을 원래 형식 그대로 읽고 쓴다. 조회·실행·업데이트만으로 번호를
  올리지 않는다(전이 계약 §3.2와 같다).
- 새로 시작하는 프로젝트만 12/13으로 만든다. 기존 프로젝트는 명시적 전환으로만 바꾼다.
- 전환은 빈 기억 풀로 시작하고 과거 기록을 소급해 항목을 만들지 않는다. 과거 판의 의미가 바뀌기 때문이다.
- 12/13을 모르는 빌드는 `UnknownFormat`으로 거절하고 파일을 바꾸지 않는다.

**첫 구현 조각의 기준(2026-12-14).** 한 형식 번호는 한 꼴이다. `tracking-policy` 빌드도 추적 없는 시작(이미지 보고)은
8/9로, 추적 범위 시작은 10/11로 만든다. 그래서 자아 풀을 더한 꼴도 둘로 나눴다: **12/13 = 8/9 + 자아 기억 풀**,
**14/15 = 10/11 + 자아 기억 풀**. `self-model` 기능은 `will-end-history`를 켜고, `tracking-policy`와 함께 지으면 추적
범위 시작이 14/15가 된다. 에이전트 안내는 self-model 빌드에서만 붙는다: MCP 지침 끝의 자아 절(`src/mcp/workflow_self.md`),
Step 닫기 영수증의 단기 항목 목록, `gil_close.self` 설명. 이 조각이 아직 하지 않는 것: Cycle·Chain 닫기의 판 올림과
기억 소각 유도(O3), 잊힌 항목 다시 꺼내기 도구, 같은 Verify 닫기에서 막 만들어지는 Snapshot을 근거로 삼기, `surveyed`
같은 숨은 조회 대체, 기존 프로젝트의 12–15 전환.

**Monitor 자아 화면(첫 조각, 2026-12-14).** 저장된 변화마다 그 변화를 만든 Step(`at`)을 적는다. 복원은 변화가 Step을
적지 않았거나, 새 항목의 `formed_at`이 그 Step과 다르면 거절한다. View(스키마 1에 더한 선택 칸)는 지금 Existence의 풀
(`self_pool`: 장기·단기 항목과 출처, 관계, 잊었거나 바뀐 항목은 개수만, 변화의 줄 `strand`)과 Step마다 그 닫기가 한 변화
(`self_change`), 닫힌 Verify가 적은 Snapshot(`world_snapshot_ref`)을 싣는다. 화면은 보기 선택(자아 + 세계 기본 · 자아 ·
세계)과 Step 점의 위아래 반쪽(위 파랑 = 자아 변화, 아래 주황 = 세계의 새 버전, 바뀌지 않은 반쪽은 비움), 요약 카드의 자아·세계
줄, 상세의 자아 변화 항목, 풀 패널을 둔다. 자아 보기에서 되돌아감 선은 끊기지 않은 파란 선으로 그린다. 아직 하지 않는 것:
Snapshot 나무를 따로 그리는 세계 보기와 Journey 판을 따로 그리는 자아 줄(지금은 같은 Step 그래프 위의 강조다).

**첫 벤치마크 뒤 보완(2026-12-15).** run 49293387317·49300871992 분석에 따른 것이다.
- 계획 제안의 시험 닫기는 `self` 없이 돌고, 단기 항목 때문에 거절되지 않는다(위 개정으로 따로 처리할 것이 없어졌다).
- `self`만 거절된 닫기는 Report 골격을 보이지 않고 「report는 맞다, self만 고쳐 같이 다시 보내라」고 말한다. Cycle·Chain
  Report에 실린 `self`는 「self 없이 다시 보내고 다음 Step 닫기에서 기록하라」고 말한다.
- 에이전트 안내: 종류를 붙인 이름, 남길 만한 것(사용자가 한 말, 파일이 보여 준 것, 무엇보다 Outcome의 교훈을 rule로),
  잠깐만 맞는 것(남은 시간, 실행 중인 상태)은 남기지 않음, Chain을 닫기 전에 단기를 모두 정함.
- 관찰된 것(바꾸지 않은 것): 기억 풀은 trial마다 1–3개였고 거의 모두 「사용자가 이렇게 말했다」였다. 교훈은 하나도
  기억으로 남지 않았고, 회상(`recall`)은 0번이었다. 점수는 3/9로 기준(2/9)과 우연 범위 안에서 달랐다.

### 9.3 복원 검사 불변식 (가칭)

```text
knowledge_source_snapshot_exists_and_path_in_manifest
knowledge_source_at_is_line_range_of_text_file_only
memory_source_is_relation_or_reflection_of_same_existence
every_short_item_is_named_at_most_once_per_step_close
long_item_never_forgotten_in_the_step_it_is_demoted
user_sourced_memory_forget_has_closed_question_basis
replaces_and_recall_point_to_earlier_items_of_same_existence
item_and_manage_records_are_append_only
pool_state_is_derived_from_manage_records_only
```

---

## 10. 개념 명세 수정 목록

| 문서 | 고칠 곳 | 방향 |
|---|---|---|
| 기본 명세 §1 | 「세계의 기록과 자아의 기록을 하나의 버전에」 | 세계 = 파일시스템을 명시한다 |
| 기본 명세 §2 | 세 기록 표 | 그대로 둔다. 이 제안의 뿌리다 |
| 기본 명세 §3.2·§3.4 | Memory·Relations 정의 | Memory = 세계 밖 출처의 명제 + 규약. Relations = 출처의 등록부 |
| 기본 명세 §18 | 「Knowledge는 독립된 사실 객체일 필요가 없다」 | Knowledge = 세계 판·위치·파일을 출처로 둔 독립 객체 |
| 기본 명세 §23 | 규칙 2(Report)·8(상속) | 모든 Step은 고정 기록과 자아 갱신을 확정해야 닫힌다. 상속은 Journey의 기억 풀로 한다 |
| Time Model §2·§8·§9·§16·§17 | Lineage = 세계, Report ∈ Lineage | 세계 = 파일. Lineage = 자아 안의 구조적 계보 + 그 Node의 세계 판. 고정 기록은 자아에 속한다 |
| Existence Model §4·§5·§8 | 판 증가 표, 구성 요소, provenance | 모든 Step 닫기가 판을 올린다. 기억 풀과 관리 |
| Artifact Model §2·§3 | 두 시간선, `.gilignore` 소속 | 세계 = 파일. 정책 = 프로젝트 수준 경계 원장 |
| Context Model §1.2·§2·§5 | 합의 객체, 해상도 규칙 | 합의 = 사용자 출처 Memory(Existence별). 자아 축 + 자리 축 |
| Cycle Model | 「각 단계는 자기 행위만」 | §2.2의 재해석 |
| Monitor Model §4 | Snapshot 모양 | 보기 셋 |

이전 합의는 지우지 않고 새 범위를 주석으로 단다.

---

## 11. 아직 정하지 않은 것

| # | 질문 | 제안 |
|---|---|---|
| O1 | Knowledge 출처의 「위치」 꼴 | **결정(2026-12-14):** 텍스트는 줄 범위. 이미지·바이너리는 세계 판 / 파일 위치 / 파일 이름(§3.2) |
| O2 | 새 항목을 만든 Step에서 바로 승격할 수 있는가 | **결정:** 에이전트가 판단할 일이므로 가능하도록 열어 둔다(§4.1) |
| O3 | Cycle·Chain 닫기가 Journey 판을 올리는가 | **결정:** 올린다. 이때 기억 소각이 일어날 수 있고, GIL은 소각을 유도한다(§5.3) |
| O4 | `write_failed_cycles` 실패 누적 투영의 처리 | **결정:** 전환 기간에는 함께 두고 `tools/chain-context-bench`로 Context 크기와 실패 반복을 잰 뒤 걷어낸다. 측정에서 확인할 질문은 「매 Step 기억 관리만으로, 되돌아간 뒤 앞선 실패에서 배운 것을 잃지 않는가」다 |
| O5 | Existence State의 내용 | 이번 범위 밖. 증거로 본 능력·한계를 둘지는 따로 정한다 |
| O6 | 형식 번호 | **결정:** 이전 형식들을 버리지 않고 12(시각 등록부는 13)로 간다(§9.2) |
| O7 | 회상 도구의 질의 꼴 | 원문 검색(낱말·출처·형성 자리). 순위 점수 없이 일치 항목을 돌려준다 |
| O8 | Survey·Explore 등 개발 프로필 칸의 존폐 | 이 제안으로 칸의 행선지만 정했다. 칸 목록 자체의 정리는 따로 한다 |

---

## 12. 구현 순서

모든 단계는 Cargo 기능 뒤에 둔다(가칭 `self-model`). 배포 프로필에 켜는 일은 별도 결정이다.

1. **규범 문서 PR** — §10. 구현보다 먼저 개념을 고정한다.
2. **Core 저장** — Journey의 항목 목록과 `manage`, 출처 검사, §9.3 불변식, 형식 경계.
3. **Step 닫기** — 모든 Step 종류의 공통 `self` 칸, 한 닫기에 한 번 검사(적지 않은 단기는 유지), 사용자 출처 보호, 원자적 save.
4. **숨은 자아 조회 교체** — §6.5. 이미 쓰이는 것을 옮기는 일이라 효과를 잴 수 있다.
5. **Context와 안내** — 자아 축, i18n 5개 언어, 내장 설명서, `src/mcp/workflow.md`.
6. **회상 도구** — 원문 반환, 응답 바이트 한도와 범위 입력(`gil_report_read`의 교훈).
7. **Monitor 보기 셋**
8. **측정과 인수** — `tools/chain-context-bench`로 Context 크기, 실제 Host에서 사람이 §13 사례 확인.

---

## 13. 검증 사례

| # | 사례 | 기대 |
|---|---|---|
| V1 | Survey에서 U1이 「data/에 매출 파일이 있다」고 답했다 | M·claim(출처 R1, said_in 그 Question). Knowledge는 생기지 않는다 |
| V2 | Explore가 `data/sales.csv`를 열어 증거 파일로 남겼다 | K(출처 그 판·그 파일·줄 범위). V1의 M과 「확인함」으로 연결된다 |
| V3 | 단기 항목 K11을 `manage`의 어디에도 적지 않고 닫았다 | 닫힌다. K11은 단기로 남는다(§5.2, 2026-12-15 개정). 한 닫기에서 두 번 적으면 거절 |
| V4 | 장기 K4를 같은 Step에서 `demote`하고 `forget`했다 | 거절 |
| V5 | 실험이 실패해 장기 K4의 해석이 틀렸음을 알았다 | `demote: K4, revise: …` → K4′ 단기, K4는 대체됨. 다음 Step들에서 K4′를 승격할 수 있다 |
| V6 | revisit으로 세계가 A3으로 돌아갔다. 단기 K11은 A6에서 본 것이다 | K11은 객관 항목으로 남는다. 다음 Step 닫기에서 에이전트가 망각을 고를 수 있다. 자동으로 사라지지 않는다 |
| V7 | U1 출처 M7을 근거 없이 `forget`했다 | 거절. `basis`가 닫힌 Question 자리여야 한다 |
| V8 | 두 Chain 뒤 에이전트가 M9(통화 환산)를 망각했다가 같은 문제를 만났다 | 회상 도구로 찾아 `recall` → 단기로 돌아온다. Context에 망각 목록 전체는 한 번도 실리지 않는다 |
| V9 | Interview Synthesis에서 「보고는 짧게」를 승인받았다 | M·rule(출처 R1, 합의). 다른 Existence X2는 이것을 모른다 |
| V10 | Define Step을 닫는다 | 고정 기록(문제·성공 조건) + 기억 관리. 작업 폴더는 건드리지 않는다. 판이 오른다 |
| V11 | Monitor 합친 보기에서 Verify가 아닌 Node | 위칸에 자아 변화, 아래는 「변화 없음」 선 |
| V12 | 저장 중 rename 실패 | 기존 state 전체가 유효하다. 고정 기록·항목·관리 중 일부만 저장된 상태가 없다 |
| V13 | Cycle C5를 닫는다. C5 안에서 형성된 단기 K14·K15가 있다 | 판이 오른다. 안내가 K14·K15의 소각을 권한다. 에이전트가 K14만 망각하고 K15를 유지해도 닫힌다(유도일 뿐) |
| V14 | 차트 이미지에서 본 것을 Knowledge로 올린다 | 출처 `{ snapshot, path }`. `at`을 적으면 거절한다 |
| V15 | 형식 9 프로젝트를 이 기능을 켠 빌드로 연다 | 형식 9 그대로 읽고 쓴다. 번호를 올리지 않는다 |

---

## 14. 이 제안이 하지 않는 것

- Existence 생성·전환 명령, 여러 Existence의 동시 실행
- 프로젝트 간 자아 공유, 전역 저장, Host 메모리 동기화
- 관련성 점수, 자동 요약, 확신도, 요구별 현재 답(11-18 결정)
- Prospective Memory 조건의 자동 판정, Will 자동 생성
- Existence State의 내용
- Chain 수준 revisit·merge

---

## 15. 핵심 문장

> **세계는 파일이다. 나머지는 모두 자아다.**

> **Knowledge는 어느 판, 어느 파일, 어느 자리에서 다시 확인할 수 있는 것이다. Memory는 세계 밖에서 왔거나 내가 정한 것이다.**

> **나는 매 걸음마다 무엇을 지니고, 무엇을 올리고, 무엇을 내려놓을지 고른다. 세계가 되돌아가도 그 고름의 기록은 남는다.**
