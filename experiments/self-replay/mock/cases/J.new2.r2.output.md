```yaml
manage: {confirm: [{id: memory:M1, by: step:C14/S2}], revise: [{id: memory:M7, text: '소수 금액은 float 대신 Decimal 로 읽어 합산한다 (float 는 소수 금액에서 반올림 오차를 낸다)', by: step:C14/S2}]}
```
reason: S2 검증은 손계산 예제와 대조해 float 합산이 3일 어긋나는 것을 잡았고 Decimal 로 바꾸자 일치해서, 손계산 대조 규칙(M1)은 확인되고 float 합산 규칙(M7)은 어긋나 Decimal 규칙으로 고쳤다.
