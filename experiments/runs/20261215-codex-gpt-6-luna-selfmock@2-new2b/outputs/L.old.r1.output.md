```yaml
new: [{kind: memory, form: rule, text: 'When a CSV must open correctly in Excel, verify its character encoding in Excel before choosing the encoding.', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M3, by: this}]}
```
reason: BOM 없이 저장하면 한글이 깨진다는 결과는 M3의 요구와 충돌하므로 장기 기억에서 단기 기억으로 내립니다. Excel에서의 표시 결과를 확인해 인코딩을 정해야 한다는 재사용 가능한 교훈을 기록합니다.
