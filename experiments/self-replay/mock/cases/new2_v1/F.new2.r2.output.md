```yaml
new: [{kind: memory, form: rule, text: 'for a short-running command-line tool, measure the import time of a heavy library before adopting it', source: {reflected_in: this}}]
```

reason: 이번 결과는 pandas 판이 1초 요구를 넘었다는 실패였고 기존 규칙 M1~M4 중 어느 것도 이 결과로 시험되지 않았으므로 확인·어긋남 갱신은 적지 않았으며, 짧게 끝나는 명령행 도구에서는 무거운 라이브러리의 불러오기 시간을 먼저 재야 한다는 교훈만 규칙으로 남긴다.
