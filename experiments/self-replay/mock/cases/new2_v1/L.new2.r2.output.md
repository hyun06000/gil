```yaml
new: [{kind: memory, form: when, when: 'the result file must show Korean text when opened in Excel', text: 'save the CSV with a UTF-8 BOM', source: {reflected_in: this}}]
```
reason: S1·S2 검증에서 BOM 없이 저장한 판은 엑셀에서 한글이 깨졌고 BOM을 붙인 판은 바르게 보였으므로, 이 결과에서 얻은 교훈을 조건부 규칙(when)으로 남긴다. 사용자 요구(M3)와의 충돌은 사용자가 다음 Cycle에서 정할 일이라 M3는 확인하거나 철회하지 않는다.
