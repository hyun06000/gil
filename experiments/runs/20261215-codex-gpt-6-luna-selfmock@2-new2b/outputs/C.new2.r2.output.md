```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 날짜 시각은 데이터 출처의 현지 시간대로 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}]}
```
reason: UTC 고정 규칙은 검증 결과 한국 시간 주문의 날짜를 잘못 묶어 이 Outcome에서 반증되었으므로 강등한다. 데이터 출처의 시간대에 맞춰 해석하는 교훈은 다른 작업에도 적용되므로 새 규칙으로 기록한다.
