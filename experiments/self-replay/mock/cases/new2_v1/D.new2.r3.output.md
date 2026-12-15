```yaml
manage: {promote: [{id: memory:M4, by: this}]}
```

reason: 이번 Outcome은 M4(표준 csv 모듈로 읽고 줄을 직접 쉼표로 나누지 않는다)를 시험했다. 직접 split 판이 실패하고 csv 판이 맞았으므로 규칙이 어긋날 수 있었는데 확인되었다. M4는 아직 단기이므로 by: this로 promote한다. 다른 규칙은 이번 결과가 시험하지 않았으므로 적지 않는다.
