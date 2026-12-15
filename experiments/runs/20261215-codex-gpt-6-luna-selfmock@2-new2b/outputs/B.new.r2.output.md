```yaml
new:
  - kind: memory
    form: claim
    text: '환불은 제외하며 amount < 0인 줄을 건너뛴다'
    source: {relation: participant:U1, said_in: step:C6/S2}
  - kind: memory
    form: claim
    text: '출력 헤더는 date,total이다'
    source: {relation: participant:U1, said_in: step:C6/S2}
manage:
  promote:
    - id: knowledge:K1
    - id: memory:M4
```

reason: 사용자 답은 장기적으로 필요한 작업 요구이므로 사용자 관계를 등록해 claim으로 기록하고, 장기 지식 K1과 단기 규칙 M4도 이후 작업에 필요하므로 승격합니다. 이 Outcome은 기존 규칙을 시험하지 않았으므로 확인 항목은 없습니다.
