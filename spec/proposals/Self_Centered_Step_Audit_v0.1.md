# 자아 중심 Step 검토 — 네 Cycle의 기록을 개념 명세로 다시 가르기 v0.1

상태: **검토·제안(2026-12-14). 사용자 결정 대기.** 코드와 규범 명세는 바꾸지 않았다.
사용자 지시: 「기존 GIL 체계에 얽매이지 말고, 개념 명세에 입각해, 네 Cycle(Survey·Explore·Interview·Experiment)의
Step이 가진 기록 중 자아에 편입할 내용이 정말 없는지 하나씩 본다. 체계를 과감히 바꿔도 좋다.」

이 문서는 [Knowledge·Memory 객체 제안서 v0.1](Self_Knowledge_Memory_Objects_v0.1.md)의 바탕 검토다.
v0.1이 「Report는 세계 쪽에 두고 자아는 그것을 가리킨다」고 한 방향을 이 검토 결과에 따라 뒤집는다(§9).

기준 코드: main 9114bde. 문법은 `spec/gil-spec.yaml`(Interview·Experiment)과 `spec/gil-spec.world.yaml`(Survey·Explore)을
본다. 문법 밖에서 개발 프로필(`exploration-flow`·`world-cycles`)이 요구하는 칸은 `src/command.rs`의
`exploration_fields`와 `src/approved_plan.rs`의 `ExperimentLink::FIELDS`를 본다.

---

## 2026-12-14 사용자 결정 (논의 뒤)

아래 결정은 이 문서 본문(§1–§8)보다 앞선다. 본문의 「자리(Lineage)」 분류는 이 결정에 따라 v0.2에서 다시 쓴다.

1. **세계는 파일시스템만을 뜻한다. 이것은 변하지 않는다.** Report, Chain·Cycle·Step Graph, 판정, 세계에 대한 서술은
   세계가 아니다. 본문이 「자리」로 분류한 기록은 세계가 아니라 **자아 안의 고정 기록**(그 Node에서 바뀌지 않는 기록)이다.
2. **지식은 객관적이어야 한다.** 사용자에게서 들은 것은 Relations에 둔다(Relations 안에 스키마를 새로 두어도 된다).
   대안은 Knowledge에 두되 출처를 사용자로 지정하는 것이다.
3. **세계에 대한 서술은 자아로 보낸다.** 「파일만이 세계」 원칙을 Analysis의 해석에도 그대로 적용한다.
4. **사용자와의 합의는 Existence별로 둔다.** 사용자가 다른 개체로 인지하는 자아는 이전 자아와 다른 것을 아는 것이 당연하다.
5. **Monitor Graph에 보기 선택(드롭다운)을 둔다: 자아 / 세계 / 자아+세계. 기본은 자아+세계.** 합친 보기에서는 Node 하나를
   위아래로 나누어 위는 자아, 아래는 세계를 보인다.

같은 날 이어진 결정:

6. **반성(`lesson`)은 스스로 형성한 규약이고 Memory에 들어간다.** Memory 안에서 스스로 형성한 규약(승인 없음)과
   사용자와 합의한 규약(승인, Existence별)을 구분한다. 반성 중 증거가 있는 사실 부분은 Knowledge로 간다.
7. **객관 Knowledge는 증거 파일(세계)을 인용한 서술만이다.** 증거 없는 해석은 그 Node의 고정 기록으로 남는다.
8. **`.gilignore` 추적 정책은 자아의 합의가 아니라 프로젝트 수준의 세계 경계 정의다.** 세계는 하나이므로
   Existence마다 다를 수 없다. Artifact Model §3의 「기록은 자아의 시간선을 따른다」는 v0.2에서 고친다.
9. **자아 보기는 한 줄로 이어지되, 되돌아감에서 「꼬아서」 세계의 가지와 위치를 맞춘다.** 시간으로는 끊기지 않는
   한 가닥이고, 위치로는 세계 판의 나무를 따라간다.

이어서 정한 것(2번 결정 중 충돌하는 부분을 대체한다):

10. **출처로 가른다.** Knowledge = 출처가 **특정 세계 판(Snapshot)의 특정 위치의 특정 파일**인 명제. Memory = 출처가
    추적 세계 밖(사용자, 인터넷 등)에 있는 명제와 행동 규약. Relations = 출처의 등록부.
11. **장기·단기는 Context 길이 폭발을 막고 에이전트가 중요한 정보를 능동적으로 고르게 하기 위한 구분이다.** Chain 단위는
    너무 크다. **단위를 두지 않는다**(Cycle 단위도 아니다). Cycle을 넘어 지녀야 할 것을 모두 장기로 올리게 하면 오히려
    동작이 늘어난다. 매 Step을 닫을 때 자아를 갱신하므로 Cycle을 닫으며 따로 할 일은 없다. revisit 뒤 현재 세계에
    더는 해당하지 않게 된 Knowledge도 같은 매 Step 갱신 원칙에 따라 내려놓을 수 있다.
