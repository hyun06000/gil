```yaml
new: [{kind: memory, form: when, when: '한국어 CSV를 Windows Excel에서 바로 열 때', text: 'UTF-8 BOM 없이 저장하면 한글이 깨질 수 있으므로 실제 Excel 동작을 확인한다', source: {reflected_in: this}}]
```
reason: 이 Outcome은 BOM 없는 저장이 실제 Excel에서 한글을 깨뜨린다는 결과를 남겼다. M3는 규칙이 아니라 사용자의 claim이므로 확인·강등하지 않고, 재사용 가능한 상황별 교훈을 기록한다.
