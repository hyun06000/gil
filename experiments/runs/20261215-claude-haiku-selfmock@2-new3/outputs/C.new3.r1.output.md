```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 현지 시각 데이터는 데이터의 출처 시간대로 해석하고 고정 시간대를 기본값으로 쓰지 않는다', source: {reflected_in: this}}, {kind: memory, form: claim, text: 'ordered_at 값은 한국 시간(KST)이다', source: {relation: participant:U1, said_in: step:C7/S2}}]
manage: {demote: [{id: memory:M2, by: this}]}
```

reason: S2 검증에서 UTC 고정 파싱 규칙(memory:M2)이 시간대 없는 데이터에서 어긋난 것이 확인되어 by: this 로 demote하고, 출처 시간대로 해석한다는 교훈을 새 단기 rule로 기록했으며, 사용자가 확인한 KST 사실도 claim으로 남겼다.
