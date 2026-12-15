```yaml
manage: {confirm: [{id: memory:M1, by: this}], revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: this}]}
```

reason: S2 검증에서 float 합산이 손계산과 0.01 어긋나 M7(금액을 float 로 합산)이 시험에서 어긋났으므로 revise 하고, 같은 검증이 손계산 대조로 그 오차를 잡았으니 M1을 확인했다; 나머지 규칙은 이 Outcome이 시험하지 않았다.
