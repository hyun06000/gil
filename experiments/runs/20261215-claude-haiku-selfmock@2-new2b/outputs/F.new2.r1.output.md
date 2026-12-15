```yaml
new: [{kind: memory, form: when, when: 'the tool is a short-running command-line program', text: 'measure library import time, not only compute time, before adopting a heavy library', source: {reflected_in: this}}]
```
reason: 이번 결과는 기존 규칙 M1·M2·M4 중 어느 것도 시험하지 않았으므로 manage는 비웠다. 다만 짧게 끝나는 명령행 도구에서는 라이브러리 불러오기 시간이 계산 시간보다 커서 전체를 1초 밖으로 밀어낼 수 있다는 교훈은 다른 과제에도 통하므로 when 규칙 하나를 형성했다.
