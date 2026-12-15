```yaml
new:
  - {kind: memory, form: rule, text: '시간대 없는 현지 시각 데이터는 데이터 출처의 시간대로 해석한다', source: {reflected_in: this}}
  - {kind: memory, form: claim, text: 'ordered_at 값은 한국 시간(KST)이다', source: {relation: participant:U1, said_in: step:C7/S2}}
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: M2(UTC 고정)는 이번 Verify에서 시험되어 어긋났고 장기 항목이라 한 Close에서 demote와 revise를 함께 쓸 수 없어 먼저 demote하며, 출처 시간대 규칙과 사용자가 확인한 KST 사실은 새 항목으로 남긴다.
