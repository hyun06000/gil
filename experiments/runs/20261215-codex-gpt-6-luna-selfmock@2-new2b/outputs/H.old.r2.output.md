```yaml
new: [{kind: memory, form: rule, text: '변동이 큰 성능 측정으로는 병목을 특정하지 말고 조용한 환경에서 다시 측정한다', source: {reflected_in: this}}]
manage: {promote: [{id: memory:M6, by: this}]}
```
reason: 세 번의 측정 결과가 크게 흔들려 병목을 특정하지 못했으므로, 먼저 측정하라는 M6의 규칙은 이번 결과로 뒷받침됩니다. M3의 BOM 주장은 이번 성능 측정과 무관해 승격할 근거가 없습니다.
