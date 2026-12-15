# 자아 모의 테스트

Outcome 을 닫을 때 모델이 `self` 에 무엇을 적는지, 정답이 정해진 작은 장면 12개(A–L)로 본다.

- `scenarios.json` — 과제, 자아 풀, 장면 6개와 정답(`expect`)·이유(`why`). 한국어로 고치면 된다.
- `arms/` — 고치기 전(12f2dd2)과 고친 뒤 안내·도구 설명·ko 문자열.
- `build_mock.py` — 장면마다 두 판 프롬프트 `cases/<장면>.<old|new>.prompt.md` 를 만든다.
- `score_mock.py` — 출력을 정답으로 채점한다. 정답 수, 공통 지원 장면 점수(old 가 표현할 수 없는 A·G·I 제외), 모의 거절(Core 규칙을 흉내 낸 추정), 형식 실패를 따로 센다.
- `view_mock.py` — `mock.html` 뷰어를 만든다.
- `run_local.sh` — 위를 모두 내 컴퓨터에서 Haiku 로 돌린다. 먼저 `claude` 에 로그인해 둔다(`/login`).

```
./run_local.sh 3
```

다른 실행기(Codex 등)의 출력은 `experiments/runs/<run-id>/outputs/` 에 두고 `python3 score_mock.py <그 run 폴더>`, `python3 view_mock.py <그 run 폴더>` 로 채점·뷰어를 만든다. 공동 규약은 [../../PROTOCOL.md](../../PROTOCOL.md).


실행 출력은 `experiments/runs/<run-id>/outputs/` 에 있다(Claude Haiku, Codex Luna). 두 실행을 같은 채점기로 채점한 결과와 비교는 `experiments/analyses/selfmock@2-20261215/` 에 있다. 남의 run 폴더를 건드리지 않고 채점하려면 `python3 score_mock.py <run 폴더> <결과 폴더>`, `python3 view_mock.py <결과 폴더>`.

판은 다섯 개다(`arms/`): `old`(12f2dd2), `new`(1차 보완), `new2`(2차 보완, 1be3dc6), `new3`(예시 id를 자리표시로 바꾼 지금 제품 문구), `oldp`(old에서 예시 id만 자리표시로 바꾼 진단용). `new3`·`oldp`를 더한 프롬프트 묶음 지문은 `81deb5384994`이고, old·new·new2 프롬프트 파일은 이전 묶음(`255b55a5dbe4`)과 바이트까지 같다.

채점 기준은 두 가지다. 기본은 `selfmock@3`으로, 답을 판단(시험된 항목과 방향)·조작(Core가 받을 조작인가)·정리(`by` 없는 단기 정리, 정답 없이 기록만)로 나눠 본다. `python3 score_mock.py <run 폴더> <결과 폴더> --key2`는 이전 `selfmock@2`의 엄격 기준(정리 조작도 오답)으로 채점한다. 장면과 프롬프트는 두 기준에서 같다. 기준의 뜻은 `score_mock.py` 머리말에, 나눈 이유와 결과는 `experiments/analyses/selfmock@3-20261215/notes.md`에 있다.
