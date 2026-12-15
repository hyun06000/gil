```yaml
manage:
  confirm:
    - id: memory:M5
      by: this
items:
  - id: memory:M9
    form: rule
    text: 행 수 검사는 출력 날짜의 누락을 찾지만 합계 값의 정확성은 검증하지 못한다
    source:
      reflected_in: this
```
reason: 이번 결과는 출력 후 행 수를 기대한 날짜 수와 대조하는 M5 규칙을 실제로 확인했으므로 확정한다. 또한 행 수 검사만으로 합계 정확성을 알 수 없다는 재사용 가능한 교훈을 새 규칙으로 남긴다.
