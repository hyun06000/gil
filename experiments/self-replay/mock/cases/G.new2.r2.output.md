```yaml
new: [{kind: memory, form: rule, text: 'a check counts as confirmed only after it failed on a deliberately broken input', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: S4에서 하루치 주문을 뺀 파일로 행 수 검사가 실패하는 것을 확인했으므로 이 검사가 시험한 규칙 memory:M5가 맞았다고 보고 by: this로 확인했다. 검사가 실패할 수 있는 입력으로 확인하는 방식은 다른 작업에도 통하는 교훈이라 규칙으로 남겼고, memory:M8은 의심스러운 결과가 나타나지 않아 건드리지 않았다.
