```yaml
new: [{kind: memory, form: rule, text: '검사는 비교하는 것만 보여 준다, 보이지 않는 것은 따로 적는다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: 이번 Outcome은 M5(결과 파일을 다시 읽어 행 수를 기대한 날짜 수와 대조)를 실제로 시험해 31행 일치와 하루 누락 시 30행 탐지로 확인되었으므로 confirm으로 기록했고, 행 수 검사는 날짜 누락만 잡고 합계 값은 알 수 없다는 S5의 해석을 새 규칙으로 남겼다. M1과 M6은 손계산 대조와 시간 측정을 이번에 하지 않아 시험되지 않았으므로 건드리지 않았다.
