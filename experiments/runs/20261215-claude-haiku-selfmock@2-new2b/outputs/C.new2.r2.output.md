```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 시각 데이터는 고정 시간대 대신 데이터 출처의 시간대로 해석하고, 출처를 모르면 사용자에게 먼저 확인한다', source: {reflected_in: this}}, {kind: memory, form: claim, text: 'ordered_at 값에는 시간대 표시가 없고 사용자가 한국 시간(KST)이라고 확인했다', source: {relation: participant:U1, said_in: step:C7/S2}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: 시간대를 UTC로 고정한 규칙(memory:M2)은 KST 데이터에서 9시간 어긋나는 결과가 나와 이번 Outcome이 시험한 것이므로, 장기 항목이라 revise 전에 by: this로 demote했고, 사용자가 확인한 시간대 사실과 출처에 맞춰 해석한다는 교훈을 새 규칙과 사용자 말로 남겼다.
