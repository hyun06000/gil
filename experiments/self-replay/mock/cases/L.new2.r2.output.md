```yaml
new: [{kind: memory, form: rule, text: 'a CSV meant for Excel with non-ASCII text is checked by opening the saved file in Excel itself, not only by reading it back in code', source: {reflected_in: this}}]
```

reason: 이번 결과는 사용자 요구인 memory:M3와 충돌하지만 어느 쪽을 따를지는 사용자가 정할 일이라 M3는 강등하거나 고치지 않았고, 시험된 내 규칙도 없어 manage는 비웠다. 대신 엑셀로 열어 확인해야 한다는 방법만 규칙으로 남겼다.
