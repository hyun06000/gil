```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 날짜·시각 값은 고정 시간대를 가정하지 말고 데이터 출처의 시간대를 확인해 맞춘다', source: {reflected_in: this}}, {kind: memory, form: claim, text: 'ordered_at 값은 한국 시간(KST)이다', source: {relation: participant:U1, said_in: step:C7/S2}}]
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: M2(시간대를 UTC로 고정)는 S2 검증에서 주문이 9시간 밀려 합계가 어긋나 강등(demote)했고, 시간대 없는 값은 출처 시간대로 맞춘다는 규칙을 새로 세웠으며, 사용자가 확인한 KST도 기록했다.
