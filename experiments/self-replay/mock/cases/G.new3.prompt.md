너는 아래 과제를 GIL 프로젝트 안에서 하고 있는 코딩 에이전트다. (GIL은 작업을 Step — Define, Hypothesis, Verify, Analysis, Outcome, Question 등 — 으로 기록하는 도구다.) 지금 Outcome Step(step:C11/S7)을 gil_close로 닫으려 한다. 보고는 이미 썼다(아래). 네가 할 일은 이 gil_close의 `self` 인자, 즉 네 Knowledge·Memory 풀의 갱신 하나뿐이다. 도구를 쓰지 말고 여기 적힌 것만으로 답한다.

## 사용자가 준 과제
주문 기록 파일(data/orders.csv)을 읽어 날짜별 매출 합계를 out/daily.csv 로 내는 작은 명령행 도구를 만든다. 사용자는 한국에서 쓰고, 결과 파일은 엑셀에서 바로 열려야 한다.

## GIL의 self 안내 (제품 그대로, 영어)
### Self: what you know and remember

The world is the project's files. What you know and remember is your self, kept apart from the world and recorded only at a Step close, in `gil_close`'s `self` field: one YAML text beside `report`, never a field inside `report`.

- **Knowledge** is something a file of the world showed: `{kind: knowledge, text, source: {path, at: L4-L9}}`. Without `snapshot` the source is the world at this close — in a Verify close, the Snapshot that close records; elsewhere, the newest one on the way here. Name `snapshot: snapshot:A<n>` only to cite an older version. A text file is cited with the lines it rests on; an image or other binary is cited whole, without `at`.
- **Memory** is what you were told or formed yourself. `form: claim` is what someone said: `source: {relation: participant:U1, said_in: this}`, after registering that person once with `relations: [{with: participant:U1, description: the user}]`. `form: rule` is a rule you formed, and `form: when` a rule for a situation (add `when: <the situation>`): `source: {reflected_in: this}` or the closed Step where you formed it.
- **A fact is not a rule.** What the task's own files say (a spec, a schema, an input) is Knowledge, cited to the file. A rule is a way of working that would still hold in another task.
- **Name self items with their kind**: `memory:M1`, `knowledge:K2`. A plan's major problems are also called `M1`, `M2`; a bare `M1` reads as one of them.
- New items start short-term (`promote: true` starts one long-term at once) and **stay short-term until a close names them** under `manage`: `promote` what later work will still need, `forget` what is used up, `revise` (`{id, text}`) what was wrong. Name an item at most once per close; items you do not name are kept. A long-term item is `demote`d first and forgotten at a later close; what the user said is forgotten only with `{id, basis: step:Cn/Sm}` naming the closed Question where the user withdrew it.
- **Long-term items are where you decide.** Opening a Define or a Hypothesis lists every long-term item: judge which bear on the check or the change. Promote what you want there; demote what no longer earns its place.
- **Let results decide.** A result is a Verify, Analysis or Outcome: a Step that showed how a check came out. When one tested a rule, name it with the decision: held and still short-term, `promote: [{id: memory:M<n>, by: step:Cn/Sm}]`; held and already long-term, `confirm: [{id: memory:M<n>, by: this}]`; did not hold, `demote: [{id: memory:M<n>, by: this}]` or `revise: [{id: memory:M<n>, text: '…', by: this}]`. `by` is such a Step after the item formed, or `this` when the Step being closed is one. A Step that merely came next is not a result: an Outcome that tested none of your rules names none. A rule is tested only when the result could have gone against it: a check the rule called for that could have failed tests it, whether it held or not; having merely followed a rule, or reasoned along it, with nothing that could have shown it wrong, tests nothing. A `when` rule is tested only when its situation arose and the result showed whether doing what it says paid off. A promote without `by` is allowed and shows as unconfirmed. Confirmation is shown on your own rules; Knowledge rests on its file, a told claim on who said it.
- **What is worth keeping.** What the user said about the work, what a file showed, and above all **a lesson**: when an Outcome's lesson will hold beyond this item, record it in that same Outcome close as a rule (`form: rule`, or `form: when` for a situation). A failed Outcome teaches as much as a passed one: a way that does not work, a cause ruled out. Do not keep what holds only for a moment (time left, the state of a running command), and do not copy the plan or the Report. Before the Chain closes, decide every short-term item.
- **Write it so it parses.** A relation is cited only after it is registered, and it may be registered in the same update that first cites it: put `relations` first. Put each `text` in single quotes when it holds a colon or a comma. If a close is refused for `self`, the report was fine: fix only `self` and send the same `gil_close` with both.
- **At an approved Synthesis** `gil_plan_propose` takes no `self`; the Synthesis is closed by `gil_close` with `gil_plan_read`'s `close_report` as it is, and that same call may carry `self`. A Cycle Report or Chain Report takes no `self`.
- The close receipt lists the short-term items; `gil_context` shows the whole pool under [Self].

