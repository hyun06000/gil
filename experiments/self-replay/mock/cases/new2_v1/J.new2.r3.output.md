```yaml
manage:
  confirm: [{id: memory:M1, by: step:C14/S2}]
  revise: [{id: memory:M7, text: '금액은 float 가 아니라 Decimal 로 읽어 합산한다', by: step:C14/S2}]
```
reason: S2 Verify가 float 합산이 손계산보다 0.01 모자란 날을 보여 M7이 어긋났으므로 M7을 개정했고, 같은 손계산 대조(M1)가 그 어긋남을 잡았으므로 M1을 확인으로 기록했다.
