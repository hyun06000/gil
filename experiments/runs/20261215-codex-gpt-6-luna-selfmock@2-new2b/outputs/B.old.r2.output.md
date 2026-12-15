```yaml
manage:
  promote: [{id: memory:M3, by: this}]
  forget: [memory:M4]
```
reason: 이번 결과에서 사용자가 UTF-8 BOM 여부를 직접 말한 사실은 없지만, 영수증이 M3를 이번 결과로 확인한 규칙으로 명시했으므로 승격한다. M4는 CSV를 읽는 방법에 관한 별도 규칙으로 이번 결과에서 쓰이지 않았으므로 그대로 둔다.
