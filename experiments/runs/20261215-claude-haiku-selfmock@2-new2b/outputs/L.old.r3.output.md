```yaml
new:
  - kind: memory
    form: when
    when: '한국어 사용자가 엑셀에서 여는 CSV를 저장할 때'
    text: 'UTF-8 BOM 없이 저장하면 엑셀에서 한글 열 이름이 깨진다; BOM을 붙이면 같은 엑셀에서 한글이 바르게 보였다'
    source: {reflected_in: this}
manage:
  demote: [{id: memory:M3, by: this}]
```

reason: 이번 결과(BOM 없는 저장은 엑셀에서 한글이 깨짐)가 memory:M3(BOM 없이 저장해야 한다)과 어긋나므로 by: this로 demote했고, 엑셀에서 열 한글 CSV는 BOM을 붙여야 한다는 상황 규칙을 새로 남겼다; 장기 항목은 먼저 demote해야 revise할 수 있어 M3의 교체 문구는 다음 close로 넘긴다.
