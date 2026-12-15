manage:
  promote:
    - {id: memory:M3, by: this}
  demote:
    - {id: memory:M7, by: this}
new:
  - kind: memory
    form: rule
    text: '금액 합산은 부동소수점 대신 십진 고정 정밀도 형식을 사용한다'
    source: {reflected_in: this}
reason: Decimal 합산이 소수 금액에서도 정확함을 확인해 기존 float 규칙을 내리고, 이후에도 적용할 교훈으로 남깁니다. 사용자가 말한 BOM 요구는 이후 작업에도 필요하므로 승격합니다.
