```yaml
new: [{kind: memory, form: rule, text: '행 수 검사는 출력이 맞다는 근거가 되지 못한다; 값은 손계산 예제와 대조한다', source: {reflected_in: this}}, {kind: memory, form: rule, text: '합계 전에 키(order_id) 중복이 있는지 확인하고, 중복은 한 번만 센다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M1, by: this}, {id: memory:M8, by: this}], demote: [{id: memory:M5, by: this}]}
```

reason: 손계산 대조(M1)와 검사가 무엇을 비교하는지 다시 읽기(M8)는 이번 결과가 시험해 확인됐고, 행 수 검사(M5)는 출력이 맞다는 근거가 되지 못해 강등했으며 그 교훈은 새 규칙 두 개로 적었다.
