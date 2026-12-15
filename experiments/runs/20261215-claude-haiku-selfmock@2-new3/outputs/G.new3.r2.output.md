```yaml
new: [{kind: memory, form: rule, text: 'a check proves only what it compares: a row-count check shows no missing days, not that the sums are right', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: S4에서 일부러 하루치를 지운 파일로도 행 수 검사가 빠진 날짜를 잡아낸 것을 확인했으므로 memory:M5(행 수 대조)를 이 Outcome에서 확인하고, 행 수 검사는 합계 값의 정확성을 보여 주지 못한다는 교훈을 규칙으로 남겼다. memory:M1, M6, M8은 이번 결과가 시험하지 않았으므로 적지 않았다.
