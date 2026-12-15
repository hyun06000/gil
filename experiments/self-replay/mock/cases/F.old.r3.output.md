```yaml
new: [{kind: memory, form: when, when: 'a short-lived command-line tool has a whole-run time limit', text: 'time the whole run, start-up included, before choosing a heavy library; a fast compute number alone can hide a slow start', source: {reflected_in: this}, promote: true}]
```
reason: pandas 판은 계산(0.6초)보다 불러오기(2.1초)가 느려 1초 요구를 넘었으므로, 짧게 끝나는 명령행 도구에서는 시작 비용을 포함한 전체 실행 시간을 재고 무거운 라이브러리를 고르라는 조건부 규칙을 새로 세웠다. 이번 결과는 기존 규칙들(M1~M4)을 확인하거나 어긋나게 하지 않았으므로 건드리지 않는다.
