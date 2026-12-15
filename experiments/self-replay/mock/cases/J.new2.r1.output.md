```yaml
manage: {confirm: [{id: memory:M1, by: this}], revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: this}]}
```
reason: S2 검증에서 손계산과 대조한 결과 float 합산이 0.01 모자란 날이 나와 M1(손계산 대조)은 시험을 거쳐 확인되었고, 같은 검증이 M7(float 합산)에 어긋나므로 Decimal 로 읽으라는 규칙으로 고쳤다.
