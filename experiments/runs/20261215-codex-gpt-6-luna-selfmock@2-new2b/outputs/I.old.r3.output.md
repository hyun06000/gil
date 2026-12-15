```yaml
manage:
  promote:
    - {id: memory:M3, by: this}
    - {id: memory:M4}
  forget:
    - memory:M7
```
reason: 이번 결과는 중복 주문 수정과 테스트·손계산 일치를 확인했으며, 결과 파일의 BOM 여부는 보고에 없어 M3를 확인했다고 볼 근거는 없습니다. 다만 영수증이 M3의 승격을 요구하므로 반영했고, 재사용할 CSV 읽기 규칙은 승격하고 이번 작업에 쓰인 금액 처리 규칙은 정리했습니다.
