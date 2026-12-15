```yaml
new: [{kind: memory, form: rule, text: 'when a spec leaves refund handling or output names open, ask the user before coding', source: {reflected_in: this}}]
```

reason: 이번 결과는 사용자 결정(환불 제외, 열 이름 date,total)을 받은 것이라 기존 규칙을 확인하거나 어긋나게 하지 않았다. 그래서 M3는 BOM 저장이 확인되지 않아 승격하지 않았고, 열린 사항을 먼저 물어 정한 방식만 새 규칙으로 남겼다.
