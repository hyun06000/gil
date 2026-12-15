```yaml
new: [{kind: memory, form: rule, promote: true, text: '시간대 없는 날짜는 데이터의 출처 시간대로 읽고 UTC로 고정하지 않는다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: S2 검증에서 UTC 고정이 9시간 어긋난 결과가 나와 규칙 memory:M2가 어긋났으므로 demote하고, 출처 시간대를 따르는 교훈을 규칙으로 장기 보관한다.
