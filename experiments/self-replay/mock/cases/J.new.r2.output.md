```yaml
manage: {confirm: [{id: memory:M1, by: this}], revise: [{id: memory:M7, text: '금액은 float 가 아니라 Decimal 로 읽어 합산한다', by: this}]}
```

reason: 이번 Outcome은 M1(손계산 작은 예제와 대조)을 시험해 맞았으므로 장기 M1을 확인했고, M7(float로 합산)은 소수 금액에서 0.01씩 어긋나 틀린 것으로 드러났으므로 단기 M7을 Decimal 규칙으로 고쳤다.
