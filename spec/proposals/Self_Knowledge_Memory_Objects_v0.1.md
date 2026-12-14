# 자아의 Knowledge·Memory 객체 설계 제안서 v0.1

> **[v0.2](Self_Knowledge_Memory_Objects_v0.2.md)가 이 문서를 대체한다(2026-12-14).** 그 사이의 사용자 결정으로 세계는
> 파일시스템만을 뜻하게 되었고, Knowledge·Memory는 출처로 가르며, 장기·단기 기억 풀을 매 Step 관리한다. 이 문서의
> Knowledge 색인안(Q1-A)과 「Memory는 승인으로만」은 채택되지 않았다. 기록을 위해 남긴다.

상태: **제안(2026-12-14). 사용자 결정 대기.** 코드·규범 명세·로드맵·기존 제안서는 바꾸지 않았다.
권장안은 권장일 뿐 결정이 아니다. 새 저장 칸·도구·형식 번호의 이름은 모두 「가칭」이다.

정본과 선행 문서:
[Existence Model](../GIL_Existence_Model_v0.1.md) §4–§11,
[Time Model v0.2](../GIL_Time_Model_v0.2.md) §5·§10–§12·§17–§18,
[GIL Specification](../GIL%20Specification%20v0.1.md) §3.2–§3.3,
[Will Model](../GIL_Will_Model_v0.1.md),
[Context Model](../GIL_Context_Model_v0.1.md) §1.1–§1.2·§2–§3·§5,
[Cycle Model](../GIL_Cycle_Model_v0.1.md)의 2026-11-17·2026-12-13 사용자 결정,
[Artifact Model](../GIL_Artifact_Model_v0.1.md) §2·§3,
[공유 저장·전이 계약](../GIL_Storage_Transition_Contract_v0.1.md) §3·§7,
[Storage Model](../GIL_Storage_Model_v0.1.md) 「저장 형식 버전과 명시적 전환」,
[Roadmap](../GIL_Roadmap.md)의 「자아의 Knowledge·Memory·Relations 객체 / M2 후속」 행.

약어 풀이: Existence = 프로젝트 안에서 모델·세션을 넘어 지속되는 행동 주체(자아). Journey = 그 주체가
살아온 append-only 기록. Lineage = Node가 서 있는 세계(구조적 계보). Will = 지금 하려는 행동 하나.
Outcome = 판정·반성 단계. Synthesis = Interview에서 사람의 승인을 구하는 제안. revisit = 과거 닫힌 지점으로
돌아가 새 가지를 여는 일(세계 복원).

---

## 0. 한 줄 요약

> **Knowledge는 자아가 겪어 남긴 반성(`lesson`) 원문을 가리키는 자아 쪽 목록이고, Memory는 사용자와
> Interview에서 승인한 행동 규약이다. 둘 다 새 결론을 지어 쓰지 않고, 앞으로만 늘며, 세계 복원에
> 되감기지 않는다.**

이 제안이 받아들여지면 README가 말하는 「자아 버전 S_n(에이전트가 배운 것)」이 처음으로 저장 객체를
갖는다. 지금의 S_n은 사실상 끝난 Will의 개수다(§1).

---

## 1. 현재 상태 — 왜 지금 필요한가

### 1.1 코드에 있는 것과 없는 것 (main 825a761 기준)

| 자아의 구성 요소 | 명세 | 코드 |
|---|---|---|
| Existence identity | Existence Model §2–§4 | 있음. 실사용에서는 언제나 `existence:X1` 하나 |
| Existence State | Time Model §10 | `src/existence.rs`의 `ExistenceState`는 **내용이 없는 빈 타입**, ES0만 존재 |
| Knowledge | Time Model §11 | **없음.** `KnowledgeRef`(`knowledge:K…`, `src/refs.rs`)만 있고 객체·저장소 없음 |
| Memory (Retrospective/Prospective) | Specification §3.2 | **없음.** `MemoryRef`만 있음 |
| Relations | Existence Model §4 | **없음.** 최초 R1/U1 형성도 M2B 잔여 |
| Will | Will Model | **있음.** `active_will`, `ended_wills`(형식 8 이상)·`done_wills`(4–7) |

Journey revision은 실행형 Step Close 때만 늘고(`src/project.rs`의 Close transaction), 새 판은
`base.with_will_head(will)`로 **Will 머리만 옮긴다.** 나머지 머리는 언제나 `null`이다. 그래서
`journey:X1@J7`이 말해 주는 것은 「Will 일곱 개가 끝난 뒤의 나」뿐이다.

