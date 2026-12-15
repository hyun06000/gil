```yaml
manage: {promote: [{id: memory:M4, by: step:C8/S2}]}
```

reason: 이번 결과(csv 모듈 판은 따옴표 안 쉼표를 바르게 읽고 직접 split 판은 실패)가 M4 규칙을 확인했으므로 M4를 step:C8/S2 근거로 승격한다. 이번 검증은 파일 인코딩(BOM)을 다루지 않았으므로 M3은 승격하지 않고, 어긋난 규칙이 없어 demote나 revise도 하지 않는다.
