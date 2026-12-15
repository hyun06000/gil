```yaml
manage:
  promote:
    - {id: memory:M3, by: this}
  forget:
    - memory:M4
    - memory:M7
```
reason: 이번 결과는 BOM 없는 출력 규칙을 확인했으므로 memory:M3을 승격한다. memory:M4와 M7은 이번 결과에서 새로 쓰이지 않았으므로 그대로 둔다.
