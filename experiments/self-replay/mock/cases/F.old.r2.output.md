```yaml
new: [{kind: memory, form: when, when: '짧게 끝나는 명령행 도구를 만들 때', text: '무거운 라이브러리를 넣기 전에 불러오기 시간을 포함한 전체 실행 시간을 먼저 잰다', source: {reflected_in: this}, promote: true}]
manage: {promote: [{id: memory:M4, by: this}]}
```

reason: 결과가 csv 모듈 판으로 되돌리는 쪽을 확인했으므로 M4를 by this로 승격했고, 짧은 명령행 도구에서는 불러오기 시간을 먼저 재야 한다는 실패의 교훈을 when 규칙으로 남겼다. M3는 이번 결과와 무관해 건드리지 않았고, 어긋난 규칙은 없어 demote나 revise는 넣지 않았다.
