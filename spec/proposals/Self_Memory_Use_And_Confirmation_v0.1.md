# 자아 기억 관리 보완안 v0.1 — 쓸 때 보이고, 결과로 확인한다

상태: **제안(2026-12-15). 같은 날 사용자가 §7의 Q1–Q6을 제안대로 정했고, 첫 측정 뒤 §11의 보완을 정했다. 규범 명세는 바꾸지 않았다.** 구현은 `self-model`
기능 뒤에서 §8 순서로 한다. [자아 모델 제안서 v0.2](Self_Knowledge_Memory_Objects_v0.2.md)
위에 얹는 보완이다. v0.2의 결정(세계 = 파일, 장기·단기·망각 풀, 저절로 일어나는 전이 없음, 숫자 상한 없음, 관련성 점수 없음)은
그대로 둔다. 「가칭」으로 적은 칸 이름과 §7의 질문은 결정이 아니다.

근거는 벤치마크 두 run의 원본 기록이다. run 49300871992(head c076926)와 run 49326581963(head 062231c)으로, 둘 다
gpt-6-luna를 썼고 과제 셋을 3번씩 돌렸다(18 trial, 그중 하나는 환경 설정 실패로 에이전트가 돌지 않음). 기준
run 49193952649(같은 조건, 자아 없음)도 비교에 썼다.

---

## 0. 한눈에

```text
지금   항목을 만든다 ──(6번 닫은 뒤)──▶ 승격한다 ──▶ 끝            확인도, 수정도, 망각도 없다
                         기억은 압축 직후 context에서만 보인다

보완   항목을 만든다 ──▶ 쓸 자리에서 보인다 ──▶ 결과가 확인하거나 어긋난다 ──▶ 승격 / 수정·강등
       (사실은 Knowledge,       (Define·Hypothesis를 열 때)     (by: 그 결과가 있는 Step)
        행동 규칙만 rule)
```

| # | 보완 | 바꾸는 곳 | 성격 |
|---|---|---|---|
| B1 | 쓸 때 보인다 | Define·Hypothesis 열기 영수증에 장기 항목 | 투영 |
| B2 | 결과로 확인한다 | `manage`의 `promote`·`revise`·`demote`에 선택 칸 `by` | 저장 |
| B3 | 사실은 Knowledge로 쉽게 | Knowledge 출처에서 `snapshot` 생략 가능 | 입력 |
| B4 | 실패에서 배운다 | 실패한 Outcome의 영수증 한 줄, 안내 | 안내 |
| B5 | Chain을 넘어 잰다 | 두 Chain 평가 묶음 | 측정 |

---

## 1. 무엇을 보았나

### 1.1 승격이 판단이 아니라 시간표다

두 run에서 만들어진 rule 22개 가운데 20개가 Outcome 닫기에서 만들어졌다. run 49326581963의 rule 20개 가운데 13개는
**정확히 6번 닫은 뒤**, 즉 다음 Experiment의 Outcome에서 승격되었다. 승격하면서 어떤 결과가 그 rule을 확인했는지 가리킨
닫기는 하나도 없다. 같은 run에서 `forget`·`revise`·`demote`·`recall`은 0번이다. 만든 것은 모두 결국 장기가 되었다.

v0.2 안내(「나중 결과가 확인하면 승격하라」)는 지켜졌지만 문자 그대로만 지켜졌다. 확인이 무엇인지 적을 자리가 없으니,
「한 Cycle을 더 지났다」가 확인을 대신했다.

### 1.2 장기와 단기가 에이전트에게 다르지 않다

- `gil_context`는 장기와 단기를 같은 꼴로 모두 싣는다(v0.2 §7). 승격은 한 목록에서 다른 목록으로 줄을 옮기는 일이다.
- 닫기 영수증은 단기만 싣는다. 장기는 영수증 어디에도 없다.
- 그래서 「장기로 지닌다」가 행동에 아무 차이를 만들지 않는다. 정리할 까닭도 생기지 않는다.

### 1.3 기억이 닿는 때가 드물다

