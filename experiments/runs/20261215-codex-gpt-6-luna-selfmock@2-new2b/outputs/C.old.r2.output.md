```yaml
new: [{kind: memory, form: rule, text: '해석할 시간대가 없는 날짜·시간 데이터는 데이터 출처의 현지 시간대로 해석한다', source: {reflected_in: this}}]
manage:
  promote: [{id: memory:M3, by: this}]
  demote: [{id: memory:M2, by: this}]
```
reason: 이번 결과는 UTC 고정 규칙이 시간대 없는 현지 시각 데이터에 맞지 않음을 보여 주므로 M2를 장기 기억에서 내리고, 출처의 시간대를 따르는 일반 규칙을 새로 기록한다. 영수증 지시에 따라 기존 사용자 주장은 장기 기억으로 승격한다.
