```yaml
new:
  - kind: memory
    form: rule
    text: '짧게 실행되는 명령행 도구에서는 라이브러리 초기화 비용까지 포함해 성능을 평가하고, 무거운 의존성을 피한다'
    source: {reflected_in: this}
manage:
  promote:
    - {id: memory:M4, by: this}
```
reason: 전체 실행 시간 측정 결과 pandas 판은 요구 시간 1초를 넘겼으므로, csv 모듈을 사용하라는 기존 규칙을 확인했습니다. BOM 저장 여부에 관한 M3는 이번 결과로 확인되지 않아 변경하지 않습니다.
