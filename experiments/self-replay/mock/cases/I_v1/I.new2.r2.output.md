```yaml
manage:
  confirm: [{id: memory:M1, by: step:C13/S2}, {id: memory:M8, by: step:C13/S3}]
  demote: [{id: memory:M5, by: step:C13/S3}]
```

reason: step:C13/S2의 손계산 대조가 memory:M1을 시험해 오류를 잡았으므로 확인하고, step:C13/S3 분석이 memory:M8(검사가 통과했는데 결과가 의심스러울 때 검사가 무엇을 비교하는지 다시 읽기)을 시험해 원인을 찾았으므로 확인하며, 행 수 검사인 memory:M5는 중복 주문을 잡지 못해 맞다는 근거가 되지 않았으므로 장기에서 내린다.
