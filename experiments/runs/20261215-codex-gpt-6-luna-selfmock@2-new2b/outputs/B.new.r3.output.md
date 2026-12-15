```yaml
relations:
  - {with: participant:U1, description: the user}
new:
  - kind: memory
    form: claim
    text: '환불은 제외하고 출력 열 이름은 date,total로 한다'
    source: {relation: participant:U1, said_in: step:C6/S2}
manage:
  promote:
    - memory:M4
```
reason: 사용자 결정은 이후 구현에 필요한 주장으로 기록하고, 계속 필요한 CSV 처리 규칙은 장기로 올립니다. 이 Outcome은 기존 규칙을 시험한 결과가 아니므로 확인·강등은 하지 않습니다.