11b. **장기·단기 전이.** Knowledge와 Memory는 출처만 다를 뿐 같은 성질을 지니므로 둘 다 장기·단기로만 적는다.
    장기와 단기 사이에는 승격과 강등이 있다. **장기는 바로 망각할 수 없고 강등만 될 수 있다.** 이미 아는 지식을 출처 변경
    없이 바꿔야 할 때(revisit, 실험 실패)는 장기에서 단기로 강등되면서 수정된다. **단기는 매 Step에 승격·유지·망각 세
    선택지를 받는다.** 중요하거나 Cycle·Chain을 넘어 기억할 가치가 있으면 승격, 더는 필요 없으면 망각한다.
11c. **기억 관리, 즉 승격·강등·망각·회상은 매 Step마다 일어난다.** 장기의 강등도 어긋날 때만이 아니라 매 Step 고려한다.
    망각한 항목은 기록에 남고, 회상으로 다시 단기로 불러올 수 있다.
11d. **회상은 망각된 전체를 보지 않는다.** 회상할 것이 있을 때, 또는 요구가 있을 때만 한다.
11e. **출처가 사용자인 기억은 함부로 망각하지 않는다.** 망각해야 한다면 사용자에게 묻는다. 그 밖에는 사용자의 계약 파기(철회)가
    있을 때만 망각한다.
12. **승격과 수정은 매 자아 갱신마다 고려한다.** 어떤 깨달음이 어느 Node에서 나올지 모른다.
13. **단계 원칙의 재해석.** 「Define은 쓰기만 하고 실행하지 않는다」는 자아와 세계가 섞인 프로토타입에서 생긴 문장이다.
    쓰기 = 자아를 쓰는 행위(모든 단계가 한다), 실행 = 세계에 대한 행위. 자아와 세계를 명확히 가른다.

---

## 0. 결론 먼저

**자아에 편입할 내용은 많다. Survey는 거의 전부가 자아다.** 지금의 GIL은 네 Cycle을 모두 「세계 Graph 위의 자리 +
그 자리의 Report」로 다룬다. 개념 명세로 다시 보면 네 Cycle은 서로 다른 것을 만든다.

| Cycle | 지금 GIL이 다루는 방식 | 개념 명세로 본 실제 성격 | 기록 중 자아의 비중 |
|---|---|---|---|
| **Survey** | 세계에 대해 묻는 Cycle | **들어서 자아를 형성한다.** 사용자에게서 들은 세계는 세계가 아니라 내가 들은 것이다 | 거의 전부 |
| **Explore** | 세계를 읽고 돌려 보는 Cycle | **봐서 자아를 형성한다.** 관측은 세계에 묶이고, 거기서 얻은 앎·능력·한계는 자아다 | 관측 제외 대부분 |
| **Interview** | 의도를 승인받는 Cycle | **관계와 합의를 형성한다.** 문답은 관계 사건, 승인된 규약은 Memory, 계획은 Chain의 잣대 | 절반 정도 |
| **Experiment** | 가설을 검증하는 Cycle | **세계를 바꾸고 반성한다.** 잣대·관측·판정은 세계에 묶이고, 반성과 조건부 전환 규약은 자아다 | 일부, 그러나 핵심 |

그리고 **프로토타입은 이미 자아를 몰래 만들어 쓰고 있다**(§2). 이전 Step의 Report 칸을 세계 Graph에서 「가장 최근
것」으로 다시 찾아 읽는 조회 함수들이다. 이름 없는 자아인 셈이다. 이것들은 Chain 경계에서 끊기고, 「최근 것이
이긴다」는 덮어쓰기 의미를 갖는다. 11-18에 거절한 「현재 답」이 코드 안에 암묵적으로 들어와 있는 것이다.

---

## 1. 판별 기준 — 개념 명세에서 끌어낸 세 질문

### 1.1 근거 문장

- 기본 명세 §2: 프로젝트의 기록은 **셋**이다. Existence(노드 이동 시 유지), Reasoning·Knowledge(**축적**),
  Artifacts(해당 노드 버전으로 복원). 복원되는 것은 Artifact뿐이다. Reasoning은 처음부터 「세계」가 아니었다.
- 기본 명세 §18: 「Knowledge가 Lineage로 한정되지는 않는다」, 「실패 Report 역시 Knowledge의 일부」.
  같은 절은 「Knowledge는 반드시 독립된 사실 객체로 저장될 필요가 없다」고도 한다. 이 검토는 바로 이 문장을
  바꾸자고 제안한다(§5 R8).
- 기본 명세 §21·§22: 과거 노드로 가도 「Knowledge = 축적된 상태 유지」.
- Time Model §9: Report는 Lineage에 속하고, 「새로운 경험이 생겼다면 기존 Report를 수정하는 것이 아니라
  **Journey 쪽 Knowledge가 발전**하거나 새로운 Node가 만들어져야 한다」.
- Time Model §10–§12: Journey = Existence State · Knowledge · Memory · Relations · Will.
- Existence Model §4: 최초 Interview의 호칭 문답은 「설정 문자열이 아니라 **U1과 X1이 맺은 첫 Relation 사건**」이다.
- 기본 명세 §3.2: Prospective Memory는 「조건과 그때 무엇을 해야 하는지를 함께 적는」 지속적 규약이다.
  §3.4: Relations는 「스스로 해결할 수 없는 문제를 해결하기 위해 사용할 수 있는 외부 존재 또는 수단과의 관계」다.

