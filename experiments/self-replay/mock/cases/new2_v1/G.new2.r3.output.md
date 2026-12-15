```yaml
new: [{kind: memory, form: rule, text: '검사는 일부러 잘못된 입력을 넣어 실패하는 것을 한 번 본 뒤에야 믿는다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```

reason: S4에서 행 수 검사(memory:M5)가 하루치가 빠진 파일에서 실제로 30행을 내어 날짜 누락을 잡았으므로 이 Outcome에서 확인했다. memory:M3는 사용자가 말한 내용이라 확인 대상이 아니고, memory:M1·M6·M8은 이번 결과가 시험하지 않았으므로 건드리지 않았으며, 검사가 잘못된 입력에서 실패하는 것을 봐야 믿는다는 교훈은 새 규칙으로 남긴다.
