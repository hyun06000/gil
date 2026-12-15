```yaml
manage: {promote: [{id: memory:M4, by: this}]}
```

reason: 이번 Outcome은 규칙 memory:M4(CSV를 표준 csv 모듈로 읽고 줄을 직접 쉼표로 나누지 않는다)를 시험했다. 직접 split 판은 실패하고 csv 판은 통과하는 검증이어서 규칙이 어긋날 수 있었는데 맞았으므로, 단기인 M4를 by: this로 promote한다. M1·M2·M3는 이 결과가 시험하지 않았으므로 건드리지 않는다.
