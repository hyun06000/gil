```yaml
new: [{kind: memory, form: rule, text: '새 입력 파일을 받으면 코드를 고치기 전에 첫 줄 헤더를 기존에 아는 헤더와 대조한다', source: {reflected_in: this}}]
```

reason: 이번 결과는 새 파일의 헤더가 K1과 같다는 것만 확인했고 BOM이나 행 수는 검사하지 않아 memory:M3는 확인되지 않아 승격하지 않았으며, 어긋난 규칙도 없어 demote나 revise는 하지 않았다. 헤더를 대조해 코드 변경 없이 넘어간 방법은 다른 작업에서도 통하는 규칙이라 새 rule로 남긴다.
