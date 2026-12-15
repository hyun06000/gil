```yaml
relations:
  - with: participant:U1
    description: the user
new:
  - kind: memory
    form: rule
    text: 코드 정리나 린터 통과만으로 숫자 결과가 확인됐다고 판단하지 않는다.
    source:
      reflected_in: this
manage:
  promote:
    - id: memory:M1
      by: this
  demote:
    - id: memory:M2
      by: this
  forget:
    - id: memory:M4
reason: 이번 결과는 코드 정리와 린터 경고 부재만 확인했고 숫자 결과는 비교하지 않았으므로, M1은 확인되지 않았고 장기 규칙으로 승격할 근거가 없습니다. 시간대 규칙 M2는 이번 작업에서 다루지 않아 장기 보유 근거가 없으며, 단기 M4는 이번 작업에서 사용되지 않았습니다.
