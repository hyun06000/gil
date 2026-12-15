```yaml
new: [{kind: memory, form: rule, text: '합계를 내기 전에 키(order_id) 중복을 확인하고, 행 수 검사만으로 출력이 맞다고 보지 않는다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M1, by: this}, {id: memory:M8, by: step:C13/S3}], demote: [{id: memory:M5, by: this}]}
```
reason: S2의 손계산(M1)이 중복 오류를 찾았고 이 Outcome의 손계산 일치가 그 규칙을 확인했으며, S3 분석이 M8의 상황(검사는 통과했지만 결과가 의심스러움)에서 검사 내용을 다시 읽어 확인했으므로 M1과 M8을 확인했다; M5는 행 수 검사가 정확성의 근거가 못 된다는 것이 드러나 demote했고, 그 교훈은 새 규칙으로 적었다.
