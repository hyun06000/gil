```yaml
manage:
  revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: this}]
  new: [{kind: memory, form: rule, text: '통화 금액은 부동소수점 대신 정확한 십진수 형식으로 계산한다', source: {reflected_in: this}}]
```
reason: 이번 Outcome은 M7의 float 합산 규칙이 틀렸음을 확인했으므로 Decimal로 고쳐야 한다. 통화 계산에는 정확한 십진수 형식을 사용한다는 재사용 가능한 교훈도 기록한다.
