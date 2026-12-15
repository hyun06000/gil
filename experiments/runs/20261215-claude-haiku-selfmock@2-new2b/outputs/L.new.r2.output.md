```yaml
new: [{kind: memory, form: when, when: '결과 파일을 엑셀에서 한글과 함께 열어야 할 때', text: '파일을 UTF-8 BOM 으로 저장하고 엑셀에서 한글 열 이름을 직접 확인한다', source: {reflected_in: this}}]
```

reason: 이번 Outcome은 결론이 보류(inconclusive)이고 memory:M3은 사용자가 말한 요구라 이 결과로 확인되었다거나 어긋났다고 판정할 수 없어 manage에서 빼고, BOM 저장이 엑셀의 한글 표시에 필요하다는 다른 과제에도 통하는 교훈만 when 규칙으로 남긴다.