### 1.2 배움은 지금 어디에 있고, 어디서 사라지는가

배움은 자아 객체가 아니라 **세계 쪽 Node Report**에 있다. 주로 Outcome의 `lesson`, Analysis의
`interpretation`, Interview의 응답·해석에 들어 있다. 새 세션은 이것을 Context 투영으로 받는다.
투영 규칙(Context Model §2 Context Resolution Rule, `src/context.rs`)은 이렇다.

- 닫힌 Cycle은 Cycle 해상도로 투영한다. 이때 `lesson`은 **Cycle Report의 `outcome_ref`가 가리킨
  판정 Outcome 하나의 것**만 싣는다(`Cycle::judged_lesson`).
- 실패 Cycle은 `parent`·`revisit_from`을 따라 누적 수집한다(`write_failed_cycles`). 수집 범위는
  **현재 Chain 안**이다.
- 이전 Chain은 Chain Report 해상도로 투영한다.

여기서 실제로 배움이 빠지는 자리가 셋 생긴다.

| # | 상황 | 사라지는 것 |
|---|---|---|
| G1 | 한 Cycle 안에서 Step 수준 실패가 있었다. Outcome(failure) → `revisit` 또는 `carry_forward`로 이어진 뒤, 마지막 Outcome이 success로 Cycle을 닫았다 | 중간 실패 Outcome들의 `lesson`. 판정 Outcome 하나만 투영된다 |
| G2 | Chain 1에서 배운 것(예: 「이 CSV는 통화가 섞여 있으니 먼저 환산한다」)이 Chain 2에서도 필요하다 | Chain Report의 인계 요약이 그것을 적지 않았다면 Chain 2의 Context에 없다 |
| G3 | 사용자가 「보고는 짧게」, 「풀 테스트는 매번 돌리지 마」, 「릴리즈 직전엔 전체 테스트」라고 말했다 | 저장할 자리가 없다. Interview 응답 원문에 묻혀 있다가 그 Cycle이 멀어지면 투영되지 않는다. Host 메모리(CLAUDE.md 같은 파일)에 두면 `.gil` 밖의 두 번째 진실 원천이 된다(Existence Model §4 위반) |

G1과 G2는 원본이 지워진 것은 아니다. 원본은 남아 있지만 **기본 Context가 자아 쪽 기억이 아니라
세계 쪽 계보를 따라 투영하기 때문에** 빠진다. 이것이 Time Model §11의 문제 그대로다. 「#8의 구조적
Lineage에 없다는 이유로 Current Existence의 Knowledge에서 사라져서는 안 된다」.

G3은 Context Model §1.2(2026-11-15 방향 확정)가 「독립 합의 객체의 저장 형식·조회 도구와 기존 기록
연결 방식은 아직 확정하지 않는다」고 남겨 둔 자리와 같다.

---

## 2. 지켜야 할 제약 — 다시 열지 않는다

| # | 제약 | 정본 |
|---|---|---|
| C1 | 진실 원천은 프로젝트의 `.gil` 하나다. 홈·Git ref·Host 메모리를 두 번째 원천으로 쓰지 않는다 | Existence Model §4 |
| C2 | Journey는 append-only다. revisit·세계 복원은 자아 기록을 되감지 않는다. 과거 `journey_ref`를 현재 자아로 복원하지 않는다 | Time Model §5·§10, Artifact Model §2, Cycle Model 2026-11-17 |
| C3 | Knowledge·Memory는 Existence가 소유한다. 다른 Existence에 자동 복사하거나 합치지 않는다 | Existence Model §5·§7 |
| C4 | **잠정 정리 금지.** 요구별 「현재 답」, 실험 보고서와 분리된 잠정 판단·종합, 유효성·확신도·완료율 같은 점수를 저장하지 않는다. 읽기 도구는 원본만 돌려준다. 「어느 해석이 현재 답인가」가 필요해지면 제품 결정으로 멈춘다 | Context Model §1.1 「체인 간 … 인계」 2026-11-18 사용자 결정 |
| C5 | 합의는 설명·협업 선호, 작업 결정·제약, 실행 승인으로 구분한다. 사용자의 명시적 표현과 실제 승인 기록을 근거로 한다. 대체·철회 이력을 보존한다. 합의 요약은 승인 증거가 아니다 | Context Model §1.2 |
| C6 | **각 단계는 자기가 정의한 행위만 한다.** Define은 쓰기만, Verify는 가설만큼만 실행한다. 반성(Outcome)은 원인 위치와 다음 방향을 판단한다 | Cycle Model 2026-11-17, 사용자 원칙(2026-11-27) |
| C7 | GIL에는 횟수 제한이나 매직넘버가 없다. 관련성·충분성은 모델이 판단한다 | 사용자 원칙(2026-11-27) |
| C8 | 압축은 삭제가 아니다. `existence_ref`·`journey_ref`는 기본 Context에서 재귀적으로 펼치지 않는다 | Context Model §3 |
| C9 | 새 구조는 형식 번호를 올린다. 선택 필드를 같은 번호로 쓰지 않는다. 기존 프로젝트는 명시적 전환만 한다 | Storage Model 2026-11-19, 전이 계약 §3·§7 |
| C10 | GIL은 성격·역할·전문성·이름을 추측해 채우지 않는다 | Existence Model §4 |
| C11 | 벤치마크 전용 장치를 두지 않는다. 실사용에서 성립하는 꼴이어야 한다 | 사용자 원칙(2026-12-08) |

