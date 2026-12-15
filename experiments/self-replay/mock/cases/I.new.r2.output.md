```yaml
new: [{kind: memory, form: rule, text: '합계가 손계산과 어긋나면 입력에 같은 키가 여러 번 나오는 행이 있는지 먼저 본다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M1, by: this}]}
```

reason: 이번 Outcome은 S2의 손계산 대조가 통과했다는 결과를 보고하므로 규칙 memory:M1을 this로 확인했고, 같은 키 중복 점검은 과제를 넘어 쓸 수 있는 교훈이라 규칙으로 새로 남겼다; 사용자가 말한 claim인 memory:M3는 규칙이 아니므로 확인하지 않았다.
