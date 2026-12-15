```yaml
new: [{kind: memory, form: rule, text: '행 수나 구조 검사가 통과해도 숫자가 맞다는 근거는 아니다; 합계는 손으로 계산한 작은 예제와 대조한다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M1, by: step:C13/S2}], demote: [{id: memory:M5, by: step:C13/S3}]}
```

reason: S2에서 손계산 대조(M1)가 실제 오류를 찾아 규칙이 확인됐고, S3에서 행 수 검사(M5)는 중복 주문을 잡지 못해 단기로 강등하며, 그 교훈은 새 규칙으로 남긴다.
