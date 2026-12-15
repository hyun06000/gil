```yaml
manage:
  demote: [{id: memory:M2, by: this}]
  promote: [memory:M4]
```
reason: 이번 Outcome은 UTC 고정 규칙이 틀렸음을 확인했으므로 M2를 강등한다. CSV 모듈 사용 규칙 M4는 이후 작업에도 유용하므로 장기 기억으로 올린다.
