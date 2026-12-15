```yaml
new: [{kind: memory, form: when, when: '날짜나 시각 값에 시간대 표시가 없을 때', text: '시간대 없는 날짜·시각은 데이터의 출처 시간대(예: Asia/Seoul)로 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: 이번 Outcome에서 memory:M2(UTC 고정)가 시험되어 어긋났으므로 by: this 로 장기에서 단기로 내리고, 시간대 없는 값은 출처 시간대로 해석한다는 조건부 규칙을 새로 남긴다.
