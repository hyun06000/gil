```yaml
manage:
  promote:
    - id: memory:M1
      by: this
  keep:
    - memory:M4
```
reason: 손계산 예제 3개의 결과가 M1 규칙을 확인했다. 이번 결과는 BOM 여부를 확인하지 않았으므로 M3은 승격하지 않는다.
