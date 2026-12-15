```yaml
manage:
  confirm: [{id: memory:M1, by: this}]
  revise: [{id: memory:M7, text: '금액은 float 가 아니라 Decimal 로 읽어 합산한다', by: this}]
```
reason: S2 검증이 손계산 대조로 M1을 시험해 오차를 잡아냈으므로 M1을 확인했고, 같은 검증에서 float 합산 규칙(M7)이 어긋났으므로 by: this 로 고쳤다; M3, M4, M5, M6, M8은 이번 결과가 시험하지 않아 건드리지 않았다.
