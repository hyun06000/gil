```yaml
new: [{kind: memory, form: rule, text: '검사가 실제로 실패하는지 일부러 깨진 입력으로 먼저 확인한다', source: {reflected_in: this}}]
```

reason: 이번 결과는 M5(행 수 대조)를 뒷받침하지만 M5는 이미 장기 기억이라 따로 승격하지 않았고, 검사가 실제로 실패하는지 일부러 깨진 입력으로 확인한다는 교훈을 새 규칙으로 남겼다. 어긋난 규칙은 없어 demote나 revise는 적지 않았고, M3는 BOM을 확인하지 않았으므로 확인된 규칙으로 올리지 않았다.
