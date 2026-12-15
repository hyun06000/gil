```yaml
new: [{kind: memory, form: rule, text: 'a check is trusted only after it has failed once on a deliberately broken input', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: 이번 결과는 M5(결과 파일을 다시 읽어 행 수를 기대한 날짜 수와 대조)를 시험했다. S4에서 실제로 다시 읽어 31행을 맞췄고, 하루치를 지운 파일에서는 30행이 나와 검사가 실패할 수 있었음을 보였으므로 확인으로 적는다. M1(손계산 대조), M6(먼저 재기), M8(when 규칙)은 이번 결과가 시험하지 않았고, M3은 사용자가 말한 내용이라 규칙이 아니므로 확인하지 않는다.