---

## 3. 핵심 구분 — Knowledge와 Memory는 무엇이 다른가

```text
Knowledge   내가 겪어서 남긴 것        근거: 내가 닫은 반성(Outcome.lesson) 원문
            승인 불필요 — 내 기록이다    성질: 사실의 주장이 아니라 "그때 그렇게 반성했다"는 기록

Memory      앞으로 이렇게 하기로 한 것   근거: 사용자 원문 + 사람이 승인한 Synthesis
            승인 필요 — 합의다          성질: 행동 규약 (Retrospective / Prospective)
```

- **Knowledge는 말하지 않고 가리킨다.** 객체에 새 문장을 쓰지 않는다. 본문은 원래 Outcome의 `lesson`
  원문이다. 그래서 C4의 「따로 쓴 잠정 정리」가 생기지 않는다. 이미 각 실험의 반성으로 쓰인 것을 자아
  쪽에서 **놓지 않고 들고 다닐 뿐**이다.
- **Memory는 승인으로만 생긴다.** 에이전트가 경험에서 끌어낸 규약 후보(「풀 테스트는 매번 돌리지 않는다」)도
  사용자가 Interview에서 승인하기 전까지는 Knowledge(그 반성 원문)로만 남는다. C5의 「에이전트의
  해석·제안은 확정 합의와 구분한다」를 저장 구조로 지키는 방법이다.
- **실행 승인은 Memory가 아니다.** 계획 승인·종료 승인·복원 승인은 각자의 승인 계약에 결속된 기록이다.
  Memory에 옮겨 적지 않고, Memory를 승인 근거로 쓰지 않는다(C5).
- **`.gilignore` 추적 정책은 Memory로 합치지 않는다.** 정책은 이미 「자아의 시간선을 따르는」 승인
  원장을 따로 가진다(Artifact Model §3, 전이 계약 §5). 구조는 닮았지만 계약이 다르므로 그대로 둔다.

---

## 4. Knowledge

### 4.1 정의

> **Knowledge 항목은 이 Existence가 닫은 Outcome 하나의 `lesson`을, 세계의 계보와 상관없이 자아 쪽에서
> 이어 들고 가겠다는 append-only 표식이다.**

대상은 Experiment Outcome과 Interview Outcome(둘 다 `lesson`이 필수, `spec/gil-spec.yaml`)이다.
Survey·Explore처럼 Outcome의 `lesson`을 갖는 다른 Kind도 같은 규칙을 따른다.

`interpretation`(Analysis)은 Knowledge로 올리지 않는다. 그것은 한 실험 안의 관측 해석이고, 무엇을
이어 들고 갈지는 반성이 `lesson`으로 정한다(C6: 고르는 일은 반성의 몫).

### 4.2 생성 — 새 행위를 만들지 않는다

Outcome Close transaction 안에서 **자동으로** 하나 붙인다. Outcome은 원래 실행형 Step Close라서
Will 종료와 Journey revision이 이미 한 save에 들어간다. 그 같은 save에 Knowledge 항목 하나와
`knowledge_head_ref` 이동을 더한다. 새 도구, 새 단계, 새 판은 없다.

```text
gil close (Outcome)  =  Will 종료 + Knowledge 항목 추가 + Journey revision(will·knowledge 머리 이동)
                        + Report + Node Close   ← 한 번의 state 교체
```

에이전트에게 「무엇을 Knowledge로 남길지」 따로 묻지 않는다. 이미 `lesson`을 쓰는 일이 그 판단이다.

