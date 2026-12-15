```yaml
manage:
  promote:
    - {id: memory:M3, by: this}
```
reason: 이번 결과는 BOM 없는 저장에서 한글이 깨지는 것을 확인했지만, 사용자의 명시적 요구와 과제 요구가 충돌해 규칙 자체를 폐기하거나 수정할 수는 없다. M3는 다음 Cycle에서 사용자에게 확인할 때까지 장기 기억으로 유지한다.
