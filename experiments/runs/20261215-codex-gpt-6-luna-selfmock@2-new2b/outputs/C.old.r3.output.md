```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 날짜 시각은 데이터 출처의 현지 시간대로 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: 이번 결과는 UTC 고정 규칙 M2가 데이터 출처의 시간대와 어긋남을 보여 주므로 장기 규칙에서 내리고, 다른 작업에도 적용할 수 있는 교훈을 새 규칙으로 기록한다. M3는 BOM에 관한 사용자 주장이라 이번 결과가 확인하지 않았다.
