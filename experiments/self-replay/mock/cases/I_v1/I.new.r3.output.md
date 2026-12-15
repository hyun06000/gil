```yaml
new: [{kind: memory, form: rule, text: '행 수 검사는 출력이 맞다는 근거가 아니다; 값은 손으로 계산한 작은 예제와 대조한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M5, by: step:C13/S3}], confirm: [{id: memory:M1, by: this}, {id: memory:M8, by: step:C13/S3}]}
```

reason: 손계산 대조(M1)가 중복 오류를 찾아 확인됐고, 행 수 검사(M5)는 통과했지만 오류를 잡지 못해 S3 분석으로 어긋난 것이 드러났으며, 그 분석이 when 규칙(M8)을 시험했으므로 이 기록을 남긴다.
