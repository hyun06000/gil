# 승인 없는 되돌아가기 Mac 시험판 — 2026-12-11

macOS Apple Silicon `0.2.1-preview.33`을 [GitHub 프리릴리즈](https://github.com/hyun06000/gil-marketplace/releases/tag/v0.2.1-preview.33)로 게시했다.
사용자가 소스 병합 뒤 새 배포판을 만들도록 요청했다. 기존 설치·설정·프로젝트는 변경하지 않았으며 필드 테스트는 사용자가 진행한다. Windows는 v0.3.2를 유지한다.

## 포함 범위와 호환성

- 닫힌 실패에서 되돌아가는 일은 모델이 `gil_revisit`으로 직접 하며 사람의 승인을 기다리지 않는다(#346). 교체·제외되는 파일은 먼저 `.gil/revisit-preserved`에 보존한다. 실패 기록·증거·배움은 유지한다.
- `gil_revisit_apply`를 없앴다. 도구는 34개(preview.32는 35개)이며 그 밖의 도구 이름은 같다.
- Monitor 복구 패널은 이동·변경 파일·보존 위치를 읽기 전용으로 보여 준다. 버튼·쓰기 도구·채팅 메시지는 없다(#349).
- 도구 연결에서 `gil_open`의 계약과 `gil_close`의 보고서는 JSON 객체다. 문자열은 거절한다. 계획 항목은 `observation`과 `part_of`를 적는다(#346).
- 구성은 preview.32와 같은 `exploration-flow` + `visual-authoring` + `product-safety`, 저장 형식 범위 4–7이다. 일반 restore와 Step revisit는 계속 차단한다. 종료는 사용자가 승인한다.
- 기존 체인은 자동 전환하지 않는다. preview.33에서 승인 없이 되돌아간 기록을 preview.32로 다시 여는 쌍 검사는 하지 않았다.

## 게시 전에 고친 것

- 첫 원격 제작([48724414256](https://github.com/hyun06000/gil/actions/runs/48724414256))은 소스가 `dirty`로 표시되어 후보 준비 단계에서 거절됐다.
  - 원인: 벤치마크 어댑터 시험이 저장소 안의 Python 스크립트를 실행한다. CI에서는 그때 `__pycache__`가 생긴다.
  - 결과: 2026-12-03 이후의 모든 codex-preview 빌드가 `source_dirty: true`였다.
  - 로컬 Mac의 Python은 bytecode 캐시를 저장소 밖에 두어서 이 문제가 드러나지 않았다.
  - 수정: `.gitignore`에 추가했다(#348).
- 두 번째 후보([48727050575](https://github.com/hyun06000/gil/actions/runs/48727050575))는 무결성 검사를 통과했다. 그러나 패키지의 옛 문구 두 곳을 찾아 게시하지 않았다.
  - `PREVIEW.md`가 "Monitor 보존·복구 버튼이 필요하다"고 적고 있었다.
  - Monitor 패널이 삭제된 `gil_revisit_apply`를 부르는 버튼을 그렸다. 이 버튼은 항상 비활성이었다.
  - 둘 다 #349에서 고친 뒤 다시 제작했다.

## 원본과 게시

| 항목 | 값 |
|---|---|
| 소스 | `a92ecceb727628f9e4927dd2d49cb38ce3104eb7` |
| 소스 검토 | [#346](https://github.com/hyun06000/gil/pull/346), [#347](https://github.com/hyun06000/gil/pull/347), [#348](https://github.com/hyun06000/gil/pull/348), [#349](https://github.com/hyun06000/gil/pull/349) |
| 원격 제작 | [48730522398](https://github.com/hyun06000/gil/actions/runs/48730522398), 성공 |
| 배포 검토 | [#32](https://github.com/hyun06000/gil-marketplace/pull/32) |
| 배포 필수 검사 | [48731569361](https://github.com/hyun06000/gil-marketplace/actions/runs/48731569361), 성공 |
| 배포 병합·태그 커밋 | `3f7bf2f73b628877f77185f0c9fbbc07cd14b868` |
| 태그 | `v0.2.1-preview.33` |
| 압축 파일 | `gil-codex-macos-arm64-0.2.1-preview.33.tar.gz` |
| 크기 | 4,815,761 bytes |
| 압축 SHA-256 | `c3d5cf906b3a7d0ddaeb8383710c01cae8f70a926da8be1bfab045e5f3e69ee6` |
| Core SHA-256 | `fd426046a358a3055ac052ac4a99236a1e31509fb3dc2f2ea1b3bb73a6ecd731` |
| 화면 SHA-256 | `4dd882252d3ae9dc4bb12d492754806861efa99041367294ccb5c57de6b66a0f` |
| 영수증 SHA-256 | `c96a78fdc32eb559e6fb5e83c86d46ff2ab98bf0fe8cd1287fde1eb8bd409e57` |
| 소스 묶음 | 수정 없는 1282개 파일, `73003008ddee93d0b2a36abfc1f8de3666940abf6132eaefba4558d63ef69fc5` |

원격 제작한 네 파일을 그대로 게시했다. 압축 파일, SHA256SUMS, checks.json, update-record.json이다.
인증 없는 공개 주소에서 다시 받아 원본과 바이트 단위로 같음을 확인했다.
제작 당시의 publishable:false와 신뢰 필드는 그대로 두었다. 이번 게시 승인은 검토 요청과 릴리스에 따로 기록했다.
main 직접 게시나 보호 규칙 우회는 없다.

## 검증과 한계

- 원격 후보 검사 범위:
  - 탐색 구성 라이브러리 시험과 통합 시험 20건
  - 패키징 시험
  - 정확한 버전 `gil 0.2.1-preview.33`, 도구 34개, 새 탐색 계약
  - 내장 화면과 압축 왕복
- 받은 후보의 `unsigned-preview verify`가 통과했다. 패키지 안 Core에 `gil_revisit_apply` 참조는 0건이다.
- preview.32 Core와 도구 목록을 비교했다. 차이는 `gil_revisit_apply` 하나다.
- 배포 저장소의 무결성·이력 시험은 29건 모두 통과했다.
- `update-policy`의 preview.32 → .33 판정은 `explicit_contract_and_migration_review_required`이다. 두 기록 모두 `migration: requires_review`라서 나오는 판정이며, 호환 범위는 같다.
- 사용자 확인 대기:
  - 실제 앱 설치
  - 모델의 안내 준수, 특히 실패 뒤 스스로 `gil_revisit`을 부르는지
  - 모니터 판독, 전체 화면, 재연결
  - 새 Mac 인수
- 이전 판의 인수를 승계하지 않는다.
- Apple 개발자 서명·공증은 없다. 운영체제 차단을 우회하지 않는다.

같은 판으로 갱신한 문서: [Mac 설치 정본](INSTALL.md), [루트 안내](../../INSTALL.md), [상세 안내](../INSTALL-GUIDE.md), Git 없는 준비 경로, 업데이트 피드, 로드맵.
