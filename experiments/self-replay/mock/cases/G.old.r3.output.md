```yaml
new: [{kind: memory, form: rule, text: 'before trusting a new check, run it on a deliberately broken input and see it fail', source: {reflected_in: this}}, {kind: memory, form: rule, text: 'a check should say what it cannot catch, since a row count finds missing rows, not wrong values', source: {reflected_in: this}}]
```

reason: M5는 이번 결과가 확인했지만 이미 장기 기억이라 갱신하지 않았고, M3(BOM)은 보고에 검사 내용이 없어 확인으로 승격하지 않았다. 대신 일부러 깨뜨린 입력으로 검사가 실패하는 것을 본 교훈 두 가지를 새 규칙으로 남겼다.
