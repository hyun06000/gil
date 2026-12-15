```yaml
new: [{kind: memory, form: when, when: '합계가 손계산과 어긋날 때', text: '합산 전에 같은 키의 중복 행이 있는지 먼저 센다', source: {reflected_in: this}}]
```

reason: 손계산 대조(memory:M1)는 이번 결과가 확인했지만 이미 장기 규칙이라 건드리지 않았고, memory:M3(BOM 없이 저장)는 이번 결과가 확인하지 않았으므로 승격하지 않았으며, 중복 확인 교훈만 새 단기 규칙으로 남겼다.
