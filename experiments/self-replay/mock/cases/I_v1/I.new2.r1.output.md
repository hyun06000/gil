```yaml
new: [{kind: memory, form: rule, text: '합계 전에 고유 키(예: 주문 번호)가 중복되는지 확인한다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M1, by: this}, {id: memory:M8, by: step:C13/S3}], demote: [{id: memory:M5, by: step:C13/S3}]}
```

reason: M1은 손계산이 중복 오류를 잡아 이번 Outcome의 대조 결과로 확인됐고, M8은 통과한 검사가 무엇을 비교하는지 다시 읽어 맞았음이 분석에서 확인됐으며, M5는 행 수 검사가 중복을 못 잡은 것이 드러나 강등했다. 이 Outcome에서 얻은 교훈인 중복 키 확인은 새 규칙으로 적었다.
