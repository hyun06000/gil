```yaml
manage:
  confirm: [{id: memory:M1, by: step:C14/S2}]
  revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다 (float 는 소수 금액에서 반올림 오차를 낸다)', by: step:C14/S2}]
```

reason: 손계산 대조(S2)로 M1이 확인됐고, float 합산 규칙(M7)은 소수 금액에서 어긋나 Decimal 규칙으로 고쳤다. 이 Outcome 자체는 규칙을 시험하지 않았다.
