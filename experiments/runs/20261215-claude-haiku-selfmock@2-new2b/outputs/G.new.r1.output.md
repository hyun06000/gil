```yaml
new: [{kind: memory, form: rule, text: '검사가 실제로 잡는지는 일부러 깨진 입력으로 확인한다', source: {reflected_in: this}}]
manage: {confirm: [{id: memory:M5, by: this}]}
```
reason: 이번 Outcome의 결과(3월 31행 일치, 하루 삭제 시 30행으로 빠진 날짜를 잡음)가 장기 규칙 memory:M5(다시 읽어 행 수 대조)를 시험해 맞았으므로 by: this로 확인을 적었고, 깨진 입력으로 검사가 실패하는 것을 본 점을 새 규칙으로 남겼다. memory:M1은 손계산 대조를 하지 않았고 memory:M6은 시간을 재지 않았으므로 시험되지 않아 건드리지 않았다.
