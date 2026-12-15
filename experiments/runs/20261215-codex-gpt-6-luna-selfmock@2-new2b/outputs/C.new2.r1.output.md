```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 날짜 시각은 데이터 출처의 현지 시간대에 맞춰 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: 이번 결과는 UTC 고정 규칙이 틀렸음을 보여 주므로 M2를 강등하고, 데이터 출처에 시간대를 맞추라는 일반 교훈을 기록한다. 다른 규칙은 이 Outcome에서 시험되지 않았다.
