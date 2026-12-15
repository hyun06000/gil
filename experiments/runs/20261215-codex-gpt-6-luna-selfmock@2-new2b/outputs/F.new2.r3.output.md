```yaml
new: [{kind: memory, form: rule, text: '짧게 끝나는 명령행 도구에는 무거운 라이브러리가 맞지 않는다', source: {reflected_in: this}}]
manage: {forget: [memory:M4]}
```
reason: 분석에서 pandas의 불러오기 시간이 병목임을 확인했고, Outcome은 그에 따른 실패 교훈을 남긴다. 단기 M4는 csv 모듈로 되돌리면서 사용이 끝났으므로 잊는다.