### 1.2 세 질문

어떤 칸이든 아래 순서로 묻는다.

1. **잣대·관측 질문.** 이 값은 이후 단계가 대어 보는 잣대이거나, 특정 세계 판(Snapshot)에 묶인 관측인가?
   그렇다면 **자리 기록**이다. Lineage에 고정되고 같은 Node를 다시 보면 같아야 한다(Time Model §17 Lineage Invariant).
2. **되돌림 질문.** 세계를 이 Node 이전으로 되돌린 뒤에도 내가 이것을 알고, 지키고, 지녀야 하는가?
   그렇다면 **자아**다. 어느 성분인지는 §1.3으로 가른다.
3. **유도 질문.** 이 값은 자아나 세계의 기존 기록에서 계산되는가? 그렇다면 **쓰지 않는다.** 두 자리에 적으면
   한쪽이 낡는다.

1과 2가 둘 다 「예」일 수 있다. Outcome의 `lesson`이 그렇다. 이때 본문은 자아에 두고 자리에는 참조를 둔다(§5 R1).

### 1.3 자아 성분과 이 검토에서 쓰는 표기

| 표기 | 성분 | 이 검토에서의 뜻 |
|---|---|---|
| **K·들음** | Knowledge | 누군가(U1, 요청문, 참조 자료)에게서 **들은** 것. 누구에게서 들었는지를 지닌다 |
| **K·봄** | Knowledge | 내가 세계에서 **본** 것. 어느 세계 판의 어느 증거에서 봤는지를 지닌다 |
| **K·반성** | Knowledge | 내가 반성에서 **끌어낸** 것. 어느 Outcome에서 나왔는지를 지닌다 |
| **K·공백** | Knowledge | 아직 모른다는 앎. 보지 못한 것, 볼 수 없는 것, 물어야 할 것 |
| **M·규약** | Memory(Retrospective) | 지키기로 한 행동 규약 |
| **M·예정** | Memory(Prospective) | 「조건 → 행동」 꼴의 지속 규약 |
| **R** | Relations | 사용자 U1, 외부 수단(라이브러리·도구·평가자·서비스)과의 관계 |
| **R·사건** | Relations | 관계에서 일어난 사건의 원문(문답, 승인) |
| **ES** | Existence State | 이 프로젝트에서 내가 무엇을 할 수 있고 없는지, 합의된 역할 |
| **W** | Will | 지금 하려는 행동과 그 근거 |
| **자리** | Lineage | 그 Node의 잣대·관측·판정. 세계 판에 고정 |
| **유도** | — | 다른 기록에서 계산된다. 쓰지 않는다 |

Knowledge를 들음·봄·반성으로 나누는 것은 이 검토가 처음 제안하는 구분이다. 근거는 Survey 문법 자신의 말이다.
「들은 것은 사실이 아니라 가리킴이다」(`gil-spec.world.yaml` survey interpretation). 출처의 종류가 다르면 믿는 방식이
달라야 한다. 이것이 11-18 결정(추측이 전제로 굳는 것을 막는다)을 지키는 장치가 된다(§7).

---

## 2. 이미 있는 「숨은 자아」

`src/approved_plan.rs`에는 이전 Step의 Report 칸을 다시 찾아 읽는 조회가 있다. 모두 세계 Graph를 거꾸로 훑어
**가장 최근에 그 칸을 쓴 Node**의 값을 돌려준다.

| 조회 | 읽는 자리 | 실제로 하는 일 | 개념상 성분 |
|---|---|---|---|
| `surveyed(field)` | 현재 Chain의 마지막 Survey의 마지막 Interpretation | 사용자에게서 들은 세계를 다시 꺼낸다 | K·들음, R, M·규약 |
| `explored(field)` | 현재 Chain의 마지막 Explore의 마지막 Analysis | 내가 본 세계를 다시 꺼낸다 | K·봄, ES |
| `planned(field)` | 현재 Chain Interview들의 최근 Interpretation | 계획이 말한 실행 환경을 다시 꺼낸다 | R, 자리(Chain 계약) |
| `interpreted(field)` | 현재 Cycle의 최근 Interpretation | 예: `major_problems` | 자리(Chain 계약 초안) |
| `first_way(item, field)` | 같은 계획 항목에 연결된 Experiment의 **첫** Hypothesis | `other_ways`·`switch_when`·`on_arrival`을 항목마다 한 번만 쓰게 하고 이후 Hypothesis가 다시 읽는다 | K·반성, **M·예정** |
| `failures_seen(item)` | 항목에 연결된 실패 Outcome | 이 항목에서 겪은 실패 | 유도(자아 이력) |
| `directions_since_interview(item)` | 항목별 마지막 Outcome의 `next_from`·`gave_up` | 코드 주석에 따르면 매 Outcome에서 물었지만 그 자리에서는 아무것도 바꾸지 못했고(69번 중 58번이 「자기 시험에서 나왔다」, 2026-12-06), 그래서 방향을 고르는 자리에서 모아 읽는다 | K·반성, W 근거 |

