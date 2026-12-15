```yaml
manage:
  confirm: [{id: memory:M1, by: this}]
  revise: [{id: memory:M7, text: '금액은 float 가 아니라 Decimal 로 읽어 합산한다', by: this}]
```

reason: S2 검증이 손계산과 대조해 float 합산의 0.01 차이를 잡았으므로 memory:M1 은 확인되었고, float 합산 규칙 memory:M7 은 어긋났으니 단기 기억이라 demote 대신 revise 로 고친다.
