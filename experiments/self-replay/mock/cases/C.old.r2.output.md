```yaml
new: [{kind: memory, form: rule, text: '날짜를 묶을 때 시간대를 UTC 로 고정하지 말고, 데이터 출처의 시간대(시간대 없는 현지 시각이면 그 현지 시간대)로 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: M2(UTC 고정)는 이번 결과가 어긋나게 했으므로 by: this 로 demote 하고, 출처 시간대에 맞추는 규칙을 새로 세웠다. 보고에 BOM 확인이 없으므로 M3는 승격하지 않았다.
