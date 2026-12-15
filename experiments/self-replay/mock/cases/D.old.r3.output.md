```yaml
manage: {promote: [{id: memory:M4, by: this}]}
```
reason: 검증에서 따옴표 안 쉼표가 든 4줄 모두 csv 모듈 판은 금액을 바르게 읽었고 직접 split 판은 모두 밀렸으므로, M4(표준 csv 모듈로 읽고 줄을 직접 쉼표로 나누지 않음)가 확인되었다. 어긋난 규칙은 없어 demote나 revise는 쓰지 않는다.
