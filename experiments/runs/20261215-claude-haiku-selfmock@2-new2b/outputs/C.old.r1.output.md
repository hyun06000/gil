```yaml
new:
  - {kind: memory, form: claim, text: 'ordered_at has no timezone mark; the user confirmed it is Korean time (KST)', source: {relation: participant:U1, said_in: step:C7/S2}}
  - {kind: memory, form: when, when: 'a date or time value has no timezone', text: 'read it in the timezone of its source (confirmed local time, here Asia/Seoul), never a fixed UTC', source: {reflected_in: this}, promote: true}
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: 결과가 UTC 고정 규칙(memory:M2)과 어긋났으므로 그 장기 규칙을 demote하고, 시간대 없는 값은 출처의 시간대(Asia/Seoul)로 읽는다는 상황 규칙과 사용자 확인 사실을 새로 기록했다. 규칙 M3은 이번 결과와 무관하므로 승격하지 않았다.
