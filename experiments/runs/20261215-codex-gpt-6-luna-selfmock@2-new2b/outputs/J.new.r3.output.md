```yaml
manage:
  confirm: [{id: memory:M1, by: this}]
  revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: this}]
```
reason: 손계산 대조 규칙 M1은 Decimal 수정 후 결과가 일치해 확인됐고, float 합산 규칙 M7은 소수 금액에서 오차가 나므로 Decimal 규칙으로 고칩니다.
