```yaml
manage:
  confirm: [{id: memory:M1, by: step:C14/S2}]
  revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: step:C14/S2}]
```

reason: S2 검증에서 float 합산이 손계산과 0.01 어긋났으므로 단기 규칙 memory:M7은 어긋난 것으로 보아 Decimal 규칙으로 교체하고, 같은 검증에서 손계산 대조가 오류를 잡아냈으므로 장기 규칙 memory:M1을 확인됨으로 기록한다.
