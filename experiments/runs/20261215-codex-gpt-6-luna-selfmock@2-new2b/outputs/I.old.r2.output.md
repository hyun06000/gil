```yaml
manage:
  promote: [{id: memory:M1, by: step:C13/S2}]
  forget: [memory:M4, memory:M7]
```
reason: 손계산 대조 규칙 M1은 이번 검증에서 다시 확인되어 장기 보존한다. CSV 파싱 규칙 M4와 float 합산 규칙 M7은 이번 Outcome이 다루지 않아 단기 상태로 남겨야 하므로 갱신하지 않는다.
