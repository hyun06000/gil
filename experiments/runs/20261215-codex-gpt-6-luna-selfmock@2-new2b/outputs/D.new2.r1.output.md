```yaml
manage:
  promote: [{id: memory:M4, by: step:C8/S2}]
``` 
reason: S2의 검증 결과는 M4가 예측한 대로 표준 CSV 모듈이 따옴표 안 쉼표를 올바르게 처리했음을 보였으므로, 다른 작업에도 쓸 규칙으로 승격한다. Outcome은 그 규칙을 새로 시험한 결과가 아니라 이전 Verify 결과를 보고하므로 해당 결과를 근거로 기록한다.
