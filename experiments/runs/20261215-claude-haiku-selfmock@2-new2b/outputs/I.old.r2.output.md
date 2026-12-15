```yaml
new: [{kind: memory, form: when, when: '손계산과 도구 합계가 다를 때', text: '원본에 같은 키가 여러 번 나오는지 먼저 센다', source: {reflected_in: this}}]
```

reason: 이번 결과는 기존 장기 규칙 memory:M1(손계산 대조)을 확인했지만 이미 장기이고 step:C2/S5에서 확인된 항목이라 다시 승격하지 않았고, memory:M3(BOM)은 이번 보고가 다루지 않아 승격하지 않았으며, 어긋난 규칙은 없어 demote나 revise는 넣지 않았다.
