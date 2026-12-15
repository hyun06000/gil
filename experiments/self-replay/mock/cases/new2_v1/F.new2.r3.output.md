```yaml
new: [{kind: memory, form: rule, text: 'a heavy library can miss a short tool time budget even when its own computation is fast, so measure import and startup time separately before choosing it', source: {reflected_in: this}}]
```

reason: pandas 판은 계산(0.6초)보다 불러오기(2.1초)에서 시간을 잃어 1초 요구를 넘었고, 이는 짧은 명령행 도구에 무거운 라이브러리를 쓰면 안 된다는 교훈이라 규칙으로 남긴다. 이 결과는 M4(표준 csv 모듈 사용)나 다른 단기·장기 규칙을 시험하지 않았으므로 manage는 적지 않는다.
