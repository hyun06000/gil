```yaml
new: [{kind: memory, form: rule, text: '결과 검사가 실제로 잘못을 잡는지 보려면 일부러 빠뜨린 입력으로 한 번 더 돌려 본다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: S4에서 다시 읽은 행 수 대조가 하루치를 뺀 입력에서 30행을 내며 날짜 누락을 실제로 잡았으므로 장기 기억 memory:M5를 by this로 확인했고, 그 검사 방법은 새 규칙으로 남겼다. 손계산 대조와 실행 시간 측정은 하지 않았으므로 memory:M1과 memory:M6은 시험되지 않아 건드리지 않았다.