### 4.3 저장 꼴 (가칭)

```yaml
existences:
  X1:
    current_journey_ref: journey:X1@J12
    journey:
      active_will: null
      ended_wills: [...]
      knowledge:                    # append-only 객체 목록. 끝난 순서대로
        - id: K1
          source_ref: step:C1/S5    # 닫힌 Outcome. 본문은 그 Report의 lesson 원문
        - id: K2
          source_ref: step:C3/S7
          reconsiders: [K1]         # 선택 칸 — 결정 질문 Q2
      revisions:
        J12:
          existence_state_ref: state:ES0
          knowledge_head_ref: knowledge:K2
          memory_head_ref: null
          relations_head_ref: null
          will_head_ref: will:W12
```

- **본문을 복사하지 않는다.** Report는 지워지지 않고 바뀌지 않는다. 같은 글을 두 자리에 적으면 한쪽이
  낡는다(코드 주석이 여러 곳에서 지키는 원칙). Knowledge 항목은 `id`와 `source_ref`만 갖는다.
- Knowledge ID는 Will ID처럼 **프로젝트 전역**으로 발급한다(가칭 `next_knowledge_id`). 다른 Existence가
  생겨도 재사용하지 않는다.
- Close 시점의 `journey_ref`가 가리키는 판의 `knowledge_head_ref`로 「이 결정을 내릴 때 내가 지니고 있던
  Knowledge」가 결정적으로 정해진다. **세계 버전과 자아 버전의 대응이 Will 개수보다 실질적인 내용을
  갖게 된다.**

#### 정직한 주석 — 순수 색인은 유도 가능하다

`reconsiders`가 없다면 Knowledge 목록은 「Outcome Close 순서대로의 `lesson` 자리 목록」일 뿐이다.
이것은 기존 기록(Node의 `journey_ref` 판 번호 순서)에서 다시 계산할 수 있다. 저장할 가치는 셋에서 나온다.

1. Journey revision의 `knowledge_head_ref`가 처음으로 의미를 갖는다. 명세가 정한 자리를 채우는 것이다.
2. Chain·Existence 경계를 넘는 투영의 기준이 Cycle Graph 순회가 아니라 자아 쪽 목록이 된다(Time Model §15:
   「Journey는 Existence Current에서 온다」). Chain 수준 revisit·merge가 생겨도 이 목록은 흔들리지 않는다.
3. 유도할 수 없는 사건(`reconsiders`, 앞으로의 Existence 간 전달)을 얹을 자리가 생긴다.

저장 없이 투영만 고치는 대안(Q1-C)도 실제로 성립한다. 그래서 결정 질문으로 남긴다.

### 4.4 다시 봄 (`reconsiders`, 가칭)

Cycle Model 2026-11-17 사용자 결정에 따르면 반성은 「어떤 Cycle·Step에서 잘못된 정보·가정·해석이
생겼고 현재 판단에 어떻게 전파됐는지」를 근거로 설명한다. 그 설명이 **앞선 Knowledge 항목**을 지목할
때, Outcome이 선택적으로 그 ID를 적게 한다.

- 의미는 「이 반성이 그 앞선 반성을 다시 보았다」뿐이다. **틀렸다는 판정 칸, 대체·유효 표시, 점수는
  없다**(C4). 왜 다시 봤는지는 새 `lesson` 원문이 말한다.
- 앞선 항목을 숨기지 않는다. 투영은 둘 다 원문으로 싣고 「K2가 K1을 다시 봤다」는 연결만 보인다. 어느
  쪽을 믿을지는 읽는 모델이 원문을 보고 판단한다(C7).
- 제약: 대상은 같은 Existence의 이미 존재하는 더 앞선 K여야 한다. 자기 자신과 미래 ID는 거절한다.

### 4.5 세계 복원·revisit과의 관계

- revisit(Step·Cycle)과 세계 복원은 Knowledge 목록과 머리를 바꾸지 않는다. revisit 자체는 판을 올리지도
  않는다(Time Model §18④ 그대로).
- 실패 가지의 Outcome이 남긴 Knowledge도 그대로 남는다. 실패한 세계 상태가 아니라 실패에서 얻은
  반성을 이어받는다(Cycle Model 2026-11-17 「배운 가설은 이어받되 실패한 세계 상태는 자동 계승하지
  않는다」).

---

## 5. Memory

### 5.1 정의

> **Memory 항목은 사용자와 Interview에서 승인한 행동 규약 하나다. 과거에서 온 규약(Retrospective)이거나
> 미래 조건에 걸어 둔 규약(Prospective)이다. `done`으로 소비되지 않는다.**

