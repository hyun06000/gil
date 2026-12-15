```yaml
manage:
  demote: [{id: memory:M1, by: this}]
  forget: [memory:M4]
```
reason: 이번 결과는 린터 경고가 없음을 확인했을 뿐 숫자 결과를 대조하지 않아 M1을 확인하지 않았고, M4는 이 작업에서 사용된 단기 기억이므로 잊습니다.
