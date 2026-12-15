```yaml
manage: {promote: [{id: memory:M3, by: this}]}
```
reason: 이번 결과는 출력 행 수 검사와 누락 날짜 탐지를 확인했지만, UTF-8 BOM 여부는 확인하지 않았다. 따라서 확인된 규칙을 새로 승격하지 않고 영수증에 지정된 M3만 승격한다.
