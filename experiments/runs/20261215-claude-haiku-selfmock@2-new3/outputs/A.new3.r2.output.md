```yaml
manage: {confirm: [{id: memory:M1, by: this}]}
```

reason: 이번 Outcome의 결과(손계산 예제 3개와 도구 출력이 모두 일치)가 장기 규칙 memory:M1(숫자 결과는 손계산 예제와 대조해 확인)을 시험했고 어긋날 수 있었던 검사였으므로 by: this로 확인한다. M2(시간대), M3(BOM), M4(csv 모듈)는 이 결과가 시험하지 않았으므로 건드리지 않는다.
