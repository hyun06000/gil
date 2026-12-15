```yaml
manage:
  confirm: [{id: memory:M1, by: this}]
  revise: [{id: memory:M7, text: '금액은 float 가 아니라 Decimal 로 읽어 합산한다', by: this}]
```

reason: S2에서 손계산과 맞춘 대조가 float 합산의 0.01 오차를 잡아내 M1(손계산 예제로 확인)이 시험을 통과했고, 같은 대조가 M7(float 합산)을 반증했으므로 M1은 확인하고 M7은 고쳐 적는다.