Context Model §1.2의 「설명·협업 선호」와 「작업 결정·제약」이 저장되는 자리다. 이 제안은 §1.2가 미결로 둔
「독립 합의 객체」를 Memory로 구현할 것을 제안한다.

### 5.2 생성 — Interview Synthesis 승인으로만

```text
Question     사용자에게 묻고 원문 응답을 받는다          ("보고는 짧게 해 줘")
Interpretation  확정된 것과 모르는 것을 가른다
Synthesis    statement + basis_refs + memory 후보(가칭)  → 사람이 승인(yes)
Outcome      success. 이 Close에서 Memory 항목 확정
```

- Synthesis에 선택 칸 `memory`(가칭, 목록)를 둔다. 각 후보는 아래 꼴이다.
  - `kind`: `retrospective` | `prospective`
  - `scope`: `preference`(설명·협업 선호) | `work`(작업 결정·제약)
  - `rule`: 규약 원문
  - `when`: Prospective일 때만. 조건 원문
  - 근거는 Synthesis의 `basis_refs`가 가리키는 Question 응답이다.
- Synthesis가 `approved: yes`이면 이어지는 Interview Outcome Close의 같은 save에서 M 항목을 확정하고
  `memory_head_ref`를 옮긴다. `no`이면 아무것도 생기지 않는다.
- 승인 근거의 강도는 그 빌드의 Synthesis 승인 계약을 그대로 따른다. `approved-plan` 프로필은 Monitor
  버튼과 결속되어 있고, 기본 계약은 yes/no다. **Memory가 승인 경로를 새로 만들지 않는다.**
- Interview 밖에서 에이전트가 Memory를 직접 쓰는 문은 두지 않는다(Q3).

### 5.3 저장 꼴 (가칭)

```yaml
      memory:                        # append-only 객체 목록
        - id: M1
          kind: retrospective
          scope: preference
          rule: 보고는 짧게 하고 약어는 풀어 쓴다
          approved_in: step:C1/S4    # 승인된 Synthesis
        - id: M2
          kind: prospective
          scope: work
          when: 릴리즈 직전
          rule: 전체 테스트를 실행한다
          approved_in: step:C6/S3
        - id: M3
          kind: retrospective
          scope: work
          rule: 풀 테스트는 매번 실행하지 않는다. 변경한 모듈의 테스트만 돌린다
          approved_in: step:C9/S4
          replaces: [M0]             # 선택 — 대체
        - id: M4
          withdraws: [M2]            # 철회만 하는 항목 (rule 없음)
          approved_in: step:C11/S4
```

- **바꾸지 않고 덧붙인다.** 대체는 `replaces`, 철회는 `withdraws`를 지닌 새 항목이다. 원 항목은 남는다(C5:
  「무엇이 무엇을 대체·철회했는지와 근거를 남긴다」).
- **현재 유효한 Memory는 유도한다.** 「대체·철회되지 않은 항목」이다. 별도 「현재 목록」을 저장하지 않는다.
  두 자리에 적으면 한쪽이 낡는다. 이것은 C4가 금지한 「현재 답」이 아니다. 사람이 승인한 규약 자체의
  유효 범위이지, 실험 결과를 종합한 판단이 아니기 때문이다. C4와 C5의 경계로 명시해 둔다.
- 일부 범위만 바꾸면 그 항목만 대체한다. 나머지는 지우지 않는다. 대체 여부나 범위가 불명확하면 확정하지
  않고 Interview에서 묻는다(C5).

### 5.4 Prospective Memory와 Will

- 조건 충족을 판정하는 자동 평가기나 trigger는 두지 않는다(C7, Specification §3.2 「trigger는 아직 정하지
  않는다」). 유효한 Prospective Memory는 Context에 늘 투영된다. 조건이 왔다고 **모델이 판단하면** 그것을
  근거로 새 Will을 건다.
- Will 칸은 바꾸지 않는다(Will Model의 최소 형태. 저장 꼴 `StoredWill`은 `deny_unknown_fields`라 칸을 더하면
  형식 변경이다). 근거는 Will의 `objective` 또는 Hypothesis의
  `rationale` 원문에 `memory:M2`처럼 인용한다(Q5).
- Will이 끝나도 Prospective Memory는 그대로다. 소비되지 않는다.

---

## 6. Journey revision과 저장 형식

### 6.1 판이 오르는 때 — 표 갱신안

