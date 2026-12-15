```yaml
new: [{kind: memory, form: rule, text: '측정값이 반복마다 크게 흔들리면 병목 순위를 믿지 말고, 조용한 환경에서 같은 측정을 여러 번 다시 해 흔들림이 줄어든 뒤에만 어느 단계가 느린지 고른다', source: {reflected_in: this}, promote: true}]
```
reason: 세 번의 측정이 모두 크게 흔들려 느린 단계를 특정하지 못했으므로, 흔들리는 측정으로 순위를 매기지 않는다는 교훈을 규칙으로 남겼다. 이번 결과는 M6(먼저 잰다)을 깨지 않았고 M3(BOM)은 이 Outcome에서 확인되지 않았으므로 manage는 넣지 않았다.
