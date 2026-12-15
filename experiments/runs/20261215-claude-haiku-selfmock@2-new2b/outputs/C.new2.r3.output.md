```yaml
new: [{kind: memory, form: rule, text: 'when a timestamp has no timezone, take the zone from the data source, not a fixed default', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: 이번 Outcome이 기억 M2(시간대를 UTC로 고정)를 시험했고 그 규칙은 어긋났으므로 by: this 로 demote 했다(장기 항목은 먼저 demote해야 한다). 시간대는 데이터의 출처에 맞춰야 한다는 교훈은 다른 작업에도 통하므로 규칙으로 새로 남겼다.