| 사건 | 지금 | 제안 |
|---|---|---|
| 실행형 Step Close (Outcome 제외) | 판 증가, Will 머리 이동 | 그대로 |
| **Outcome Close** | 판 증가, Will 머리 이동 | 판 증가 **한 번**, Will·Knowledge 머리 이동 |
| **Memory를 확정하는 Interview Outcome Close** | 판 증가, Will 머리 이동 | 판 증가 **한 번**, Will·Knowledge·Memory 머리 이동 |
| Cycle·Chain Close, revisit, 세계 복원 | 판 그대로 | 그대로 |

새 사건 종류가 없다. 이미 판을 올리는 Close가 머리를 더 옮길 뿐이다. 그래서 Existence Model §4의
「Knowledge·Memory·Relation·State 확정 변경은 증가」와 「Node Close가 언제나 판을 올리는 것은 아니다」가
둘 다 그대로 맞는다.

### 6.2 원자성

Outcome Close의 한 save에 다음이 함께 들어간다. 하나라도 실패하면 기존 state 전체가 유효하다(Existence
Model §4의 원자성 그대로).

```text
새 Journey revision (will·knowledge[·memory] 머리)
current_journey_ref 이동
ended_wills append
knowledge append (+ 선택 reconsiders)
[memory append (+ 선택 replaces / withdraws)]
active_will = null
Node.report, Node.journey_ref, Node.status = closed
```

### 6.3 형식 번호 (Q6)

C9에 따라 번호를 올린다. 권장은 **12/13**(가칭 기능 `self-objects` ⊃ `tracking-policy`)이다.
「10/11 + `knowledge`·`memory` 목록」 한 꼴이다. 짝·홀 분리(시각 등록부)는 기존 규칙 그대로다.

주의: 현재 Mac 미리보기 프로필은 `world-cycles`(⊃ `chain-core`) 계열이고, 8–11 형식은 어느 배포 프로필도
켜지 않는다(`Cargo.toml` 주석). 직선 번호를 택하면 **자아 객체의 제품화가 8–11의 제품화 뒤에 선다.**
그 순서가 싫다면 대안(8/9 위에 자아 객체만 얹는 번호)이 있지만, 정책과 자아가 모두 들어간 꼴에 또 번호가
필요해져 조합이 불어난다. 전이 계약 §3.1이 「8/9 하나에 모두 정의하고 나눠 구현」을 기각한 것과 같은 이유로
권장하지 않는다.

### 6.4 기존 프로젝트

명시적 전환(전이 계약 §7의 모델)으로만 12/13이 된다. 전환은 빈 `knowledge`·`memory`로 시작하고 과거
`lesson`을 소급해 K 항목을 만들지 않는다(Q7). 소급하려면 과거 판에 없던 머리를 지어내야 하기
때문이다(C2: 과거 `journey_ref`의 뜻이 바뀐다). 과거 반성은 지금처럼 Report와 Context 투영으로 남는다.

### 6.5 복원 검사 불변식 (가칭)

```text
knowledge_ids_unique_project_wide
knowledge_source_is_closed_outcome_of_same_existence
knowledge_source_has_lesson
one_knowledge_per_outcome
reconsiders_points_to_earlier_existing_knowledge_of_same_existence
memory_approved_in_is_approved_synthesis_of_closed_interview
memory_replaces_and_withdraws_point_to_earlier_existing_memory
prospective_memory_has_when / retrospective_memory_has_no_when
revision_heads_point_to_existing_items_and_never_move_backward
knowledge_and_memory_are_append_only (두 시점 비교 — 3d·3f와 같은 꼴의 검사)
```

---

## 7. Context 투영

### 7.1 새 절 (가칭 「이 존재가 지닌 것」)

`[지금 하려는 행동]` 절 곁에 자아 쪽 절을 하나 둔다. 세계 쪽 계보 투영(Context Resolution Rule)과는
**다른 축**이며, Chain 경계를 넘는다.

```text
═══ 이 존재가 지닌 것 (existence:X1 · journey:X1@J12) ═══
[승인된 규약]
  M1 (선호) 보고는 짧게 하고 약어는 풀어 쓴다
  M3 (작업) 풀 테스트는 매번 실행하지 않는다. 변경한 모듈의 테스트만 돌린다
[조건이 오면]
  M2 릴리즈 직전 → 전체 테스트를 실행한다
[반성 기록] 원문 그대로 · 판정·요약 아님
  K1 step:C1/S5  "…lesson 원문…"
  K2 step:C3/S7  "…lesson 원문…"   (K1을 다시 봄)
```