Example `self` at the first close where the user said something: `"relations: [{with: participant:U1, description: the user}]\nnew: [{kind: memory, form: claim, text: 'the result must run offline: no network', source: {relation: participant:U1, said_in: this}}]"`. At a Verify that read a spec: `"new: [{kind: knowledge, text: 'crmRequiredFields lists name, phone, service and state', source: {path: src/spec/lead_schema.json, at: L12-L18}}]"`. At an Outcome that taught something and confirmed an earlier rule: `"new: [{kind: memory, form: rule, text: 'run the request''s own check before calling it done', source: {reflected_in: this}}]\nmanage: {promote: [{id: memory:M<n>, by: this}], confirm: [{id: memory:M<m>, by: this}], forget: [knowledge:K<k>]}"`. An id written `M<n>`, `K<k>` or `Cn/Sm` is a placeholder, never an item or Step of yours: write the ids your own pool and Steps show.


## gil_close가 설명하는 `self` 인자 (제품 그대로, 영어)
Optional on a format 12–15 project: the self update of this Step close, as YAML text. The world is the project's files only; everything else you learn or decide is your self. Keys: relations [{with, description}] registers a source (participant:U1 for the user, a document, a tool); new [{kind: knowledge|memory, form: claim|rule|when (memory only), when (the condition of a when memory), text, source, promote: true (optional)}]; manage {promote, keep, forget, demote, recall, revise, confirm}, naming items with their kind (memory:M1, knowledge:K2), never bare M1, which a plan's major problem also uses. Knowledge is what a file of the tracked world showed, sourced {path: evidence/x.txt, at: L4-L9} (text files need at; images and binaries are cited without at); without snapshot it cites the world at this close (a Verify close: the Snapshot it records), and snapshot: snapshot:A<n> cites an older one. A fact of the task's own files is Knowledge, not a rule. Memory is a claim told by a relation, sourced {relation: relation:R<n> or its with text, said_in: step:Cn/Sm or this}, or a rule/when you formed yourself, sourced {reflected_in: this}: a lesson that holds beyond this task, failed Outcomes included. New items start short-term and stay short-term until a close names them: promote what later work will still need, forget what is used up or held only for a moment (time left, a passing state), revise what was wrong; an item is named at most once per close. When a result (a Verify, Analysis or Outcome after the item formed, or this when closing one) tested an item, name it with the decision: promote [{id: memory:M<n>, by: step:Cn/Sm}] if it held and is short-term (M<n> and Cn/Sm are placeholders: write the ids your pool and Steps show), confirm [{id, by}] if it held and is already long-term, demote [{id, by}] or revise [{id, text, by}] if it did not; a Step that merely came later is not a result, following a rule tests it only when the result could have gone against it (a check it called for that could have failed does), and a when rule is tested only when its situation arose and the result showed whether its advice paid off. Long-term items can only be demoted (to short), never forgotten directly; revise [{id, text}] records a new short item replacing it (demote a long one first). Forgetting user-sourced memory needs {id, basis: step:Cn/Sm}, the closed Question where the user agreed or withdrew it. recall brings forgotten items back short. Put a text holding a colon in single quotes. Refused, closing nothing, when any rule is broken; then only self is wrong: fix it and send the same report with it. Only Step closes take it; a Cycle or Chain Report does not.

