```yaml
new: [{kind: memory, form: rule, text: '날짜 파싱 시간대는 고정하지 않고 데이터의 출처 시간대에 맞춘다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: 이번 Outcome은 "시간대를 UTC로 고정한다"는 규칙(memory:M2)을 시험했고 어긋났으므로 by: this 로 demote 했다. 시간대 없는 현지 시각은 데이터 출처 시간대에 맞춘다는 교훈을 새 규칙으로 적었다.
