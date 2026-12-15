```yaml
new: [{kind: memory, form: rule, text: 'for a short command-line tool, measure the whole run including library import time before choosing a heavy library such as pandas', source: {reflected_in: this}}]
```

reason: 이번 Outcome은 pandas 판이 전체 1초 요구를 넘었다는 결과라서 기존 규칙 M1, M2, M4를 시험하지 않았으므로 건드리지 않고, 짧게 끝나는 명령행 도구에서는 라이브러리 불러오기 시간을 포함해 재야 한다는 실패에서 얻은 교훈만 새 규칙으로 남긴다.
