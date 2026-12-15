```yaml
new: [{kind: memory, form: rule, text: '짧게 끝나는 명령행 도구에는 무거운 라이브러리가 맞지 않는다', source: {reflected_in: this}}]
manage: {forget: [memory:M4]}
```
reason: pandas 불러오기에 2.1초가 걸려 전체 요구 시간 1초를 넘긴 결과에서 일반화 가능한 교훈이 나왔으므로 새 규칙으로 기록합니다. csv 모듈 직접 사용 규칙은 pandas 판으로 바꾸는 시도에서 사용된 단기 항목이므로 잊습니다.