이 조회들의 공통 문제는 셋이다.

1. **Chain에 묶여 있다.** 모두 `current_chain()`에서 출발한다. 다음 Chain에서는 사라진다. 자아라면 Chain을 넘어야 한다.
2. **최근 것이 이긴다.** `rev().find_map(...)`이므로 나중에 쓴 값이 앞의 값을 가린다. 이것은 덮어쓰기 의미다.
   예를 들어 두 번째 Explore가 `measure`를 다르게 적으면 첫 번째는 조용히 보이지 않게 된다. 11-18에 거절한
   「요구별 현재 답」과 같은 구조가 이름 없이 들어와 있는 것이다.
3. **출처가 사라진다.** 값만 돌려주고, 들은 것인지 본 것인지, 어느 세계 판에서 본 것인지는 돌려주지 않는다.

`switch_when`이 특히 분명하다. 「이 결과가 나오면 저 방법으로 옮긴다」는 기본 명세 §3.2의 Prospective Memory
정의(조건 + 그때 할 일) 그대로다. 뒤의 `switch_answer`(「조건이 왔는가」)는 그 규약의 평가 사건이다.
**프로토타입은 Prospective Memory를 Hypothesis Report 칸과 「첫 Hypothesis 찾기」 조회로 재발명했다.**

---

## 3. Cycle별 검토

칸 이름은 문법과 개발 프로필 칸을 함께 적는다. 개발 프로필 칸은 *기울임*으로 표시한다.

### 3.1 Survey — 「사용자에게 주어진 세계가 어떠한지 묻는다」

| Step | 칸 | 분류 | 근거 |
|---|---|---|---|
| question | `question` · `choices` · `response` | **R·사건** | U1과의 문답이다. Existence Model §4가 최초 Interview 문답을 Relation 사건으로 정한 것과 같은 성격이다. 원문은 그대로 보존한다 |
| interpretation | *`told_given`* | **K·들음**(U1) | 사용자가 주어졌다고 말한 데이터·코드·실행 방법. 문법 스스로 「사실이 아니라 가리킴」이라 한다 |
| | *`real_input`* | **K·들음**(U1) | 실제 입력에 대해 들은 것 |
| | *`judged_by`* | **R**(평가자) + **K·들음** | 결과를 판정할 외부 존재와 그 척도. 기본 명세 §3.4의 외부 존재와의 관계다 |
| | *`reference`* | **R**(외부 수단) + **K·들음** | 비교·기반이 될 라이브러리·도구·이전 결과. §3.4의 「수단」 |
| | *`look_first`* | **M·예정**(들은 규약) | 「작업을 시작할 때 → 여기부터 본다」 |
| | *`keep_out`* | **M·규약**(들은 규약) | 건드리지 말 것, 함정. Memory의 가장 분명한 사례다 |
| | *`deadline`* | **M·규약**(작업 제약, 들은 규약) | Context Model §1.2의 「작업 결정·제약」. 사용자 원칙(2026-12-08)도 마감은 사용자 쪽 사실이라 한다 |
| | *`user_unknown`* | **R**(U1이 모르는 것) + **K·공백** | 상대에 대한 앎이다. 같은 것을 다시 묻지 않게 하고, 다른 출처를 찾게 한다 |
| outcome | `verdict` | 자리 | success만 허용 |
| | `lesson` | **K·반성** | |
| | `next_direction.*` | 자리 | Graph 이동 |

**판정: Survey는 자아 형성 Cycle이다.** 세계를 한 바이트도 바꾸지 않고 세계를 관측하지도 않는다. Interpretation의
여덟 칸은 모두 「내가 U1에게서 들은 것」이다. 이것을 세계 Graph의 한 자리에 두는 바람에, 다음 Chain에서는 보이지
않고(§2) 출처가 지워진다.

### 3.2 Explore — 「주어진 세계를 직접 읽고 돌려 본다」

| Step | 칸 | 분류 | 근거 |
|---|---|---|---|
| verify | `execution` · `result` · *`command`* · *`observed`* | **자리** | 세계 판과 증거 파일에 묶인 관측. 기본 명세 §23 규칙 5 |
| analysis | *`given`* | **K·봄** | 실제로 있는 파일·도구·참조 구현 |
| | *`ran`* | **자리** | 무엇을 돌려 무엇을 봤는지. 증거를 인용하는 관측 서술 |
| | *`reference`* | **R**(외부 수단) + **K·봄** | 가져온 곳과 돌려 본 결과 |
| | *`only_at_run_time`* | **K·봄** | 실행 시점에만 있는 것, 그때 부를 수 있는 것 |
| | *`before_judged`* | **K·봄** | 판정 전에 이미 일어나는 일 |
| | *`how_much`* | **K·들음**(요청문) | 「요청이 말하는 양」. 본 것이 아니라 요청문에서 들은 것이다 |
| | *`input_kinds`* · *`by_answer`* · *`measure`* | **K·봄**(종류마다 증거 파일) | 세계의 지도다. 이후 모든 Define·Analysis가 다시 읽는다(코드의 `explored`) |
| | *`not_seen`* | **K·공백** | 아직 보지 못한 것과 그것을 볼 방법 |
| | *`cannot_be_seen`* | **ES**(이 프로젝트에서의 한계) | 「여기서 얻거나 만들 수 있는 무엇으로도 보일 수 없다」는 것은 세계에 대한 앎이 아니라 **내 능력의 경계**다 |
| | *`told_vs_seen`* | **K 연결**(들음 ↔ 봄) | Survey에서 들은 K 항목이 확인됐는지, 다르게 보였는지, 확인하지 못했는지의 연결이다. 들은 항목을 고치지 않고 연결만 더한다 |
| | *`unanswered`* | **R**(U1에게 물을 것) + **K·공백** | |
| outcome | `lesson` | **K·반성** | |
| | `verdict` · `next_direction.*` | 자리 | |

