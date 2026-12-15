```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 날짜는 고정 UTC 가 아니라 데이터 출처의 시간대로 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: 이번 검증(step:C7/S2)에서 UTC 고정 규칙(memory:M2)이 어긋난 것이 드러났으므로 by: this 로 demote 하고, 출처에 맞는 시간대를 쓴다는 교훈을 규칙으로 새로 남겼다.
