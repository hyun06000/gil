```yaml
manage:
  confirm: [{id: memory:M1, by: this}]
  revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: this}]
```

reason: S2 검증에서 float 합산이 손계산과 0.01 어긋났고 Decimal로 바꾸자 일치해서 단기 규칙 memory:M7(금액은 float로 합산)은 반박되어 revise했으며, 손계산 예제와 대조한 memory:M1은 같은 결과로 확인되어 confirm했다.