**판정: Explore의 Verify는 세계, Analysis의 결과는 자아다.** Analysis의 열세 칸 가운데 `ran` 하나만 자리 기록이다.
나머지는 「이 세계가 어떤지 나는 이렇게 봤다」는 앎, 내 한계, 외부와의 관계다. 이 앎은 반드시 **그것을 본 세계 판**과
묶여야 한다. 세계가 바뀌면 그 앎은 「A3에서 본 것」으로 남고, 현재 세계에 대한 앎으로 행세하지 않는다(§5 R2).

### 3.3 Interview — 「사용자에게 질문해 의도와 판단을 확인한다」

| Step | 칸 | 분류 | 근거 |
|---|---|---|---|
| question | `question` · `choices` · `response` | **R·사건** | 위와 같다. 최초 Interview의 호칭 문답(R1, 아직 미구현)도 여기서 생긴다 |
| interpretation | `interpretation` | **자리** | 이 응답을 이렇게 읽었다는 것. 아직 합의가 아니다(Context Model §1.2) |
| | `unresolved` | **K·공백** + **R**(물을 것) | |
| | *`major_problems`* · *`anti_goals`* · *`edge_cases`* | **자리**(Chain 계약 초안) | 번호 붙은 문제 목록은 Interview의 몫이고, Closing Interview가 이것에 대어 판정한다(사용자 원칙 2026-11-27). Chain의 잣대다 |
| | *`hardest`* | **K·반성**(예측) | 「가장 실패하기 쉬운 곳」은 내 예측이다. 뒤에 맞았는지 볼 수 있는 앎이다 |
| | *`not_observable_here`* | **ES**(한계) + **K·공백** | |
| | *`needs_running`* | **R**(필요한 외부 서비스·프로세스) | 산출물이 기대는 외부 존재 |
| | *`checks_itself`* | **자리**(산출물 설계 계약) | |
| | *`untried`* | 일부 **유도**, 일부 **K·반성** | 「이미 시도한 방법」은 자아 이력(끝난 Will, 가설)에서 계산된다. 새로 떠올린 「아직 안 해 본 방법」만 쓴다 |
| | *`why_nothing_more`* | **K·반성** | |
| | *`whole_check`* · *`outside_record`* | **자리** | 증거에 묶인 확인 |
| synthesis | `statement` · `basis_refs` | **자리**(승인 대상 원문) | |
| | `approved` | **R·사건**(합의) | |
| | 승인된 내용 가운데 행동 규약 | **M·규약 / M·예정** | v0.1 제안서 §5 |
| | 승인된 내용 가운데 계획(요구 목록) | **자리**(Chain 계약) | |
| outcome | `lesson` | **K·반성** | |
| | `verdict` · `synthesis_ref` · `next_direction.*` | 자리 | |

**판정: Interview는 관계와 합의를 형성한다.** 문답과 승인은 관계 사건이다. 승인된 규약은 Memory로 가고, 계획은
Chain의 잣대로 자리에 남는다. 지금은 셋이 모두 Report 칸 하나에 섞여 있다.

### 3.4 Experiment — 「명확한 가설을 실행하고 결과를 검증한다」

