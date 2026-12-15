```yaml
manage:
  promote: [{id: memory:M3, by: this}]
  demote: [{id: memory:M7, by: this}]
```
reason: 이번 결과는 Decimal 합산으로 정확성을 확보해 결과 파일 인코딩 요구(M3)를 확인했으며, float 합산 규칙(M7)은 검증 결과와 어긋났습니다.