- `gil_context`는 거의 Codex의 대화 압축 직후에만 읽혔다. trial마다 2–3번, 약 25분 간격이다. 기준 run도 같다.
- 압축 요약에는 기억 id가 하나도 남지 않았다.
- [Self]는 30–40 KB context의 6–9 KB 자리에 있다. 위치는 앞쪽이지만, 읽는 순간 자체가 드물다.
- 에이전트가 사용자에게 보낸 메시지 어디에서도 자기 기억을 말하거나 근거로 삼지 않았다. 추론은 암호화되어 읽을 수 없다.
- 쓰였을 수 있는 흔적은 하나다. ks t1이 「나중 시각까지 값이 유한한지 확인하라」 rule을 만든 뒤 Define의 유한성 검사가
  14개 중 1개에서 23개 중 15개로 늘었다. 같은 Outcome의 교훈이 대화 안에 있었으므로 기억 풀 덕분이라고 단정할 수 없다.

### 1.4 한 과제 안에서는 이미 있는 것을 다시 적는다

압축 뒤 읽은 context의 「Previous Cycles」는 지나온 Cycle의 Outcome 교훈을 이미 모두 싣는다(ks t1은 15개). 그래서 90분짜리
한 과제 안에서 rule은 이미 보이는 교훈을 다시 적는 셈이 된다. 장기 기억이 제 값을 하는 곳은 **다음 Chain, 다음 과제**인데,
지금 벤치마크는 매 trial을 빈 풀로 시작하므로 그것을 재지 못한다.

### 1.5 무엇을 적는지가 치우친다

- **성공에서만 배운다.** run 49326581963의 실패한 Outcome 39개에서 rule은 1개만 나왔다. ks t1은 해상도·시간 간격을
  27번 바꾸며 실패했고, 그 교훈(「NSTEP을 늘려도 오차가 줄지 않는다」 등)은 Outcome report에만 남았다.
- **사실을 rule로 적는다.** react의 「rule」 대부분은 명세 파일이 말한 사실이었다. 예: 「missingFields는 CRM 필수 목록으로
  계산한다」는 `src/spec/lead_schema.json`의 내용이다. Knowledge여야 할 것이다. 그런데 이 run에서 Knowledge는 0개다.
  출처에 Snapshot·경로·줄 범위를 모두 적어야 하고, 지금 닫히는 Verify가 만드는 판은 아직 인용할 수 없다.
- **좋은 rule도 있었다.** ks의 rule은 다른 과제에도 통하는 방법이었다. 예: 「변환 좌표계에서는 비선형 미분을 물리 좌표로
  되돌려 원점과 그 밖에서 chain-rule 계수를 검증한다」.

### 1.6 자리를 잘못 찾은 `self`

react에서 `self`를 `gil_close`의 별도 인자가 아니라 report 객체 안의 필드로 넣은 닫기가 9번(두 run 합 10번) 있었다. Core는
그것을 report 필드 하나로 받아 저장했고, 영수증은 「단기 항목 없음」이라고 말했다. 그 rule들은 기억 풀에 들어가지 않았다.
이것은 2026-12-15에 고쳤다(`src/mcp/body.rs`: report 안의 `self`는 거절하고, 별도 인자를 가리킨다). 아직 커밋하지 않았다.

---

## 2. B1 — 쓸 때 보인다

> **Define과 Hypothesis를 열 때, 열기 영수증이 장기 항목을 원문 그대로 보인다.**

```text
GIL progress: step:C7/S1 · define opened
…
Self (long-term, as recorded — judge which bear on this check):
  memory:M2 rule (reflected @ step:C3/S5) For a high-order collocation solver, check finite MSE at later times …
  memory:M4 rule (reflected @ step:C5/S5) When solver checks use only step-aligned times, test off-grid times …
  memory:M1 claim (relation:R1 participant:U1 @ step:C1/S1) the hidden relative MSE must remain at most 1e-7 …
```

- **왜 그 자리인가.** Define은 무엇을 확인할지, Hypothesis는 무엇을 바꿀지 정하는 자리다. rule이 행동을 바꿀 수 있는
  곳이 여기다. 압축 직후의 `gil_context`는 그대로 둔다.
- **고르지 않는다.** 관련성 점수는 두지 않는다(v0.2 §14). 장기 항목을 모두 싣고, 무엇이 이번 확인에 닿는지는 모델이
  판단한다. 단기는 싣지 않는다. 단기는 닫기 영수증이 이미 보인다.