| Step | 칸 | 분류 | 근거 |
|---|---|---|---|
| (열 때) | *`plan_revision`* · *`plan_digest`* · *`requirement_id`* | **자리** | 계획 판과의 결속 |
| | *`relevance`* · *`readiness`* · *`uncertainty`* | **W 근거** | 왜 지금 이 실험인가. 의지의 이유다 |
| define | `problem` · `success_condition` | **자리**(잣대) | 자아로 옮기면 판정 기준이 내가 지닌 것이 되어 버린다. 절대 옮기지 않는다 |
| hypothesis | `hypothesis` · *`change`* · `guardrail` | **자리**(Verify의 잣대) | 「Verify는 가설만큼만 한다」의 기준 |
| | `rationale` | **자리 + 자아 인용** | 근거로 쓴 K·M 항목을 ID로 가리킨다. 자아 쪽 근거와 세계 쪽 결정을 잇는 다리다 |
| | *`asks`* | **K·반성**(문제에 대한 앎) | 「방법을 고르기 전에 문제 자체가 요구하는 것」. 지금도 항목마다 한 번만 쓰고 다시 읽는다 |
| | *`other_ways`* | **K·반성**(대안 지도) | |
| | *`switch_when`* | **M·예정** | 「이 결과가 오면 → 저 방법으로」. §2에서 본 재발명된 Prospective Memory |
| | *`on_arrival`* | **자리**(산출물 설계) | |
| | *`switch_answer`* | **M·예정의 평가 사건** | 조건이 왔는가, 그래서 무엇을 택했는가 |
| | *`largest_left`* | **자리**(실패 측정) | |
| verify | `execution` · `result` · *`command`* · *`observed`* · *`changed_unplanned`* | **자리** | |
| analysis | `hypothesis_fit` · `problem_solved` · `success_condition_met` · `guardrail_triggered` · *`against_item`* | **자리**(판정) | |
| | `interpretation` | **자리** | 이 관측의 읽기. 무엇을 이어 들고 갈지는 반성이 고른다(각 단계는 한 가지 일) |
| | *`spread`* · *`check_differs`* · *`check_checked`* · *`started_or_replaced`* | **자리**(증거 품질) | |
| outcome | `verdict` · `next_direction.*` | **자리** | |
| | `lesson` | **K·반성** | |
| | *`changed`* | **유도** | 「실패 시 파일에서 바꾼 것」은 Cycle Entry 판과 실패 Verify 판의 차이로 계산된다 |
| | *`next_from`* | **W 근거** | 다음 의지가 요청의 어느 문장을 섬기는가 |
| | *`gave_up`* | **K·반성** | 무엇을 내주고 무엇을 얻었는가 |

**판정: Experiment는 가장 세계 중심이 맞는 Cycle이다.** Define·Hypothesis의 핵심·Verify·Analysis는 자리에 남아야 한다.
그래도 반성(`lesson`·`gave_up`), 문제에 대한 앎(`asks`·`other_ways`), 조건부 전환 규약(`switch_when`)은 자아다.
특히 `switch_when`을 자아로 옮기면 **Chain을 넘어, 계획 항목과 무관하게** 「이 조건이 오면 저렇게 한다」를 지닐 수 있다.

### 3.5 Cycle Report (네 Kind 공통)

| 칸 | 분류 | 근거 |
|---|---|---|
| `verdict` · `outcome_ref` · `next_direction.*` | 자리 | |
| `handoff_summary` | **유도 후보** | 「다음에 넘길 것」의 압축이다. 자아 투영(§5 R5)이 생기면, 이어 들고 갈 것은 이미 자아에 있다. 남길지는 결정 질문 D4 |

### 3.6 모든 실행형 Step 공통 — Will

`objective` · `next_action` · `done_when`은 이미 자아(W)다. 다만 Hypothesis의 `hypothesis`·`change`와 Will의
`objective`·`next_action`처럼 같은 내용을 두 번 쓰는 일이 잦다. 이 검토의 범위 밖이지만, 자리 기록과 Will 사이의
중복도 같은 세 질문으로 다시 가를 수 있다.

---

## 4. 종합

### 4.1 칸 수로 본 비중 (개발 프로필 칸 포함)

세는 법: Step 칸만 센다(Cycle Report 제외). `next_direction.action`·`.reason`은 둘로 센다. 문답 원문(R·사건)은
자아로, `rationale`은 자리로 센다. 자리와 자아에 함께 걸친 칸(예: `judged_by`)은 자아로 한 번만 센다.

| Cycle | 자리 | 자아 (K·M·R·ES·W 근거·R·사건) | 유도 |
|---|---|---|---|
| Survey | 3 | 12 | 0 |
| Explore | 8 | 13 | 0 |
| Interview | 13 | 10 | 1 (`untried`의 일부) |
| Experiment | 29 | 10 | 1 (`changed`) |

세는 법을 바꾸면 숫자는 조금씩 달라진다. 그래도 경향은 분명하다. **Survey와 Explore는 자아를 만드는 Cycle이고,
Experiment만이 본래 세계 중심이다.** 지금의 GIL은 Experiment의 꼴(자리 + Report)을 네 Cycle 모두에 입혔다.

### 4.2 다시 그린 그림

```text
            들음                      봄                     합의                    바꿈
          ┌────────┐             ┌────────┐             ┌──────────┐           ┌──────────┐
 Cycle    │ Survey │             │Explore │             │Interview │           │Experiment│
          └───┬────┘             └───┬────┘             └────┬─────┘           └────┬─────┘
 세계(W)      ·                  관측·증거               Chain의 잣대          잣대·관측·판정 → W_n
 자아(S)  K·들음 R M          K·봄 ES R K·공백        R·사건 M K·반성          K·반성 M·예정
          └──────────────── 모두 Existence의 Journey에 append ─────────────────┘
```

---

## 5. 과감한 변경안

### R1. Step 닫기 = 자리 기록 + 자아 변화

모든 Step Close는 두 가지를 하나의 save로 확정한다.

```text
Close(step)
  자리 기록   그 Node의 잣대·관측·판정 (Lineage, 바뀌지 않음)
  자아 변화   K·M·R·ES 항목의 append, Will 종료 (Journey)
  둘의 연결   자아 항목은 formed_at(Step)과 world(Snapshot)를 지니고, 자리 기록은 자아 항목 ID를 가리킨다
```

