```yaml
new: [{kind: memory, form: rule, text: 'a row-count check passing does not prove the totals are right; a hand-computed case with a repeated key is what caught the error', source: {reflected_in: this}}]
manage: {promote: [{id: memory:M1, by: this}, {id: memory:M8, by: this}], demote: [{id: memory:M5, by: this}]}
```

reason: 중복 order_id를 놓친 것은 행 수 검사(memory:M5)였고 손계산 대조(memory:M1)가 오류를 잡았으므로, M1과 M8은 이 결과가 확인한 것으로 승격하고 M5는 어긋난 것으로 강등했으며, 행 수만으로는 출력이 맞다는 근거가 되지 않는다는 규칙을 새로 남겼다.
