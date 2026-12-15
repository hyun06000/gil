```yaml
manage:
  revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: this}]
```
reason: M7의 float 합산 규칙은 소수 금액에서 오차가 나 결과가 손계산과 일치하지 않아, Outcome에서 Decimal 규칙으로 바로잡습니다. 이 결과가 M1의 작은 손계산 예제 대조를 새로 시험한 것은 아니므로 M1은 갱신하지 않습니다.