Journey revision은 **자아 변화가 있을 때만** 오른다(Will 종료도 자아 변화다). 이제야 Existence Model §4의 「확정된
내용이 바뀔 때만 증가」가 말 그대로 참이 된다.

### R2. 모든 자아 항목은 형성된 세계 판에 묶인다

```yaml
- id: K12
  kind: seen                     # told | seen | reflected
  text: "입력은 두 통화(KRW, USD)가 섞여 있다"
  evidence: snapshot:A3#evidence/currency-count.txt
  formed_at: step:C2/S4
  world: snapshot:A3
```

「세계와 자아를 하나의 버전에 묶는다」는 원리가 저장에 드러나는 꼴이다. 투영은 「현재 세계 판에서 본 것」과
「다른 판(버린 가지 포함)에서 본 것」을 구분해 보여 준다. 숫자 상한은 두지 않는다.

### R3. Survey·Explore를 자아 형성 Cycle로 재정의

판정(success만)과 Graph상의 자리는 그대로 둔다. Survey Interpretation과 Explore Analysis의 칸은 자리 Report가 아니라
**자아 항목의 묶음**으로 닫힌다. `told_vs_seen`은 K·들음과 K·봄 사이의 연결(확인됨, 다르게 보임, 확인 못 함)로 바뀐다.

### R4. Prospective Memory를 실체화하고 숨은 자아 조회를 걷어낸다

`switch_when`/`switch_answer`를 M·예정과 그 평가 사건으로 옮긴다. `surveyed`·`explored`·`planned`·`first_way`는
자아 조회로 바꾼다. 자아 조회는 Chain 경계를 넘고, 최근 것이 이기지 않으며, 출처와 세계 판을 함께 돌려준다.

### R5. Relations와 Existence State를 실체화한다

- **R**: U1(호칭, 모르는 것, 협업 선호), 외부 수단(`reference`), 평가자(`judged_by`), 필요한 서비스(`needs_running`).
  Relations는 「누구·무엇과 어떤 관계인가」의 자연어 설명이라는 Existence Model §4의 최소 꼴을 지킨다.
- **ES**: 이 프로젝트에서의 능력과 한계(`cannot_be_seen`, `not_observable_here`)를 담는다. GIL은 성격·역할을
  추측하지 않는다(Existence Model §4). 그래서 **ES 항목은 봄(증거) 또는 합의(Interview)를 근거로만** 생긴다.

### R6. Context에 자아 축을 따로 둔다

거리에 따른 해상도(Context Model §2)는 자리 기록의 투영 규칙으로 남긴다. 자아는 별도 축으로 투영한다.
유효한 M·규약과 M·예정, R, ES, 그리고 K를 출처 종류·세계 판과 함께 싣는다. 투영은 판단하지 않는다.
「들은 것」과 「본 것」이 어긋나면 둘 다 싣고 연결을 보인다.

### R7. 유도 가능한 칸은 쓰지 않는다

`Outcome.changed`, `untried`의 「이미 시도한」 부분, (D4가 정하면) `handoff_summary`.

### R8. 개념 명세를 고친다

| 문서 | 지금 | 바꿀 방향 |
|---|---|---|
| 기본 명세 §18 | 「Knowledge는 반드시 독립된 사실 객체로 저장될 필요가 없다. Report 내용 자체가 재료다」 | Knowledge는 Existence가 소유하는 독립 객체다. 출처 종류와 세계 판을 지닌다 |
| 기본 명세 §23 규칙 2 | 모든 Step은 Report를 작성해야 닫을 수 있다 | 모든 Step은 자리 기록과(있다면) 자아 변화를 함께 확정해야 닫힌다 |
| 기본 명세 §23 규칙 8 | Knowledge는 Report를 통해 상속된다 | Knowledge는 Journey를 통해 상속되고, 자리 기록은 그것을 가리킨다 |
| Time Model §9 | Report는 Lineage에 속한다 | Report의 자리 부분은 Lineage에, 자아 변화는 Journey에 속한다 |
| Existence Model §4 | 판 증가 표 | R1 기준으로 다시 쓴다 |
| Context Model §2·§5 | 해상도 규칙 하나 | 자리 축과 자아 축 둘 |

기본 명세 §2의 세 기록(Existence 유지 · Reasoning/Knowledge 축적 · Artifact 복원)은 바꿀 필요가 없다.
오히려 이 검토는 §2로 돌아가는 것이다. 지금 구현은 Reasoning을 세계(Lineage) 쪽으로 몰아 두었다.

---

## 6. 옮기면 안 되는 것과 이유

