```yaml
new: [{kind: memory, form: rule, text: 'For short-running command-line tools, avoid heavy libraries when their startup cost outweighs their computation time', source: {reflected_in: this}}]
```
reason: 이번 실패 결과는 pandas의 시작 비용 때문에 전체 실행 시간이 요구를 넘는다는 점을 보여 주었으므로, 다른 작업에도 적용될 교훈을 단기 규칙으로 기록한다. CSV 모듈의 성능 자체는 이 보고에서 검증되지 않았고 기존 규칙이나 주장도 시험되지 않았다.
