```yaml
manage: {revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: this}]}
```

reason: 이번 결과(Decimal 합산)는 short-term 규칙 memory:M7(금액을 float 로 합산한다)과 어긋나므로 by: this 로 revise 했다. memory:M1(손계산 예제와 대조)은 이번 결과가 확인했지만 이미 장기 항목이라 따로 적지 않았고, memory:M3은 이번 결과와 무관해 건드리지 않았다.
