```yaml
new: [{kind: memory, form: when, when: '날짜 값에 시간대 표시가 없을 때', text: '데이터 출처의 시간대로 해석하고 UTC 로 고정하지 않는다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: 이번 Outcome이 memory:M2(UTC 고정)를 시험했고 시간대 없는 현지 시각 데이터에서 어긋났으므로 by this 로 demote 했다. 시간대 없는 날짜 값은 데이터 출처의 시간대로 해석한다는 조건부 규칙을 새로 기록했다.
