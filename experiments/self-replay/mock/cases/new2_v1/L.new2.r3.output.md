```yaml
new: [{kind: memory, form: when, when: 'the result CSV has Korean text and is opened in Windows Excel', text: 'save it as UTF-8 with BOM; the BOM-less file showed garbled Korean headers in Excel, the BOM file showed them correctly', source: {reflected_in: this}}]
```

reason: 이번 Outcome은 시험한 규칙이 없다. M3은 사용자가 말한 요구라 결과로 맞고 틀림을 가리는 대상이 아니고, 나머지 규칙들은 이 결과와 무관하거나 상황이 나오지 않았다. 그래서 관리 항목은 적지 않고, BOM 없는 저장이 엑셀에서 한글을 깨뜨린다는 실패에서 얻은 교훈만 when 규칙으로 남겼다.
