```yaml
new: [{kind: memory, form: rule, text: '시간대 없는 날짜 시각은 데이터 출처가 정한 현지 시간대로 해석한다', source: {reflected_in: this}}]
manage: {demote: [{id: memory:M2, by: this}], forget: [memory:M4]}
```
reason: 이번 Outcome은 UTC 고정 규칙이 틀림을 확인했으므로 M2를 강등하고, 범용적인 교훈을 새 규칙으로 남긴다. 사용한 단기 규칙 M4는 이 작업에서 소진되어 잊는다.
