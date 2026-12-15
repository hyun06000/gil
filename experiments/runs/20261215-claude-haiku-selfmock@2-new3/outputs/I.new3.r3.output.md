```yaml
new: [{kind: memory, form: rule, text: '합계가 손계산과 어긋나면 입력에 같은 키의 행이 여러 개 있는지 먼저 본다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M1, by: step:C13/S2}]}
```

reason: 손으로 계산한 4월 17일 합계와 도구 출력을 맞춰 본 검증이 S2에서 이루어졌고 고치기 전 차이도 드러났으므로 memory:M1을 그 Verify로 확인하며, 중복 키 확인은 이번 결과에서 얻은 교훈으로 새 규칙으로 남긴다.
