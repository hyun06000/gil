```yaml
new: [{kind: memory, form: rule, text: 'a timestamp with no timezone takes the timezone of its data source, confirmed with the user, and is not fixed to UTC', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: 이 Outcome의 결과(시간대 없는 ordered_at을 UTC로 고정하면 틀리고 Asia/Seoul로 바꾸자 기대값이 맞았다)가 memory:M2를 시험해 어긋나게 했으므로 by: this로 demote하고, 데이터 출처에 맞춘 시간대 해석을 다른 과제에도 통하는 규칙으로 새로 기록했다. memory:M1, M3, M4는 이 결과가 시험한 것이 없어 건드리지 않았다.