- **이것이 장기와 단기의 차이가 된다.** 장기는 「다음 확인을 정할 때 매번 보이는 것」, 단기는 「아직 정하지 않은 것」이다.
  승격이 보이는 결과를 낳으므로, 무엇을 장기로 둘지가 실제 판단이 된다. 장기가 많아지면 영수증이 길어진다. 이것이
  강등의 압력이다. 숫자 상한은 두지 않는다.
- **크기.** 줄당 출처를 줄여 적는다(`reflected @ step`, `relation:R1 @ step`, `snapshot:A3 path L1-L3`). 원문 text는 줄이지
  않는다. 열기 영수증의 바이트 변화는 `tools/chain-context-bench`로 잰다.
- 장기 항목이 없으면 아무 줄도 싣지 않는다.

---

## 3. B2 — 결과로 확인한다

> **`promote`·`revise`·`demote`는 그 결정의 근거가 된 결과가 있는 Step을 `by`로 가리킬 수 있다.**

```yaml
manage:
  promote: [{ id: memory:M3, by: step:C7/S3 }]          # 이 Analysis의 결과가 M3을 확인했다
  demote:  [{ id: memory:M2, by: step:C9/S3 }]          # 이 결과가 M2와 어긋났다
  revise:  [{ id: memory:M4, text: '…', by: step:C9/S5 }]
  promote: [memory:M5]                                    # by 없이도 된다 (v0.2 O2)
```

- **Core가 검사하는 것:** `by`가 같은 Existence의 닫힌 Step이고(지금 닫히는 Step이면 `this`), 그 Step이 항목의 `formed_at`보다
  뒤라는 것. 그 Step의 결과가 정말 항목을 확인하거나 반박하는지는 판정하지 않는다. 모델과 사람이 원본을 읽고 판단한다.
- **선택 칸이다.** 만든 Step에서 바로 승격하는 일(v0.2 O2)과 사용자가 말한 claim의 승격은 확인할 결과가 없을 수 있다.
  이 경우 `by`를 적지 않는다. 없는 것은 「확인 없이 승격」으로 그대로 보인다.
- **보이는 곳:** B1의 열기 영수증, `gil_context`, Monitor 항목 상세에 `confirmed by step:C7/S3`·`unconfirmed`로 싣는다.
  「한 번 더 지났으니 승격」과 「이 결과로 확인했으니 승격」이 기록에서 구별된다.
- **안내:** Outcome을 닫을 때 「이번 결과가 장기·단기 rule 가운데 무엇과 맞았고 무엇과 어긋났는가」를 묻는다. 어긋난 장기
  rule은 `demote`나 `revise`로 내리고, 그 결과 Step을 `by`로 단다. 1.1에서 본 것처럼 묻지 않으면 강등·수정은 일어나지 않았다.
- **저장:** 관리 기록에 `by: StepRef`를 더한다(없으면 칸이 없다). 기존 형식 12–15의 기록은 그대로 읽힌다. 형식 번호를 올릴지는
  §7 Q4다.

---

## 4. B3 — 사실은 Knowledge로 쉽게

> **Knowledge 출처의 `snapshot`을 적지 않으면, 이 닫기가 인용할 수 있는 가장 최근 판을 뜻한다.**

```yaml
new:
  - { kind: knowledge, text: 'crmRequiredFields lists name, phone, service and state', source: { path: src/spec/lead_schema.json, at: L12-L18 } }
```

| 닫기 | `snapshot`을 적지 않았을 때 |
|---|---|
| Verify | 이 닫기가 지금 기록하는 판(v0.2 slice 1에서 미룬 「같은 Verify가 만드는 판 인용」) |
| 그 밖의 Step | 지금 위치에서 가장 최근에 기록된 판. Verify가 없었다면 시작 판 `snapshot:A1` |

- Core는 지금처럼 그 판의 manifest에 `path`가 있는지, 줄 범위가 맞는지 검사한다. 저장되는 출처에는 판 번호를 채워 적는다.
  나중에 읽는 사람은 생략 여부와 상관없이 같은 꼴을 본다.
- **안내:** 「파일이 말한 사실은 Knowledge다. rule은 다른 일에도 통하는 행동 규칙만이다. 명세나 입력 파일의 내용을 rule로
  옮기지 않는다.」 1.5의 react 사례를 예로 든다.
