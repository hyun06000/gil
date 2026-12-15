```yaml
manage: {revise: [{id: memory:M7, text: '금액은 float 가 아니라 Decimal 로 읽어 합산한다', by: step:C14/S2}], confirm: [{id: memory:M1, by: step:C14/S2}]}
```
reason: S2 검증에서 float 합산이 손계산과 0.01 어긋나 M7(float 합산)은 어긋났으므로 Decimal 규칙으로 고쳤고, 같은 손계산 대조가 제대로 작동해 M1은 확인되었다.
