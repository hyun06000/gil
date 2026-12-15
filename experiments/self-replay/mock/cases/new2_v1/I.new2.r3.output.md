```yaml
new:
  - kind: memory
    form: rule
    text: '손계산과 도구 합계가 어긋나면 입력에 같은 키의 행이 중복되었는지 본다'
    source: {reflected_in: this}
manage: {confirm: [{id: memory:M1, by: this}]}
```
reason: S2 검증에서 손계산 1,284,000원이 도구 출력과 일치해 장기 규칙 memory:M1(숫자 결과는 손계산 예제와 대조)을 시험한 결과가 확인되었으므로 confirm 했고, 중복 주문 키가 손계산 차이(45,000원)의 원인이었던 교훈을 새 규칙으로 남겼다. 단기 항목 memory:M4, memory:M7은 이번 결과가 시험하지 않았으므로 건드리지 않았다.
