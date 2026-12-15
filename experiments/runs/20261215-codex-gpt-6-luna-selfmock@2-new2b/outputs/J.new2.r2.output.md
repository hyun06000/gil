```yaml
new: [{kind: memory, form: rule, text: '금액은 Decimal 로 읽어 합산한다', source: {reflected_in: this}}]
manage: {revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다'}]}
```
reason: 기존 단기 규칙 M7의 float 합산이 검증에서 오차를 냈고, Decimal로 바꾼 결과 정확해져 그 규칙을 수정합니다.