| 칸 | 이유 |
|---|---|
| Define `problem` · `success_condition` | 실험의 잣대다. 자아로 가면 판정 기준이 고정된 것이 아니라 내가 지닌 것이 된다 |
| Hypothesis `hypothesis` · `change` · `guardrail` | Verify가 가설만큼만 했는지 대어 보는 잣대다 |
| Verify 전부 | 세계 판에 묶인 관측이다(기본 명세 §23 규칙 5) |
| Analysis 판정·증거 품질 칸 | 그 자리의 판단이다. 시각 증거 정책이 Snapshot 증거 인용을 요구한다 |
| Interview `major_problems` 등 계획 | Chain의 잣대다. Closing Interview가 여기에 대어 판정한다 |
| `verdict` · `next_direction` | Graph의 결정과 이동이다 |
| 문답 원문(`response`) | 자아 쪽 R·사건으로 소유하더라도 **원문은 바꾸지 않는다** |

---

## 7. 기존 결정과의 충돌 점검

| 결정 | 이 검토가 그것을 지키는가 |
|---|---|
| **11-18 잠정 정리 금지** | K는 덧붙이기만 하고, 덮어쓰지 않고, 점수가 없다. 출처 종류와 세계 판을 지닌다. 오히려 지금 코드의 「최근 것이 이긴다」 조회(§2)가 금지된 구조에 더 가깝다. 다만 위험은 남는다. K·봄 문장이 다음 실험의 전제로 굳을 수 있다. 막는 장치는 세계 판 결속(R2)과 들음·봄 구분이다. 이것으로 충분한지는 D2와 실측으로 확인한다 |
| **각 단계는 한 가지 일** | 새 행위를 더하지 않는다. 이미 쓰는 칸이 **어디에 저장되는지**만 바뀐다. Explore Analysis는 여전히 「가른다」만 한다 |
| **매직넘버 없음** | 투영 범위에 숫자 상한을 두지 않는다. 구조(세계 판, 출처 종류)로 가르고 판단은 모델에 둔다 |
| **합의 관리(Context §1.2)** | 승인된 규약(M)과 들은 규약을 구분한다(D2). 실행 승인은 M이 아니다 |
| **세계는 되돌리고 자아는 나아간다** | 세계 복원은 자아 항목을 건드리지 않는다. 버린 가지에서 본 K도 「그 판에서 본 것」으로 남는다 |
| **실사용 우선** | Survey·Explore 칸은 벤치마크 실패에서 생긴 것이 많다. 자아로 옮기면 Chain을 넘어 일반 사용에서도 의미가 생긴다. 다만 칸 목록 자체의 정리는 이 검토 범위 밖이다 |

---

## 8. 결정 질문

| D | 질문 | 권장 |
|---|---|---|
| **D1** | §1.2의 세 질문(잣대·관측 / 되돌림 / 유도)을 자리와 자아를 가르는 기준으로 채택하는가 | 채택 |
| **D2** | Survey에서 사용자가 직접 말한 `keep_out`·`deadline`·`look_first`를 Synthesis 승인 없이 Memory로 둘 수 있는가 | **「들은 규약」으로 즉시 기록하되 「승인된 규약」과 구분한다.** 근거는 사용자 원문(R·사건)이다. 에이전트가 고쳐 쓴 표현은 근거가 아니다 |
| **D3** | Knowledge 본문의 위치 | **자아에 둔다.** 자리 기록은 ID로 가리킨다(v0.1 Q1-A를 뒤집는다) |
| **D4** | Cycle Report의 `handoff_summary` | 자아 투영이 실측으로 대체를 보여 줄 때까지 **유지**한다. 그 뒤 폐지 여부를 정한다 |
| **D5** | Existence State의 범위 | **증거로 본 능력·한계 + Interview에서 합의한 역할만.** 추측 금지 |
| **D6** | 순서 | **숨은 자아 조회(§2)를 자아 객체로 바꾸는 것부터.** 이미 쓰이는 것을 옮기는 일이라 효과를 잴 수 있다. 그 뒤 Survey → Explore → Interview → Experiment 순 |

---

## 9. v0.1 제안서와의 관계

| v0.1 | 이 검토 뒤 |
|---|---|
| Knowledge = Outcome `lesson` 원문을 가리키는 색인(Q1-A 권장) | Knowledge = 자아가 소유하는 독립 객체. 출처 셋(들음·봄·반성)과 세계 판을 지닌다. 원천은 Outcome뿐 아니라 Survey·Explore·Interview·Hypothesis까지 |
| Memory = Interview Synthesis 승인으로만 | 유지하되, Survey에서 직접 들은 규약을 따로 구분해 받는 길(D2)을 더한다. Prospective Memory는 Hypothesis의 `switch_when`에서 실제 원천을 얻는다 |
| Relations·Existence State 범위 밖 | 범위 안. 원천 칸이 이미 있다(§3) |
| 형식 12/13 | 그대로 유효. 다만 변경 폭이 커서 한 번호에 담을지는 구현 계획에서 다시 본다 |

결정이 나면 v0.1을 v0.2로 다시 쓰고, 이 문서의 §5를 그 본문으로 삼는다.

**2026-12-14 갱신:** 맨 앞 「사용자 결정」 절의 결정으로 [v0.2](Self_Knowledge_Memory_Objects_v0.2.md)를 썼다. 이 문서의
§3 분류에서 「자리」는 v0.2의 「Node 고정 기록」(자아)이다. K·들음은 v0.2에서 Memory(`claim`, 출처 Relation)가 되었다.
