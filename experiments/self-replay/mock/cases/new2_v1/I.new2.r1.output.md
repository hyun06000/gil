```yaml
new: [{kind: memory, form: rule, text: '합계가 손계산과 어긋나면 입력에 같은 키의 중복 행이 있는지 먼저 본다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M1, by: step:C13/S2}]}
```

reason: step:C13/S2 Verify가 M1(손으로 계산한 작은 예제와 대조)을 실제로 시험했고 고치기 전 45,000원 차이가 있었던 만큼 결과가 규칙을 뒤집을 수 있었는데 1,284,000원으로 일치해 장기 규칙 M1을 확인했다; 중복 주문을 찾은 교훈은 다른 작업에도 통하므로 새 단기 규칙으로 남기고, M3·M5·M8은 이번 결과가 시험하지 않아 건드리지 않았다.
