# 자아 모의 테스트

Outcome 을 닫을 때 모델이 `self` 에 무엇을 적는지, 정답이 정해진 작은 장면 12개(A–L)로 본다.

- `scenarios.json` — 과제, 자아 풀, 장면 6개와 정답(`expect`)·이유(`why`). 한국어로 고치면 된다.
- `arms/` — 고치기 전(12f2dd2)과 고친 뒤 안내·도구 설명·ko 문자열.
- `build_mock.py` — 장면마다 두 판 프롬프트 `cases/<장면>.<old|new>.prompt.md` 를 만든다.
- `score_mock.py` — `cases/*.output.md` 를 Core 규칙과 정답으로 채점해 `mock_results.json` 에 쓴다.
- `view_mock.py` — `mock.html` 뷰어를 만든다.
- `run_local.sh` — 위를 모두 내 컴퓨터에서 Haiku 로 돌린다. 먼저 `claude` 에 로그인해 둔다(`/login`).

```
./run_local.sh 3
```

다른 실행기(Codex 등)의 출력은 `experiments/runs/<run-id>/outputs/` 에 두고 `python3 score_mock.py <그 run 폴더>`, `python3 view_mock.py <그 run 폴더>` 로 채점·뷰어를 만든다. 공동 규약은 [../../PROTOCOL.md](../../PROTOCOL.md).
