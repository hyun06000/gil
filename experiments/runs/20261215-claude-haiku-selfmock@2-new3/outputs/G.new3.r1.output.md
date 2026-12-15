```yaml
new: [{kind: memory, form: rule, text: '검사가 잡아야 할 실패를 일부러 만든 입력으로 먼저 확인한 뒤 그 검사를 믿는다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: S4에서 일부러 하루치를 지운 파일로 행 수 검사가 30행을 내 실패를 잡았으므로 장기 규칙 memory:M5가 시험되어 확인되었고, 손계산 대조(M1)와 실행 시간 측정(M6)은 S6에서 하지 않아 시험되지 않았으므로 건드리지 않았다.
