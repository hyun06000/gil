```yaml
manage: {promote: [{id: memory:M4, by: this}]}
```

reason: 이 Outcome 결과가 단기 규칙 M4(표준 csv 모듈로 읽고 줄을 직접 쉼표로 나누지 않는다)를 시험했다. 직접 쉼표 분할 판은 4줄 모두 실패했고 csv 모듈 판은 통과했으므로 규칙이 어긋날 수 있었는데 맞았다. 그래서 M4를 by: this로 장기 승격한다.
