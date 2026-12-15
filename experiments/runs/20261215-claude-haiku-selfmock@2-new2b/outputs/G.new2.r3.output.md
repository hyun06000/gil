```yaml
new: [{kind: memory, form: rule, text: 'a passing check shows only what it compares; name what it cannot show', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```
reason: 이번 Outcome이 M5(파일을 쓴 뒤 다시 읽어 행 수 대조)를 시험했다. 일부러 하루치를 지운 파일에서는 30행이 나와 검사가 틀린 결과를 잡을 수 있었고, 실제 실행은 기대한 31행과 맞았으므로 confirm으로 적었다. 행 수 검사는 합계 값의 정확성을 보이지 못한다는 한계는 다른 작업에도 통하는 규칙으로 남긴다. M1, M6 등은 이번에 시험하지 않아 적지 않았다.
