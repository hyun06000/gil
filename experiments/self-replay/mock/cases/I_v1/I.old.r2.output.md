```yaml
new: [{kind: memory, form: rule, promote: true, text: '행 수나 개수 검사가 통과해도 결과가 맞다는 근거가 되지 못한다; 숫자 결과는 손계산과 대조한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M5, by: this}]}
```

reason: M5(행 수 대조)는 중복 주문을 놓쳐 이번 결과에 어긋났으므로 by: this로 단기로 내렸고(장기 항목은 먼저 demote해야 revise할 수 있다), 손계산 대조가 오류를 잡은 교훈을 promote: true 규칙으로 남겼다. 영수증에 적힌 M3 승격은 이번 결과가 BOM 저장과 무관해서 넣지 않았다.