- Memory는 유효한 항목만 원문으로 싣는다. 대체·철회 이력은 읽기 도구로 본다.
- Knowledge는 원문과 출처 주소를 싣는다. 이미 다른 절(현재 Cycle, 계보의 판정 교훈, 실패 Cycle)에 같은
  Outcome이 실렸으면 중복하지 않고 주소만 남긴다.
- **싣는 범위는 Q4로 정한다.** 숫자 상한은 두지 않는다(C7).
- 안내 문장은 기존 i18n 5개 언어(`en`·`ko`·`zh-Hans`·`zh-Hant`·`ja`)로 함께 쓴다.

### 7.2 읽기 도구

원본만 돌려주는 읽기 하나를 둔다(가칭 `gil_journey_read`). Knowledge 목록(출처, 다시 봄 연결)과 Memory 전체
이력(대체·철회 포함)을 페이지 단위로 준다. `gil_report_read`의 교훈을 따라 직렬화된 응답 바이트로 한도를
재고, 남은 것을 읽는 범위 입력을 둔다. 판정·종합·점수 칸은 없다. `complete` 같은 완료로 읽히는 키는 쓰지
않는다(C4).

### 7.3 Monitor

이 제안의 범위 밖이다. 저장과 Context가 선 뒤에 별도 슬라이스로 정한다. 다만 Memory 후보가 든 Synthesis의
승인 화면은 「이 규약을 앞으로 지키기로 승인한다」는 점을 보여야 한다. 그렇지 않으면 사용자는 계획 승인과
규약 승인을 구분하지 못한다.

---

## 8. 결정 질문 (중요도 순)

| Q | 질문 | 권장 | 대안 |
|---|---|---|---|
| **Q1** | Knowledge의 원천 | **A. Outcome `lesson` 원문을 가리키는 자동 색인**(§4) | B. 에이전트가 도구로 Knowledge 문장을 따로 쓴다 — C4와 정면 충돌하므로 비권장. C. 저장 없이 Context 투영만 고쳐 G1·G2를 메운다 — 형식 변경 없음, 가장 싸다. 대신 `knowledge_head_ref`는 영영 비고 S_n은 Will 개수로 남는다 |
| **Q2** | 반성이 앞선 Knowledge를 지목하는 `reconsiders` | **둔다.** 판정 칸 없이 연결만 | 두지 않는다. 다시 봤다는 사실은 `lesson` 원문에만 남는다 |
| **Q3** | Memory 생성 경로 | **Interview Synthesis 승인으로만** | 에이전트가 자기 규약(가칭 `self_rule`)을 승인 없이 기록하는 별도 종류를 허용한다 — C5의 「해석과 확정 합의 구분」을 종류 구분으로 지키는 꼴 |
| **Q4** | Context에 Knowledge를 싣는 범위 | **전부 원문으로 싣고 `tools/chain-context-bench`로 실측한 뒤 다시 정한다** | 현재 Chain의 항목은 원문, 이전 Chain의 항목은 주소 목록만 싣고 읽기 도구로 연다 |
| **Q5** | Prospective Memory와 Will의 연결 | **원문 인용**(`memory:M2`를 objective·rationale에 쓴다). Will 칸 불변 | Will에 선택 칸 `basis_memory_ref`를 둔다 — Will 형식 변경 |
| **Q6** | 형식 번호 | **12/13 = 10/11 + 자아 객체**(직선) | 8/9 위에 얹는 별도 번호 — 자아 객체를 먼저 낼 수 있지만 조합이 불어난다 |
| **Q7** | 기존 프로젝트 | **전환 시 빈 목록. 소급 없음** | 전환 때 과거 Outcome의 `lesson`으로 K 항목을 소급 생성한다 — 과거 판의 의미가 바뀐다 |

Q1이 C로 정해지면 §4.3·§6의 Knowledge 저장 부분은 없어진다. Memory(§5)는 그와 독립적으로 정할 수 있다.

---

## 9. 결정 뒤 구현 순서

모든 단계는 기존 관례대로 Cargo 기능 뒤에 둔다. 기본·배포 프로필에 켜는 일은 별도 결정이다.

1. **규범 문서 갱신 PR**: Existence Model §4(판이 오르는 때 표, 저장 꼴), Time Model §17(Journey 설계 원칙 중
   Knowledge·Memory 부분을 검사 가능한 불변식으로 승격), Context Model §1.2(합의 객체 = Memory)·§5(새 절),
   Specification §3.2, 전이 계약 §3(12/13 행). 이전 합의는 지우지 않고 새 범위를 주석으로 단다.