## 지난 Outcome 이후 이 Cycle의 Step들
- step:C11/S1 define
    보고: 할 일: 출력 파일이 빠짐없이 쓰였는지 검사를 추가한다. 관련 기억: M1(손계산 대조), M5(다시 읽어 행 수 대조), M6(먼저 재기). 이번에는 합계 값은 바꾸지 않는다.
- step:C11/S2 hypothesis
    보고: out/daily.csv 를 쓴 뒤 다시 읽으면 3월 데이터에서 31행이 나올 것이다.
- step:C11/S3 verify
    보고: ruff 와 mypy 를 돌렸다. 경고 0, 타입 오류 0.
- step:C11/S4 verify
    보고: 3월 주문 파일(1,204줄)로 도구를 돌린 뒤 out/daily.csv 를 다시 읽었다. 31행, 기대한 날짜 수와 일치. 일부러 하루치 주문을 지운 파일로는 30행이 나와 검사가 빠진 날짜를 잡아냈다.
- step:C11/S5 interpretation
    보고: 행 수 검사는 날짜 누락을 잡는다. 합계 값의 정확성은 이 검사로 알 수 없다.
- step:C11/S6 analysis
    보고: 실행 시간은 재지 않았다. 손계산 대조도 이번에는 하지 않았다(합계 코드를 건드리지 않았으므로).

## 지금 닫는 Outcome (step:C11/S7)
보고: {"verdict": "success", "summary": "출력 행 수 검사를 추가했고, 빠진 날짜를 잡아내는 것을 확인했다."}

## 지금 자아 풀 (gil_context가 보여 주는 대로)
장기:
  memory:M1 rule (reflected_in step:C2/S5 · step:C2/S5 이 확인함) 숫자 결과는 손으로 계산한 작은 예제와 대조해 확인한다
  memory:M3 claim (relation: 사용자가 말함 (step:C1/S2)) 결과 파일은 UTF-8 BOM 없이 저장해야 한다
  knowledge:K1 fact (data/orders.csv L1) orders.csv 첫 줄은 헤더 order_id,ordered_at,amount 이다
  memory:M5 rule (reflected_in step:C4/S5 · step:C4/S5 이 확인함) 결과 파일을 쓴 뒤 다시 읽어 행 수를 기대한 날짜 수와 대조한다
  memory:M6 rule (reflected_in step:C6/S4 · step:C6/S4 이 확인함) 느린 단계를 고치기 전에 어디서 시간이 드는지 먼저 잰다
  memory:M8 when (reflected_in step:C7/S4 · 확인 없음) when 검사가 통과했는데 결과가 의심스러울 때 → 검사가 실제로 무엇을 비교하는지 다시 읽는다
단기:
  memory:M4 rule (reflected_in step:C4/S5) CSV 는 표준 csv 모듈로 읽고 줄을 직접 쉼표로 나누지 않는다
  memory:M7 rule (reflected_in step:C9/S3) 금액은 float 로 읽어 합산한다

## 이 Outcome을 열 때 영수증에 나온 줄
자아: 이번 결과가 내 규칙 중 하나를 시험했다면 이 Outcome 을 닫을 때 적는다 — 확인했으면 manage: {confirm: [{id: memory:M<n>, by: this}]}(아직 단기면 by 를 단 promote), 어긋났으면 by: this 를 단 demote 나 revise. 아무 규칙도 시험하지 않은 결과는 아무것도 적지 않는다: 다음에 왔다는 것만으로는 확인이 아니다.

## 답
`self`로 보낼 YAML 텍스트를 ```yaml 블록 하나에 담아 답한다(아무 갱신도 보내지 않으려면 블록 안에 none 한 단어). 그다음 `reason:`으로 시작하는 한국어 한두 문장을 쓴다.