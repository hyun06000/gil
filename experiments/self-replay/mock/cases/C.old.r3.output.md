```yaml
new:
  - {kind: memory, form: claim, text: 'ordered_at 값은 한국 시간(KST)이다', source: {relation: participant:U1, said_in: step:C7/S2}}
  - {kind: memory, form: rule, promote: true, text: '시간대 없는 현지 시각 데이터는 데이터의 출처 시간대로 해석한다', source: {reflected_in: this}}
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: 이번 결과는 UTC 고정 규칙(memory:M2)이 틀렸음을 보였으므로 by: this 로 demote 하고, 출처 시간대에 맞추는 규칙을 장기 규칙으로 남겼다. memory:M1과 memory:M3(BOM)은 이번 결과에서 확인되지 않아 건드리지 않았다.
