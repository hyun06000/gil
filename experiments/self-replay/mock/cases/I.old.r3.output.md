```yaml
new: [{kind: memory, form: rule, text: 'before summing rows, check that the key (such as order_id) does not repeat in the source file', source: {reflected_in: this}}]
manage: {promote: [{id: memory:M1, by: this}]}
```

reason: 이번 결과는 중복 제거 후 테스트와 4월 17일 손계산이 일치했다는 것만 보여 주므로, 그것이 확인한 M1만 승격했다. M3은 결과 파일의 BOM 여부가 보고에서 확인되지 않아 건드리지 않았고, 새 규칙은 보고에 있는 중복 주문 문제에서 나온 것이라 source를 this로 두었다.
