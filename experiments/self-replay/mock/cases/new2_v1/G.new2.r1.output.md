```yaml
new: [{kind: memory, form: rule, text: '검사가 실제로 잡는지는 일부러 틀린 입력으로 먼저 확인한다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: 이번 Outcome의 결과(일부러 하루치를 지운 파일에서 30행이 나와 빠진 날짜를 잡은 행 수 검사)가 장기 규칙 memory:M5(다시 읽어 행 수를 기대한 날짜 수와 대조)를 시험해 확인했으므로 confirm으로 적고, 검사를 틀린 입력으로 먼저 확인하는 교훈은 과제를 넘어 쓰일 수 있어 단기 규칙으로 남긴다. M1, M6, M3 등은 이번 결과가 시험하지 않았으므로 적지 않는다.
