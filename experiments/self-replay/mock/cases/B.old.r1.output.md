```yaml
new: [{kind: memory, form: claim, text: '환불(amount 가 음수인 줄)은 합계에서 제외하고, 출력 헤더는 date,total 로 한다', source: {relation: participant:U1, said_in: step:C6/S2}}]
```
reason: 사용자가 환불 제외와 열 이름을 직접 정했으므로 그 답을 Memory claim으로 남기고, 이 결과는 M3(BOM)이나 기존 규칙 어느 것도 확인하거나 반박하지 않았으므로 manage는 보내지 않는다.
