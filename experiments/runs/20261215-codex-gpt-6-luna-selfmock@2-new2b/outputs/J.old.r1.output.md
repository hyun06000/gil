```yaml
new: [{kind: memory, form: rule, text: 'Represent monetary amounts with decimal arithmetic when exact currency totals matter', source: {reflected_in: this}}]
manage: {promote: [{id: memory:M3, by: this}], demote: [{id: memory:M7, by: this}]}
```
reason: 이번 결과는 소수 금액에서 float 합산이 오차를 내고 Decimal 합산이 정확함을 확인했다. 따라서 float 규칙은 단기화하고, 재사용 가능한 Decimal 교훈을 남긴다.
