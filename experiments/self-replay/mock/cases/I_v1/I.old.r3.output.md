```yaml
new: [{kind: memory, form: rule, text: '행 수 검사는 중복 같은 오류를 잡지 못하므로 출력이 맞다는 근거가 아니다. 집계 결과는 손계산 대조로 확인한다', source: {reflected_in: this}}, {kind: memory, form: rule, text: '합계 전에 키(order_id)가 중복되는지 먼저 확인한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M5, by: this}]}
```
reason: 이번 결과는 M1(손계산 대조)이 오류를 찾아 확인됐고, M5(행 수 검사)는 중복을 못 잡아 어긋났으므로 M5를 demote하고 대신 두 규칙을 새로 남겼다. M3(BOM)은 이번 결과가 다루지 않아 확인 대상으로 적지 않았다.
