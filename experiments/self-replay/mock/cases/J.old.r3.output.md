```yaml
new: [{kind: memory, form: rule, text: '금액 합계는 float 가 아니라 Decimal 로 읽어 합산한다, float 는 소수 금액에서 반올림 오차를 낸다', source: {reflected_in: this}}]
manage: {revise: [{id: memory:M7, text: '금액은 Decimal 로 읽어 합산한다', by: this}]}
```

reason: float 합산이 소수 금액에서 0.01 모자란 날을 냈고 Decimal 로 바꾸자 손계산과 맞았으므로, 틀린 float 합산 규칙(M7)을 고쳐 쓰고 Decimal 사용을 장기로 남길 규칙으로 기록했다. M1은 이미 장기 규칙이라 promote하지 않았다.
