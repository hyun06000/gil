```yaml
new: [{kind: memory, form: rule, text: '짧게 끝나는 명령행 도구에는 무거운 라이브러리가 맞지 않는다', source: {reflected_in: this}, promote: true}]
manage: {forget: [knowledge:K1]}
```
reason: Outcome에서 pandas 판이 전체 2.7초로 1초 요구를 넘었고, Analysis에서 라이브러리 불러오기 시간이 원인이라고 확인했다. 기존 규칙을 시험한 결과가 아니므로 confirm이나 demote는 없으며, 입력 헤더 지식은 이번 이후 필요 없다고 보고 잊는다.
