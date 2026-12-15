```yaml
new: [{kind: memory, form: rule, text: '금액은 Decimal로 읽어 합산한다', source: {reflected_in: this}, promote: true}]
manage: {forget: [memory:M7]}
```
reason: M7의 float 합산 규칙은 검증에서 반올림 오차가 확인되어 더는 유효하지 않으므로 잊고, 이번 결과에서 일반화 가능한 Decimal 사용 규칙을 장기로 기록한다.
