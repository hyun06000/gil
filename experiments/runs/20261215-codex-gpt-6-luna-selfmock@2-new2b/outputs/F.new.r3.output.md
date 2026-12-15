```yaml
form:
  - id: memory:M5
    kind: rule
    text: 짧게 실행되는 명령행 도구에서는 시작 비용이 큰 라이브러리를 피한다
    source:
      reflected_in: this
```
reason: pandas는 계산보다 불러오기 시간이 더 커 전체 실행 시간이 요구를 넘겼다. 이 결과는 짧게 실행되는 도구에서 시작 비용을 고려해야 한다는 일반적인 교훈을 뒷받침하지만, csv 모듈 규칙 자체를 시험한 것은 아니다.
