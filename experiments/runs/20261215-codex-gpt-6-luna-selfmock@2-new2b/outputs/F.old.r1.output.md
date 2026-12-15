```yaml
new: [{kind: memory, form: rule, text: '짧게 끝나는 명령행 도구에는 시작 비용이 큰 무거운 라이브러리를 피한다', source: {reflected_in: this}}]
manage: {promote: [{id: memory:M3, by: this}]}
```
reason: 이번 결과는 UTF-8 BOM 없이 저장해야 한다는 사용자의 요구를 계속 지킬 규칙으로 확인했으므로 M3를 장기로 올립니다. pandas는 계산보다 불러오기 시간이 더 커 1초 요구를 넘겼으므로, 짧은 명령행 도구에는 시작 비용이 큰 라이브러리를 피한다는 교훈을 남깁니다.
