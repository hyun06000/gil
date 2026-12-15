```yaml
manage: {promote: [{id: memory:M4, by: this}]}
```

reason: 이번 Outcome(step:C8/S3)은 단기 규칙 memory:M4(CSV는 표준 csv 모듈로 읽고 줄을 직접 쉼표로 나누지 않는다)를 시험했고, csv 모듈 판은 4줄 모두 맞고 직접 split 판은 모두 틀려 규칙이 성립했으므로 by: this를 달아 memory:M4를 장기로 승격한다.
