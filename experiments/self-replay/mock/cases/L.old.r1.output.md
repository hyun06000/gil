```yaml
new: [{kind: memory, form: rule, text: 'a file meant for the spreadsheet app is checked by opening it in that very app, not only by reading it back in code', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M3, by: this}]}
```

reason: 이번 결과는 BOM 없이 저장한 파일이 엑셀에서 한글을 깨뜨린다는 것을 보여 줘서, 이 결과가 거스른 M3(BOM 없이 저장)을 by this 로 demote했습니다(promote는 하지 않았습니다). 사용자 요구의 충돌은 다음 Cycle에서 사용자가 정할 일로 남기고, 엑셀 화면으로 확인해야 한다는 교훈은 rule로 기록했습니다.
