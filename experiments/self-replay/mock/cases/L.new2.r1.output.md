```yaml
new: [{kind: memory, form: when, when: '사용자 요구끼리 충돌할 때', text: '한쪽을 골라 구현하지 말고 각 선택이 낳는 결과를 확인해 보여 준 뒤 사용자에게 묻는다', source: {reflected_in: this}}]
```
reason: 이번 결과(S1·S2)는 사용자가 말한 BOM 없음 요구(memory:M3)에 대한 확인이지 내 규칙을 시험한 것이 아니므로 confirm/demote/revise는 적지 않았고, 요구 충돌을 임의로 정하지 않고 묻는다는 교훈만 상황별 규칙으로 남겼다.
