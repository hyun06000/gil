```yaml
manage: {confirm: [{id: memory:M1, by: this}]}
```

reason: 이번 Outcome의 결과(날짜별 합계가 손계산 예제 3개와 모두 일치)는 장기 규칙 memory:M1(숫자 결과는 손으로 계산한 작은 예제와 대조해 확인한다)을 실제로 시험했고 그대로 성립했으므로 by: this로 confirm했다; M2(시간대)·M3(BOM)·M4(표준 csv 모듈)는 이 결과가 시험하지 않았으므로 건드리지 않았다.
