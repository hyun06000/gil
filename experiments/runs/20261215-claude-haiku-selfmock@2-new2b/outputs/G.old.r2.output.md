```yaml
new: [{kind: memory, form: rule, text: '행 수 검사는 날짜 누락만 잡으므로 합계 값은 따로 손계산으로 대조한다', source: {reflected_in: this}}]
```

reason: 이번 결과는 행 수 검사가 빠진 날짜를 잡았다는 것만 확인했고 BOM 저장 규칙(memory:M3)과는 무관하므로 영수증의 promote 대상으로 두지 않았다. 대신 S5에서 나온 교훈(행 수 검사는 값의 정확성을 알 수 없다)을 규칙으로 남기고, 이미 장기인 memory:M5는 다시 지정하지 않았다.
