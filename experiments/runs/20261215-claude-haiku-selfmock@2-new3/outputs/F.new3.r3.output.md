```yaml
new: [{kind: memory, form: when, when: 'a short command-line tool has a time limit and starts fresh on each run', text: 'measure the library import time separately before choosing a heavy library; the import alone can exceed the whole budget', source: {reflected_in: this}}]
```

reason: 이번 결과는 기존 규칙 M1~M4를 시험하지 않았다(측정은 pandas 계산·불러오기 시간뿐이라 숫자 대조, UTC, 표준 csv 모듈 규칙과 맞붙지 않았다). 그래서 manage는 비워 두고, 짧은 명령행 도구에서 무거운 라이브러리의 불러오기 시간이 예산을 넘긴 점을 일반 교훈으로 when 규칙 하나만 남겼다.