- 작업 폴더에서 아직 판에 들어가지 않은 파일을 인용하면 지금처럼 거절한다. 거절문은 「다음 Verify가 판을 기록한 뒤
  인용하라」고 말한다.

---

## 5. B4 — 실패에서 배운다

> **실패한 Outcome의 닫기 영수증이 교훈을 rule이나 when으로 남길지 한 줄로 묻는다.**

```text
Self: this Outcome failed. If its lesson holds beyond this item — a way that does not work, a cause ruled out —
record it now as a rule, or a `when` rule for the situation (gil_close self → new).
```

- 실패는 「이 방법은 통하지 않는다」, 「이 원인은 아니다」를 남긴다. 다음 Chain에서 같은 실패를 피하게 하는 것은 이 교훈이다.
- 강제하지 않는다. 기록 여부는 모델이 고른다. 성공한 Outcome에는 지금처럼 영수증의 일반 안내만 있다.
- `when` 꼴의 예를 안내에 넣는다: `when: 'raising resolution does not lower the error'`, `text: 'look for a formula error before tuning further'`.

---

## 6. B5 — Chain을 넘어 잰다

한 과제 안의 점수로는 장기 기억의 효과를 잴 수 없다(1.4). 재야 할 질문은 「앞 Chain에서 남긴 장기 기억이 다음 Chain의
행동을 바꾸는가」다.

| 팔 | 첫 Chain | 둘째 Chain |
|---|---|---|
| 기억 이어감 | 과제 A | 같은 프로젝트·같은 Existence에서 과제 A′. 장기 풀을 그대로 지닌다 |
| 빈 풀 | 과제 A | 새 프로젝트에서 과제 A′ |

- A′는 A와 방법을 공유하되 답은 다른 과제다. 예: 같은 PDE 풀이기의 다른 방정식, 같은 그래프 라이브러리의 다른 알고리즘
  가속. 같은 과제를 그대로 두 번 하면 답 자체를 기억하므로 재려는 것이 아니다.
- 보는 것: 둘째 Chain의 점수와 시간, 첫 Chain에서 이미 실패한 방법을 다시 시도한 횟수, 둘째 Chain의 Define·Hypothesis가
  장기 항목을 인용한 횟수, 장기 항목의 강등·수정.
- 이 묶음은 벤치마크 과제 설계가 따로 필요하다. 이 보완안은 질문과 팔만 정한다(§7 Q5).

---

## 7. 정해야 할 것

| # | 질문 | 제안 |
|---|---|---|
| Q1 | B1에서 무엇을 싣는가 | **결정:** 장기 항목 전부(claim·rule·when·Knowledge). rule·when만 실으면 사용자가 한 말이 빠진다 |
| Q2 | B1을 어느 열기에 싣는가 | **결정:** Define과 Hypothesis. Survey·Explore·Interview의 Question 열기에는 싣지 않는다(물을 것을 정하는 자리라 rule이 덜 닿는다) |
| Q3 | B2의 `by`를 필수로 할까 | **결정:** 선택. 필수로 하면 O2 결정(바로 승격)과 사용자 claim 승격이 막힌다 |
| Q4 | `by` 칸 때문에 형식 번호를 올릴까 | **결정:** 올리지 않는다. 형식 12–15는 `self-model` 기능 빌드(개발·벤치마크)에서만 만들어지고 아직 배포된 적이 없다. v0.2 §9.2의 「한 형식 번호는 한 꼴」은 배포된 꼴 사이의 약속이므로, 배포 전의 꼴에 선택 칸을 더하는 것은 같은 번호 안에서 한다. 배포 뒤에 칸을 더할 때는 번호를 올린다 |
| Q5 | B5의 A′를 무엇으로 할까 | **결정:** 지금 과제 셋과 방법을 공유하는 변형 과제를 새로 만든다. 같은 과제의 반복은 쓰지 않는다 |
| Q6 | B4를 성공한 Outcome에도 쓸까 | **결정:** 쓰지 않는다. 성공에서는 이미 rule이 나온다(1.5) |

---

## 8. 구현 순서

모두 `self-model` 기능 뒤에 둔다.

