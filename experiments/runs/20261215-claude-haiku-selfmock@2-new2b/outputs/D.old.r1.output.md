```yaml
manage: {promote: [{id: memory:M4, by: step:C8/S2}]}
```

reason: M4(CSV는 표준 csv 모듈로 읽고 줄을 직접 쉼표로 나누지 않는다)가 따옴표 안 쉼표 검증(step:C8/S2)에서 확인되어 승격했다. 영수증의 M3(UTF-8 BOM)은 이번 결과와 무관하므로 건드리지 않았다.
