```yaml
new: [{kind: memory, form: rule, text: '시간대는 데이터 출처에 맞춰 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: Outcome에서 UTC 고정 규칙이 현지 시각 데이터에 맞지 않음이 확인되어 장기 규칙 M2를 강등한다. 분석에서 얻은 일반화 가능한 교훈은 새 규칙으로 기록한다.
