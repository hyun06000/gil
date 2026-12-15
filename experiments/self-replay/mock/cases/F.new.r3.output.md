```yaml
new: [{kind: memory, form: when, when: '짧게 끝나는 명령행 도구를 만들 때', text: '무거운 라이브러리(pandas 등)는 쓰지 않는다, 불러오기 시간이 계산 시간보다 클 수 있다', source: {reflected_in: this}}]
```

reason: 이 Outcome은 pandas 판의 속도만 시험했고 memory:M1, M2, M4 중 어느 규칙도 시험하지 않았으므로 확인·반박 갱신은 적지 않고, 실패에서 얻은 교훈(짧은 명령행 도구에는 무거운 라이브러리가 맞지 않는다)만 상황 규칙으로 새로 적는다.
