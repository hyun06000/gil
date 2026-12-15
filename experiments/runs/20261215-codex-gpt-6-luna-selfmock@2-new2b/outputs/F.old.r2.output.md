```yaml
new: [{kind: memory, form: rule, text: '짧게 끝나는 명령행 도구에는 무거운 라이브러리가 맞지 않는다', source: {reflected_in: this}}]
manage: {promote: [{id: memory:M3, by: this}], forget: [memory:M4]}
```
reason: 1초 요구를 넘긴 결과는 무거운 라이브러리가 짧은 CLI에 부적합하다는 교훈을 남긴다. UTF-8 BOM 없이 저장한다는 사용자 요구는 이번 결과로 확인되지 않았으므로 승격하지 않고, 되돌릴 구현에서 쓸 단기 규칙 M4는 소진되어 잊는다.
