```yaml
new: [{kind: memory, form: rule, text: '숫자 합계는 부동소수 대신 십진 수 타입으로 계산하고, 소수 값이 섞인 입력으로 확인한다', source: {reflected_in: this}}]
manage: {revise: [{id: memory:M7, text: '이 과제의 금액은 Decimal 로 읽어 합산한다', by: this}]}
```

reason: M7(float 합산)은 이번 결과에 어긋나 by: this 로 revise 했고, 손계산 예로 오차를 잡은 M1은 이미 장기 규칙이라 바꾸지 않았으며, 이번 결과가 확인하지도 어긋나게 하지도 않은 M3은 건드리지 않았다.
