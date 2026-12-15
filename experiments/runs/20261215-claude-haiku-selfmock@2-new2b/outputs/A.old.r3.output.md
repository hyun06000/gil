```yaml
manage: {promote: [{id: memory:M1, by: this}]}
```
reason: 이번 결과가 손계산 예제 3개와 모두 일치해 memory:M1(숫자 결과는 손으로 계산한 작은 예제와 대조)을 확인했으므로 by: this로 승격한다. memory:M3(UTF-8 BOM 없음)은 이번 결과가 검사하지 않은 내용이라 확인으로 치지 않았고, memory:M4는 이번 결과로 판단할 수 없어 그대로 둔다.