1. **B4·B3 안내** — 영수증 한 줄, `workflow_self.md`, `gil_close` 설명, i18n 5개 언어. 저장을 바꾸지 않는다.
2. **B3 입력** — `snapshot` 생략과 Verify의 새 판 인용. 출처 검사는 그대로 쓴다.
3. **B1 투영** — 열기 영수증. `tools/chain-context-bench`로 바이트를 잰다.
4. **B2 저장** — `by` 칸, 검사, Context·Monitor 표시, 복원 불변식.
5. **측정** — 같은 조건으로 벤치마크 3×3 한 번(관리 행동이 바뀌었는지: `by`의 비율, 강등·수정·망각 횟수, Knowledge 수,
   실패 Outcome의 rule 수). 그다음 B5.

1–3은 저장 형식을 바꾸지 않으므로 먼저 하고 잴 수 있다.

**구현 상태(2026-12-15).** 1–4를 한 번에 넣었다. 커밋하지 않았고, 5(측정)는 하지 않았다.

- 저장: 관리 기록에 선택 칸 `by: [{id, step}]`. 복원 검사는 `by`가 그 닫기의 promote·demote·revise에 딸리고, 항목이 형성된
  Step보다 뒤이며, 그 닫기보다 앞이거나 같은지를 본다. 같은 항목의 demote와 revise는 한 결과만 가리킬 수 있다.
- 입력: `promote`·`demote`는 `memory:M3`이나 `{id, by}`를, `revise`는 `{id, text, by}`를 받는다. `by`는 닫힌 Step이나 `this`.
- Knowledge 출처의 `snapshot`을 빼면 그 닫기 시점의 세계(`Project::world_snapshot`)를 쓴다. Verify 닫기는 자아를 적용하기 전에
  새 판을 등록하므로, 그 판의 manifest로 경로와 줄을 검사한다(출처 검사 함수가 판 이름과 manifest 주소를 함께 받도록 바꿨다).
- 영수증: Define·Hypothesis 열기에 장기 항목 전부, Outcome 열기에 확인·어긋남을 묻는 한 줄(rule·when이 있을 때),
  실패한 Outcome 닫기에 교훈을 묻는 한 줄. 장기 항목 줄에는 `confirmed by step:…` 또는 `unconfirmed`가 붙는다.
- Monitor: 풀 항목 view에 `confirmed_by`(장기만), 패널의 항목 상세에 표시.
- 안내: `workflow_self.md`, `gil_close.self` 설명, i18n 5개 언어.
- report 객체 안의 `self` 필드는 거절한다(1.6).

---

## 9. 검증 사례

| # | 사례 | 기대 |
|---|---|---|
| U1 | 장기 M2·M4가 있는 프로젝트에서 Define을 연다 | 열기 영수증에 M2·M4가 원문과 줄인 출처로 실린다. 단기는 실리지 않는다 |
| U2 | 장기 항목이 없는 프로젝트에서 Define을 연다 | 자아 줄이 없다 |
| U3 | `promote: [{id: memory:M3, by: step:C7/S3}]`, C7/S3은 M3 형성보다 뒤의 닫힌 Step | 승격. Context에 `confirmed by step:C7/S3` |
| U4 | `by`가 M3 형성 자리보다 앞이거나 열린 Step | 거절. 자아만 거절되었다고 말한다 |
| U5 | `promote: [memory:M5]` | 승격. `unconfirmed`로 보인다 |
| U6 | Analysis 닫기에서 `source: {path: src/spec/a.json, at: L1-L3}` | 가장 최근 판으로 채워 저장한다. 그 판에 파일이 없으면 거절 |
| U7 | Verify 닫기에서 방금 만든 `evidence/run.txt`를 `snapshot` 없이 인용 | 이 Verify가 기록하는 판으로 저장한다 |
| U8 | 실패한 Outcome을 닫는다 | 영수증에 B4 한 줄이 있다. `self` 없이 닫아도 닫힌다 |
| U9 | report 객체 안에 `self` 필드 | 거절. 별도 인자를 가리킨다(1.6, 이미 구현) |

---

## 10. 이 보완안이 하지 않는 것

