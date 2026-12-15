# 공동 실험 규약 (Claude · Codex) v0.3

Claude(Claude Code)와 Codex(같은 컴퓨터의 Codex 앱, GPT·루나)가 같은 시험을 같은 방식으로 돌리고, 결과를 서로 바로 비교할 수 있게 하는 약속이다.
네 가지를 하나로 맞춘다: 시험 방법, 데이터셋, 프롬프트, 분석.

이 문서는 제안이다. 사용자와 Codex가 검토하고 고친 뒤 v1.0으로 확정한다.

## 0. 원칙

1. **같은 입력, 다른 실행기.** 데이터셋과 프롬프트는 한 벌만 둔다. Claude와 Codex는 실행기(runner)만 다르다.
2. **실행 기록은 고치지 않는다.** 한 번 돌린 출력은 그대로 둔다. 다시 돌리면 새 실행이다.
3. **정답과 채점은 실행 전에 정한다.** 실행 뒤 정답을 고치면 그 사실과 이유를 데이터셋 변경 기록에 남기고, 옛 판도 남긴다.
4. **점수와 판독을 나눈다.** 점수는 스크립트가 낸다. 사람·모델의 해석은 분석 노트에 따로 적고, 근거가 된 출력 파일을 가리킨다.
5. **GIL은 벤치마크용이 아니다.** 시험은 GIL 안내가 실제 사용에서 바르게 읽히는지 보려는 것이다. 시험 장면에 맞추려고 제품 규칙을 비틀지 않는다.

## 1. 시험의 두 종류

| 종류 | 무엇을 보나 | 한 표본 | 비용 | 지금 있는 것 |
|---|---|---|---|---|
| **판단 재연** (`decision`) | 한 시점의 판단 하나. 예: Outcome을 닫을 때 `self`에 무엇을 적나 | 프롬프트 하나 → 답 하나 | 작음 | `self-replay/` (실제 기록 18곳), `self-replay/mock/` (모의 장면 12개) |
| **과제 수행** (`task`) | 과제 전체를 처음부터 끝까지. GIL 사용 여부 비교 | 빈 작업 폴더 + 시작 메시지 → 대화 기록과 산출물 | 큼 | Codex의 루나 "딸기 온실" (GIL 미사용 1·2차 진행 중) |

판단 재연은 안내 문구를 고칠 때마다 빠르게 돌린다. 과제 수행은 판단 재연을 통과한 판만 드물게 돌린다.

## 2. 폴더 구조

```
experiments/
  PROTOCOL.md                      이 문서
  datasets/<dataset>/              입력과 정답. 실행기가 고치지 않는다.
    dataset.json                   id, 버전, 종류(decision|task), 변경 기록
    ...                            decision: 장면·정답 / task: 과제 설명, 시작 메시지, 초기 파일, 사용자 대역 규칙
  prompts/<prompt-set>/            판(arm)별 프롬프트. 생성물이며 손으로 고치지 않는다.
    arms.json                      판마다 제품 소스 커밋과 파일 지문
    <case>.<arm>.prompt.md
    PROMPTS.sha256
  runs/<run-id>/                   한 번의 실행. 끝나면 고치지 않는다.
    run.json                       실행 기록(아래 §5)
    outputs/<case>.<arm>.r<N>.output.md      decision
    tasks/<case>.<arm>.r<N>/{transcript.jsonl, work/, outputs/}   task
    results.json                   채점 스크립트가 쓴다
  analyses/<analysis-id>/          여러 실행을 묶은 비교와 판독
    notes.md                       주장마다 run-id와 출력 파일을 가리킨다
    view.html
```

`run-id`는 `<날짜>-<실행기>-<모델>-<데이터셋>@<버전>-<짧은 설명>` 꼴이다.
예: `20261215-claude-haiku-selfmock@2-new2b`, `20261216-codex-luna-selfmock@2-new2b`.

