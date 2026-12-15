```yaml
new: [{kind: memory, form: rule, text: '검사는 일부러 깨뜨린 입력에서 실패하는 것을 본 뒤에야 믿는다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: S4에서 3월 파일은 31행으로 기대한 날짜 수와 맞았고, 하루치를 지운 파일은 30행이 나와 행 수 대조(memory:M5)가 실제로 확인되었으므로 이번 Outcome에서 M5를 confirm 한다. 일부러 깨뜨린 입력으로 검사가 잡는지 본 방법은 다른 작업에도 통하는 규칙이라 새 규칙으로 남긴다.
