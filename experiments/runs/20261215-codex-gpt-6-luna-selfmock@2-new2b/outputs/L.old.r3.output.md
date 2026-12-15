```yaml
manage:
  demote:
    - id: memory:M3
      by: this
  promote:
    - id: memory:M4
      by: this
  forget:
    - id: memory:M7
form:
  - id: memory:M9
    kind: memory
    form: rule
    text: 'When requirements conflict, ask the user to decide before choosing which to follow.'
    source:
      reflected_in: this
```

reason: 이번 결과는 BOM 없는 저장으로 엑셀에서 한글이 깨짐을 확인해 M3를 뒷받침하지 못했습니다. 요구 충돌은 사용자에게 판단을 물어야 하며, 이 작업에서 쓴 CSV 읽기 규칙은 더 이상 필요하지 않습니다.