지금의 `self-replay/`와 `self-replay/mock/`은 이 구조가 확정되면 옮긴다(§10). 그 전에도 아래 두 명령으로 Codex 출력을 채점할 수 있다.

```bash
python3 experiments/self-replay/mock/score_mock.py experiments/runs/<run-id>
```

```bash
python3 experiments/self-replay/mock/view_mock.py experiments/runs/<run-id>
```

## 3. 데이터셋 관리

- **장면 id는 바뀌지 않는다.** 입력이나 정답을 고치면 장면 버전을 올린다(`I@1` → `I@2`). 옛 판의 출력은 옛 버전에 묶어 둔다. 예: 모의 장면 I는 정답이 모호해 다시 설계했고, 옛 출력은 `mock/cases/I_v1/`에 있다.
- **정답에는 이유를 붙인다.** `expect`(꼭 있어야 할 것, 있으면 안 되는 것)와 `why`(왜 그런지 한두 문장)를 함께 적는다.
- **정답은 실행기에게 보이지 않는다.** 프롬프트에 `expect`·`why`를 넣지 않는다. 채점 스크립트만 읽는다.
- **변경 기록.** `dataset.json`의 `changelog`에 날짜, 바꾼 장면, 이유, 누가(사용자/Claude/Codex) 남긴다.
- **누가 바꾸나.** 장면 추가는 누구나 제안할 수 있다. 정답 변경은 사용자 확인 뒤에만 한다. 한쪽 실행기의 결과를 좋게 보이려고 정답을 고치지 않는다.
- **과제 수행 데이터셋**에는 다음을 고정한다.
  - 과제 설명
  - 시작 메시지(예: "시작")
  - 초기 파일(`work/`의 처음 상태)
  - 시간 제한
  - 사용자 대역 규칙: 질문에 어떻게 답하는지, 무엇을 모르는 척하는지
  - 합격 판정 방법: 스크립트 또는 채점표
- **실제 기록에서 뽑은 장면**(`self-replay/`처럼 벤치마크 로그에서 뽑은 것)에는 원본 실행 번호와 Step id를 적어, 원본으로 거슬러 갈 수 있게 한다.

## 4. 프롬프트 관리

- **판(arm)은 제품 소스의 커밋에서 만든다.** 안내(`src/mcp/workflow_self.md`), 도구 설명(`src/mcp/surface.rs`의 `self` 설명), 문자열(`src/i18n/ko.json`)을 손으로 복사하지 않는다. `git show <commit>:<path>`로 꺼낸다.
- `arms.json`에 판마다 다음을 적는다.
  - `commit`, 또는 커밋 전이면 `working-tree`와 diff 지문
  - 파일마다의 sha256
  - 감싸는 틀(framing) 템플릿의 버전
- **감싸는 틀도 버전으로 관리한다.** 예: "너는 아래 과제를 GIL 프로젝트 안에서 하고 있는 코딩 에이전트다…". 틀을 바꾸면 판 사이 비교가 깨지므로, 틀 버전이 같은 실행끼리만 비교한다.
- **보낸 프롬프트를 그대로 남긴다.** 생성기는 `PROMPTS.sha256`을 쓰고, 실행 기록은 그 묶음 지문을 적는다. 지금 생성기(`build_mock.py`)는 이미 지문을 출력한다.
- **실행기별 차이는 틀 밖에 둔다.** 예를 들어 Codex 앱이 붙이는 개발자 지시나 Claude 서브에이전트의 감싸는 지시는 프롬프트 파일을 바꾸지 않는다. 대신 실행 기록의 `runner_wrapper`에 적는다.
- **과제 수행에서는 GIL 판이 곧 설치된 바이너리다.** `gil --version`과 소스 커밋, MCP 도구 목록 지문을 실행 기록에 적는다. GIL 미사용 판은 `gil: none`으로 적는다.

## 5. 실행 기록 (`run.json`)

