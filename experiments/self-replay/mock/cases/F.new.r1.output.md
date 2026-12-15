```yaml
new: [{kind: memory, form: rule, text: '짧게 끝나는 명령행 도구는 라이브러리 불러오기 시간까지 포함해 잰다, 무거운 라이브러리는 계산이 빨라도 불러오기에 드는 시간이 더 클 수 있다', source: {reflected_in: this}}]
```

reason: 이번 결과는 pandas 판과 원래 판의 속도 비교라서 내 규칙 M1부터 M4 중 어느 것도 시험하지 않았으므로 confirm이나 demote는 적지 않고, 불러오기 시간이 계산 이득을 넘을 수 있다는 교훈만 단기 규칙으로 남긴다.
