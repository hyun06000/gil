```yaml
manage: {promote: [{id: memory:M5, by: this}]}
new: [{kind: memory, form: rule, text: '검사한 속성을 분리해 검증하고, 한 검사의 통과를 다른 속성의 정확성 근거로 삼지 않는다', source: {reflected_in: this}}]
```
reason: 행 수 대조 규칙 M5를 추가한 검사가 기대한 날짜 수를 확인했고, 의도적으로 빠진 날짜도 잡아 M5가 이번 결과에서 유지될 근거가 있습니다. 행 수 검사는 합계 정확성을 보장하지 않는다는 점은 다른 작업에도 적용되는 교훈입니다.
