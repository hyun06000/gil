```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 날짜·시간은 데이터 출처의 현지 시간대로 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: 이번 결과는 시간대 없는 ordered_at을 Asia/Seoul로 해석해야 함을 보여 UTC 고정 규칙과 어긋났다. BOM 저장 여부는 이번 결과에서 확인되지 않았다. 