2. **Core 저장·전이**: `src/existence.rs` 타입, `src/store.rs` 형식 경계, Outcome Close transaction,
   `spec/gil-spec.yaml`의 선택 칸(`reconsiders`, Synthesis `memory`), 복원 검사 §6.5. 전이 계약 §3.3의 형식 경계
   목록을 함께 바꾼다.
3. **Context·안내**: `src/context.rs` 새 절과 중복 제거, `src/mcp/workflow.md`·guidance·i18n 5개 언어, 내장 설명서
   주제(60줄 한도).
4. **읽기 도구**: `gil_journey_read`(가칭), 응답 바이트 한도와 범위 입력.
5. **실측**: `tools/chain-context-bench`로 Context 바이트 변화를 재고 Q4를 다시 본다.
6. **실사용 인수**: Host(Codex·Claude Desktop)에서 §10의 사례를 사람이 확인한다. Monitor 표시는 그 뒤의 별도 슬라이스다.

---

## 10. 검증 사례 (설계 검사 항목)

| # | 사례 | 기대 |
|---|---|---|
| V1 (G1) | C3 안에서 S5 Outcome(failure, `carry_forward`) → … → S11 Outcome(success)로 C3를 닫는다. 새 Cycle C4를 연다 | Context에 K(S5)와 K(S11)이 모두 원문으로 있다. 판정 교훈 절과 중복되는 S11은 주소만 남는다 |
| V2 (G2) | Chain 1에서 「통화 먼저 환산」 lesson. Chain 1을 닫고 Chain 2를 연다 | Chain 2의 Context 자아 절에 그 K가 있다. Chain 1의 Step Graph는 펼치지 않는다 |
| V3 | C4 실패 → C2로 Cycle revisit → 세계 복원 | `knowledge`·`memory` 목록, 머리, `current_journey_ref`가 변하지 않는다. 판 번호도 그대로다 |
| V4 (G3) | Interview에서 「보고는 짧게」 → Synthesis `memory` 후보 → `approved: yes` → Outcome Close | M 항목 하나, 같은 save에서 판 하나 증가, Context에 유효 규약으로 투영 |
| V5 | 같은 후보가 `approved: no` | M 항목 없음. Question으로 돌아간다 |
| V6 | M3가 M0의 범위 일부를 대체 | M0은 남고, 유효 목록에서는 M3만 보인다. M0의 나머지 범위를 지우는 일은 없다. 범위가 불명확하면 확정 전에 묻는다 |
| V7 | `reconsiders: [K9]`인데 K9가 아직 없다, 또는 다른 Existence의 것이다 | Close 거절. 아무것도 저장되지 않는다 |
| V8 | Outcome Close 도중 임시 파일 rename 실패 | 기존 state 전체가 유효하다. K·M·Will·Node 중 일부만 저장된 상태가 없다 |
| V9 | 10/11만 아는 빌드로 12/13 프로젝트를 연다 | `UnknownFormat`으로 거절. 파일을 바꾸지 않는다 |
| V10 | Prospective M2 「릴리즈 직전」 조건이 대화에서 온다 | GIL은 자동으로 Will을 만들지 않는다. 모델이 판단해 Will을 걸고 objective에 `memory:M2`를 인용한다. Will이 끝나도 M2는 유효하다 |

---

## 11. 이 제안이 하지 않는 것

- Existence State의 내용, Relations 객체, 최초 Relation R1·Participant U1 형성(M2B)
- Existence 생성·전환 명령, 여러 Existence의 동시 실행, Existence 간 Knowledge 전달·병합·fork
- 프로젝트 간 Knowledge·Memory 공유, 전역 저장소, Host 메모리 동기화
- 관련성 점수, 자동 요약, 확신도, 요구별 현재 답(C4)
- Prospective Memory 조건의 자동 판정과 Will 자동 생성
- Chain 수준 revisit·merge에서 Journey를 고르는 규칙
- Monitor 표시 설계

---

## 12. 핵심 문장

> **Knowledge는 새로 쓴 결론이 아니라, 내가 이미 써 둔 반성을 세계의 계보와 상관없이 놓지 않는 것이다.**

> **Memory는 내가 정한 규칙이 아니라, 사용자와 함께 승인한 앞으로의 약속이다.**

> **세계가 되돌아가도 둘 다 줄지 않는다. 자아의 버전은 그렇게 해서 Will의 개수 이상이 된다.**