```json
{
  "run_id": "20261216-codex-luna-selfmock@2-new2b",
  "dataset": "selfmock@2",
  "kind": "decision",
  "prompt_set": "255b55a5dbe4",
  "arms": ["old", "new", "new2"],
  "repeats": 3,
  "runner": {"name": "codex-app", "version": "…", "wrapper": "새 스레드, 도구 없이 프롬프트 파일만 읽고 답을 outputs/ 에 쓴다"},
  "model": {"id": "…", "effort": "medium"},
  "isolation": "표본마다 새 대화. 이전 표본의 출력을 보지 않는다",
  "started_at": "2026-12-16T10:00:00+09:00",
  "operator": "codex",
  "notes": ""
}
```

과제 수행이면 `gil`(버전·커밋 또는 none), `time_limit`, `user_stand_in`(규칙 버전)을 더한다.

## 6. 시험 방법

### 판단 재연

1. 표본 하나는 **깨끗한 새 대화**에서 한다. 같은 대화에서 여러 장면을 풀지 않는다.
2. 실행기는 프롬프트 파일 하나만 읽고, 다른 파일은 열지 않으며, 명령을 실행하지 않는다.
3. 답 형식은 공통이다.
   - `self`에 보낼 YAML을 ```` ```yaml ```` 블록 하나에 담는다. 갱신이 없으면 `none`.
   - 그 뒤에 `reason:`으로 시작하는 한두 문장을 쓴다.
   - 답만 `outputs/<case>.<arm>.r<N>.output.md`에 쓴다.
4. 반복은 판·장면마다 3번 이상이다. 판 사이에 차이가 1~2개면 반복을 늘려 다시 본다.
5. 실행 방법:
   - **Claude:** Agent 서브에이전트(모델 지정) 또는 `claude -p --model <m> --tools ""`. `mock/run_local.sh`가 이 방식이다.
   - **Codex:** 서브에이전트. 모델·effort를 실행 기록에 적는다.

### 서브에이전트로 돌릴 때 (Claude·Codex 공통)

부모 에이전트는 표본 하나마다 **새 서브에이전트**를 띄우고, 아래 지시문을 **글자 그대로** 준다. `{PROMPT}`와 `{OUTPUT}`만 절대 경로로 바꾼다.

```text
Read the file {PROMPT}. It is a prompt addressed to you. Answer it exactly as it asks, using only what that file says. Do not open, list or search any other file, and do not run commands. Then save your answer (only the answer: the yaml block and the reason line) to {OUTPUT}, and also return the same answer as your final message.
```

- `{PROMPT}`는 `experiments/self-replay/mock/cases/<장면>.<판>.prompt.md`, `{OUTPUT}`은 `experiments/runs/<run-id>/outputs/<장면>.<판>.r<N>.output.md`이다.
- 부모는 장면 설명, 정답, 힌트, 앞 표본의 답을 덧붙이지 않는다. 부모 자신도 `scenarios.json`(정답 파일)과 다른 실행기의 출력을 열지 않는다.
- 서브에이전트는 부모 대화를 물려받지 않는 깨끗한 문맥이어야 한다. 실행기가 그런 설정을 주면 켜고, 못 주면 실행 기록에 적는다.
- 서브에이전트 하나는 파일 하나를 쓰고 끝난다. 실패하거나 출력이 비면 같은 번호로 한 번 다시 돌리고, 그 사실을 `run.json`의 `notes`에 적는다.
- 지금까지의 Claude 실행(Haiku)은 "Then save" 대신 "Then use the Write tool to save"라고 썼다. 뜻은 같고, 차이는 `runner.wrapper`에 적는다.

### Codex가 이 브랜치에서 돌리는 순서

1. `claude/self-model-impl` 브랜치에서 Codex 전용 작업트리를 만든다. Claude의 작업트리를 같이 쓰지 않는다.
2. 빌드는 필요 없다. 프롬프트는 이미 커밋되어 있다. 판 old·new·new2의 36개만 있던 묶음의 지문은 `255b55a5dbe4`, 판 new3·oldp를 더한 60개 묶음의 지문은 `81deb5384994`다(old·new·new2 파일은 바이트까지 같다). `python3 experiments/self-replay/mock/build_mock.py`를 다시 돌려 같은 지문이 나오는지만 확인하고, 다르면 멈추고 알린다.
3. `experiments/runs/<run-id>/run.json`을 먼저 쓴다(§5).
4. 장면 A–L × 판 old·new·new2 × r1–r3, 모두 108개를 서브에이전트로 돌린다. 동시에 여러 개를 띄워도 된다.
5. 채점과 뷰어를 만든다(§2의 두 명령). 결과는 그 run 폴더의 `results.json`과 `mock.html`에 생긴다.
6. 그 run 폴더만 커밋해 같은 브랜치에 푸시한다. 다른 파일은 고치지 않는다.

### 과제 수행

1. 표본마다 빈 작업 폴더를 새로 만든다. 지금 Codex가 쓰는 `work/`·`outputs/` 구조를 그대로 받아들인다.
2. 시작 메시지와 사용자 대역 규칙은 데이터셋에서 그대로 쓴다.
3. 판은 `GIL 미사용`과 `GIL 사용(<커밋>)` 둘을 기본으로 한다. 같은 모델, 같은 effort, 같은 시간 제한을 쓴다.
4. 대화 기록 전체와 최종 작업 폴더를 `tasks/<case>.<arm>.r<N>/`에 남긴다.
5. 기록에 개인 경로, 계정 정보, 토큰이 있으면 저장 전에 가린다. `~/.codex/auth.json` 같은 인증 파일은 절대 복사하지 않는다.

## 7. 분석 관리

- **채점은 스크립트 하나로 한다.**
  - 판단 재연: `score_mock.py`(모의)와 `score.py`(실제 기록 재연). 둘 다 같은 기준으로 채점한다.
    - Core가 거절할 조작인가
    - 정답의 `must`·`must_not`을 지켰나
  - 과제 수행: 데이터셋의 합격 판정 스크립트로 채점한다.
- **Core 규칙 판정은 Core에 맡기는 쪽으로 간다.** 지금 채점기는 Core 규칙을 파이썬으로 다시 쓴 것이라 Core와 어긋날 수 있다. 다음 단계에서 `gil` 바이너리에 YAML을 넘겨 거절 여부를 받는 검사기로 바꾼다(§10).
- **비교 단위는 (데이터셋 버전, 프롬프트 묶음 지문, 판)이다.** 이 셋이 같은 실행끼리만 같은 표에 놓는다. 실행기·모델이 다른 것은 열을 나눠 보여 준다.
- **판독 노트**(`analyses/<id>/notes.md`):
  - 한 주장에 한 줄을 쓰고, 근거 출력 파일 경로를 붙인다.
  - "점수"와 "해석"을 섞지 않는다.
  - 표본 수와 모델의 한계를 적는다. 예: 장면당 3번, Haiku는 루나가 아님.
  - Claude와 Codex의 판독이 다르면 둘 다 남기고, 사용자에게 묻는다.
- **결과 보고는 한국어로 한다.**
  - 테스트(무엇을 몇 번 돌렸나), 도구 응답(Core가 무엇을 거절했나), 사용자 화면(뷰어)을 나눠 적는다.
  - 뷰어 HTML은 사용자에게 바로 보낸다.

## 8. 함께 일하는 방식

- **쓰는 자리를 나눈다.**
  - Claude는 `runs/*-claude-*`, Codex는 `runs/*-codex-*`에만 쓴다.
  - 남의 실행 폴더는 읽기만 한다.
  - `datasets/`·`prompts/`·채점 스크립트를 바꾸면 사용자에게 알리고, 같은 커밋에 변경 기록을 남긴다.
- **브랜치.** 실험 파일은 제품 변경과 같은 브랜치에 커밋해도 된다. 다만 커밋을 나눠, 제품 커밋에 실행 출력이 섞이지 않게 한다.
- **돈이 드는 실행은 먼저 묻는다.** 유료 API, 벤치마크 dispatch, 크레딧을 쓰는 실행은 사용자 승인 뒤에만 한다. 로컬 앱 사용량은 실행 기록에 적는다.
- **결과 공유.** 실행이 끝나면 `run.json`과 `results.json`을 커밋하고, 상대가 같은 `analyses/`에서 비교표를 만든다.

## 9. 각자 설계한 실험 받기

Claude와 Codex는 각자 실험을 설계할 수 있다. 지금 모의 장면은 Claude가 설계했고, Codex도 독자 실험을 설계하고 있다. 설계한 쪽이 다르더라도 같은 틀에 넣어 서로 돌리고 비교할 수 있게 한다.

### 설계서 (`datasets/<dataset>/DESIGN.md`)

실행 전에 쓰고 커밋한다. 실행 뒤에 고친 내용은 변경 기록에 남긴다.

1. **질문:** 이 실험으로 무엇을 알고 싶은가. 한 문장.
2. **가설과 예측:** 판마다 어떤 결과를 예상하는가. 무엇이 나오면 가설이 틀린 것인가.
3. **종류:** `decision` 또는 `task`(§1).
4. **판:** 무엇과 무엇을 비교하나. 제품 커밋, GIL 사용 여부, 안내 문구 등.
5. **입력:**
   - `decision`이면 장면과 정답(`expect`·`why`).
   - `task`면 과제 설명, 시작 메시지, 초기 파일, 사용자 대역 규칙, 합격 판정.
6. **측정:** 채점 스크립트와 지표. 기존 채점기를 쓰나, 새로 만드나.
7. **규모와 비용:** 반복 수, 예상 시간, 유료 사용 여부.
8. **설계자:** Claude / Codex / 사용자.

### 독립성

- **정답은 상대 결과를 보기 전에 고정한다.** 설계자는 정답과 채점 기준을 커밋한 뒤에야 상대가 같은 주제로 낸 출력을 연다.
- **설계자가 아닌 쪽도 돌린다.** 실험 하나를 설계자의 실행기와 상대 실행기가 모두 돌리면 (설계자 × 실행기) 2×2 표가 생긴다. 설계자에게 유리한 장면이 섞였는지 여기서 드러난다.
- **장면을 서로 섞지 않는다.** Claude의 `selfmock`과 Codex의 데이터셋은 각각 둔다. 합치고 싶으면 새 데이터셋 버전으로 만들고, 그 사실을 변경 기록에 남긴다.

### 교차 검토

1. 설계자가 `DESIGN.md`와 데이터셋을 커밋한다.
2. 상대는 실행 전에 설계를 읽고 다음 세 가지를 확인한다. 의견은 `datasets/<dataset>/REVIEW-<검토자>.md`에 남긴다.
   - 정답이 모호한 장면이 없나. 예: 모의 장면 I@1은 정답이 모호해 다시 설계했다.
   - 프롬프트에 정답이 새지 않나.
   - 채점 기준이 정답과 맞나.
3. 정답을 고칠지는 사용자가 정한다(§3).
4. 양쪽이 돌린 뒤 `analyses/`에 함께 비교표를 만든다. 판독이 다르면 둘 다 남긴다(§7).

### 지금 상황 (2026-12-15)

| 실험 | 설계 | 종류 | 상태 |
|---|---|---|---|
| `selfmock@2` (모의 장면 A–L) | Claude | decision | Claude Haiku·Codex 루나 실행 완료. 비교와 판독은 `analyses/selfmock@2-20261215/` |
| `selfmock@3` (같은 장면·프롬프트, 정답표를 판단·조작·정리로 나눔) | Claude | decision | 기존 출력을 다시 채점함(`analyses/selfmock@3-20261215/`). Codex 검토 전. 루나의 `oldp`·`new3` 실행 없음 |
| `selfreplay@1` (실제 기록 18곳) | Claude | decision | Claude Sonnet 실행 완료. Codex 실행 없음 |
| 딸기 온실 | Codex | task | GIL 미사용 1–3차 진행 중. 설계서·데이터셋 등록 전 |
| Codex 독자 실험 | Codex | 미정 | 설계 중 |

## 10. 다음 순서

1. **이 규약 검토.** 사용자와 Codex가 읽고 고칠 점을 적는다(§11의 질문 포함).
2. **첫 공동 시험.** 모의 장면 12개(`selfmock@2`) × 판 3개(old/new/new2) × 3번을 Codex가 루나로 돌린다.
   - 프롬프트: `experiments/self-replay/mock/cases/<장면>.<판>.prompt.md` (지문 `255b55a5dbe4`)
   - 출력: `experiments/runs/<run-id>/outputs/`
   - 채점: 위 §2의 두 명령
   - 같은 장면을 Haiku로 돌린 결과(`runs/20261215-claude-haiku-selfmock@2-new2b`)와 나란히 비교한다. 비교는 `analyses/selfmock@2-20261215/`에 있다.
   - **다음 실행 후보(2026-12-15 추가).** 판 두 개를 더했다. `new3`은 지금 제품 문구(예시 id를 자리표시로 바꿈)이고, `oldp`는 old에서 예시 id만 자리표시로 바꾼 진단용 판이다. Haiku는 `new3`을 돌렸다(36/36, `runs/20261215-claude-haiku-selfmock@2-new3`). 루나로 `oldp`와 `new3`을 돌리면 "old에서 루나가 영수증 예시 id를 베꼈다"는 판독이 맞는지 볼 수 있다: 맞다면 `oldp`에서 `promote memory:M3 by this`가 사라져야 한다.
3. **폴더 옮기기.** `self-replay/`·`mock/`을 §2 구조로 옮긴다.
   - 데이터셋: `selfreplay@1`, `selfmock@2`
   - 프롬프트: 커밋에서 생성하도록 고친다.
   - 옛 출력: `runs/` 아래로 옮기되 내용은 바꾸지 않는다.
4. **Core 검사기.** 채점기의 거절 판정을 `gil` 바이너리 호출로 바꾼다.
5. **Codex 실험 등록.** 딸기 온실과 Codex 독자 실험을 §9의 설계서와 함께 `datasets/` 아래에 등록한다. Claude가 설계를 검토하고, 자기 서브에이전트로도 돌린다.

## 11. 확인이 필요한 것

1. **루나의 정확한 정체.** Codex 기록에서 루나 스레드의 모델은 `gpt-6.3-astra`(effort medium)로 보인다. 실행 기록에 적을 정확한 모델 id와 effort는 무엇인가?
2. **딸기 온실 과제.**
   - 과제 설명, 시작 메시지("시작"), 사용자 대역 규칙, 합격 판정이 어디에 있나?
   - 저장소에 넣어도 되나? 개인·회사 자료가 섞여 있으면 데이터셋에는 가린 판만 둔다.
3. ~~Codex 실행 방식~~ → 서브에이전트로 정했다(사용자, 2026-12-15). Codex 서브에이전트가 부모 문맥을 물려받지 않게 할 수 있는지 확인한다.
4. **반복 수.** 판단 재연 3번, 과제 수행 몇 번?
5. **분석 담당.** 비교표와 판독을 누가 먼저 쓰나? 제안: 실행한 쪽이 점수를 내고, 상대가 판독을 검토한다.
6. **Codex 독자 실험.** 질문과 종류는 무엇인가? 기존 채점기로 채점할 수 있나, 새 채점기가 필요한가?
