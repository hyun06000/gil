```yaml
new:
  - {kind: memory, form: claim, text: 'ordered_at 값에는 시간대 표시가 없고, 사용자 확인으로 한국 시간(KST)이다', source: {relation: participant:U1, said_in: step:C7/S2}}
  - {kind: memory, form: when, when: '날짜 시각 값에 시간대 표시가 없을 때', text: '데이터 출처의 시간대(여기서는 Asia/Seoul)로 해석하고, UTC로 고정하지 않는다', source: {reflected_in: this}}
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: 기억 M2(UTC 고정)는 이번 Verify에서 9시간 어긋나 틀린 것으로 확인됐으므로 이 Outcome에서 demote하고, 같은 교훈을 situation 규칙으로 새로 남겼다. M1, M3, M4는 이번 결과가 시험하지 않았으므로 건드리지 않았다.