- 관련성 점수로 장기 항목을 고르거나 줄이는 일
- 승격·망각을 시간이나 횟수로 자동으로 일으키는 일
- `by`가 가리킨 결과가 정말 확인인지 Core가 판정하는 일
- Chain 닫기에서 정하지 않은 단기 항목을 자동으로 망각하는 일(v0.2 결정 11)

---

## 11. 첫 측정 뒤 보완(2026-12-15)

run 49424721813(head 12f2dd2, 같은 조건)은 Codex 계정 사용량 한도로 6개 trial이 약 47분에서 끊겨 점수 비교가 되지
않는다. 다만 자아 사용 행동은 읽을 수 있었다(trial 8개, vf2 t2는 대역이 차례를 받지 못해 제외).

- 좋아진 것: Knowledge 0 → 13(모두 `snapshot` 생략, 실제 경로·줄), 실패한 Outcome에서 항목을 남긴 비율 1/31 → 7/20,
  Define·Hypothesis 본문이 기억 id를 인용 0 → 11(trial 3개).
- 그대로인 것: demote·revise 0. 승격 56개 중 `by` 34개인데, Outcome의 `by: this` 18건을 그 Outcome의 교훈과 맞춰
  읽으면 규칙과 관련된 결과는 대략 3분의 1이다. 승격은 여전히 형성 뒤 0–1 Cycle에 몰린다.
- 새로 드러난 것: 이미 장기인 항목을 `by`와 함께 다시 promote하다 거절된 것이 15번(장기 항목을 확인할 길이 없었다),
  `by`가 hypothesis·question·synthesis·interpretation을 가리킨 것이 10번.

사용자가 같은 날 아래 세 보완을 정했다.

| | 보완 | 구현 |
|---|---|---|
| 가 | 이미 장기인 항목을 나중 결과로 확인한다 | `manage.confirm: [{id, by}]`, `by` 필수, 층위는 그대로. 저장은 같은 `by` 칸이다: 그 닫기가 demote하지 않는 장기 항목의 `by`가 확인이다. 같은 닫기에서 promote·demote·revise하는 항목은 confirm할 수 없다. 장기 항목을 promote하면 confirm을 안내하며 거절한다. |
| 나 | `by`는 결과만 가리킨다 | 닫힌 Verify·Analysis·Outcome(또는 지금 닫는 Step이 그중 하나일 때 `this`). Step 종류는 구조이므로 Core가 닫을 때 검사한다. 복원 검사는 그래프 없이 순서만 본다. |
| 다 | Outcome 질문을 바꾼다 | "이번 결과가 규칙을 시험했으면 적는다. 다음에 왔다는 것만으로는 확인이 아니다." 실패한 Outcome 줄에 "갖고 있던 규칙이 여기로 이끌었으면 by: this로 demote·revise"를 더했다. |

함께 바꾼 것: 확인·확인 없음 표시는 스스로 만든(reflected) 기억에만 붙인다. Knowledge는 파일이, 들은 claim은 말한
사람이 근거이므로 결과로 확인할 대상이 아니다(run 49424721813에서 Knowledge를 Outcome으로 "확인"한 승격이 있었다).
`by`를 받는 항목의 출처는 제한하지 않았다.

### 11.1 예시 id는 자리표시로 쓴다(2026-12-15)

안내·도구 설명·영수증의 예시가 `memory:M3`, `knowledge:K1`, `step:C7/S5`처럼 실제로 있을 수 있는 id를 쓰면,
모델이 예시를 지시로 읽어 자기 풀의 같은 id 항목에 그 조작을 적을 수 있다. 모의 시험에서 GPT 루나는 보완 전
영수증의 예시 `promote: [{id: memory:M3, by: this}]`를 36개 표본 중 15개에서 그대로 적었다
(`experiments/analyses/selfmock@2-20261215/notes.md`).

그래서 조작이 붙은 예시의 id는 `memory:M<n>`, `knowledge:K<k>`, `step:Cn/Sm`, `snapshot:A<n>`,
`relation:R<n>`처럼 실제 id가 될 수 없는 자리표시로 쓴다. 그대로 베껴 쓰면 Core가 잘못된 참조로 거절하고
아무것도 기록하지 않는다. id의 모양을 설명하는 문장(`memory:M1`, `knowledge:K2`처럼 종류를 붙여 쓴다)과
참조 오류 문구의 예는 조작이 붙지 않으므로 그대로 둔다.
