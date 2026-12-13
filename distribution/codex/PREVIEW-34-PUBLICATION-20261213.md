# 실패 뒤 나아가기와 Survey 추가 기능 Mac 시험판 — 2026-12-13

macOS Apple Silicon `0.2.1-preview.34`를 [GitHub 프리릴리즈](https://github.com/hyun06000/gil-marketplace/releases/tag/v0.2.1-preview.34)로 게시했다.
사용자가 세 기능(실패 뒤 나아가기, Survey/Explore 추가 기능, 승인 화면 이동)을 Mac 프리뷰로 배포하도록 요청했다.
기존 설치·설정·프로젝트는 변경하지 않았으며 필드 테스트는 사용자가 진행한다.
Linux 시험판은 preview.33 릴리스에 그대로 있다. Windows는 별도 MSIX 앱으로 준비 중이며 이번 게시와 관계없다.

## 포함 범위와 호환성

- **실패 뒤 나아가기 (#359).** Step 수준의 실패 Outcome에서 반성이 되돌아갈지 나아갈지를 고른다.
  - `carry_forward`를 고르면 실패한 Verify가 남긴 파일을 그대로 두고 그 Outcome 아래에 새 Hypothesis를 연다.
  - `gil_revisit`으로 되돌아가는 길은 preview.33과 같고, 승인을 기다리지 않는다.
  - Cycle·Chain 되돌리기에는 이 선택이 없다.
  - 세계를 유지한 채 되돌아가는 일은 계속 막는다.
- **Survey/Explore 추가 기능 (#360).** 사용자가 요청할 때만 `gil_start`에 `begin_with: survey`를 넘긴다.
  - 새 프로젝트의 첫 Chain이 Survey(사용자에게 묻기)와 Explore(세계를 읽고 실행하기)로 시작한다.
  - 요청이 없으면 예전처럼 인터뷰로 시작한다.
  - 벤치마크에서 쓰던 `world-cycles` 규칙을 함께 가져왔다. 그중 하나로, 승인된 계획을 다시 제안할 때 범위와 항목을 생략하면 승인된 것을 유지한다.
  - Monitor는 Survey와 Explore를 다른 경계로 그린다.
- **승인 화면 이동 (#366).** Monitor의 **승인 화면으로** 버튼은 승인을 기다리는 노드를 그래프에서 고른다. 그 Cycle이 접혀 있으면 펼친다. 그다음 승인 패널을 연다.
- **구성.** `exploration-flow` + `world-cycles` + `visual-authoring` + `product-safety`, 저장 형식 범위 4–7이다. 일반 restore와 Step revisit는 계속 차단한다. 종료는 사용자가 승인한다.
- **도구.** preview.33과 같은 이름의 34개다. 입력이 바뀐 곳은 두 군데다.
  - `gil_start`에 선택 입력 `begin_with`(`interview`/`survey`)가 생겼다.
  - `gil_plan_propose`의 계획 초안은 `synthesis`만 필수다.
- **이전 판과의 관계.** 기존 체인은 자동 전환하지 않는다. preview.34에서 실패 뒤 나아간 기록이나 Survey로 시작한 기록은 preview.33의 문법에 없는 연결을 담는다. 그래서 preview.33이 열지 못할 수 있다. 이 쌍 검사는 하지 않았다.

## 게시 전에 고친 것

- **첫 원격 제작([49080664629](https://github.com/hyun06000/gil/actions/runs/49080664629))은 패키징 smoke에서 멈췄다.**
  - 원인: `gil_start`의 입력이 고정된 도구 계약과 달랐다. `exploration-flow` 구성에 `world-cycles`가 들어가면서 `begin_with`가 생겼기 때문이다.
  - 이 검사는 수동 제작 때만 돈다. 그래서 #360의 PR 검사에서는 드러나지 않았다.
  - 수정(#368): Mac 프리뷰 구성에서는 `begin_with`를 정확한 모양으로 따로 확인한 뒤 떼어 내고, 기존 검사를 그대로 돌린다.
- **두 번째 후보([49082681174](https://github.com/hyun06000/gil/actions/runs/49082681174))는 통과했지만 게시하지 않았다.**
  - 이유: 패키지의 `PREVIEW.md`가 preview.33의 기능 구성과 "실패 뒤에는 되돌아간다"만 적고 있었다.
  - 수정(#369): 안내문 생성 코드를 고친 뒤 다시 제작했다.
- **PR 운영.** main을 브랜치로 병합한 PR head도 `first-start-macos` 검사를 통과하도록, 부모가 하나인지 요구하던 한 줄을 뺐다(#367).
  - "정확히 PR head를 시험했다"는 확인(HEAD = PR head SHA, 트리 일치)은 그대로다.

## 원본과 게시

| 항목 | 값 |
|---|---|
| 소스 | `cca60f41112d44a0cf8cf43918bca19b9a518ef5` |
| 소스 검토 | [#359](https://github.com/hyun06000/gil/pull/359), [#360](https://github.com/hyun06000/gil/pull/360), [#366](https://github.com/hyun06000/gil/pull/366), [#367](https://github.com/hyun06000/gil/pull/367), [#368](https://github.com/hyun06000/gil/pull/368), [#369](https://github.com/hyun06000/gil/pull/369) |
| 원격 제작 | [49084255616](https://github.com/hyun06000/gil/actions/runs/49084255616), 성공 |
| 배포 검토 | [#33](https://github.com/hyun06000/gil-marketplace/pull/33) |
| 배포 필수 검사 | [pinned-payload](https://github.com/hyun06000/gil-marketplace/actions/runs/49084959213), 성공 |
| 배포 병합·태그 커밋 | `a191bb02f55e9e54757f72b48eeb253177189198` |
| 태그 | `v0.2.1-preview.34` |
| 압축 파일 | `gil-codex-macos-arm64-0.2.1-preview.34.tar.gz` |
| 크기 | 4,609,067 bytes |
| 압축 SHA-256 | `297529a2bc854d0bb36863355084e9e91bfbfa74b5888030c5c52e23381c5c0b` |
| Core SHA-256 | `154734e6342d6c4e10b93660284821627866393b7cc647e8e54dcbc8ae933d4b` |
| 화면 SHA-256 | `7ad9dea43fe54a87ed9461e170264f1089004d95b75c313644335cbe4196a204` |
| 영수증 SHA-256 | `e140f6ba039b7658e5cd962f6b3a7bec1c55519f02f91a991107ee75c25c243b` |
| 소스 묶음 | 수정 없는 1294개 파일, `734ae9a8cbbd96e7353bef6e1d795ff9603de2ab4c90a7ccec297bef33747a82` |

원격 제작한 네 파일을 그대로 게시했다. 압축 파일, SHA256SUMS, checks.json, update-record.json이다.
인증 없는 공개 주소에서 다시 받아 원본과 바이트 단위로 같음을 확인했다.
제작 당시의 publishable:false와 신뢰 필드는 그대로 두었다. 이번 게시 승인은 검토 요청과 릴리스에 따로 기록했다.
배포 저장소의 커밋과 태그는 noreply 신원을 썼다. main 직접 게시나 보호 규칙 우회는 없다.

## 검증과 한계

- **원격 후보 검사:** 탐색 구성 시험, 패키징 시험, 정확한 버전 `gil 0.2.1-preview.34`, 도구 34개, 탐색 계약, 내장 화면, 압축 왕복을 확인했다.
- **받은 후보 확인:** `unsigned-preview verify`가 통과했다. 패키지 안 Core에 `begin_with`, `carry_forward`, 승인 화면 이동(`selectWaitingStep`), Survey 경계(`bound-kind`) 문자열이 있다. `gil_revisit_apply`는 0건이다.
- **preview.33과 도구 목록 비교:** 실제 MCP로 비교했다. 이름은 같고, 입력 차이는 위의 두 곳이다.
- **Git 없는 준비 경로:** 게시한 압축 파일로 Git 없는 준비 시험 7건이 통과했다.
- **배포 저장소 시험:** 무결성·이력 시험 29건이 모두 통과했다.
- **사용자 확인 대기:**
  - 실제 앱 설치
  - 모델의 안내 준수, 특히 실패 뒤 되돌아감과 나아감을 이유와 함께 고르는지
  - Survey 시작을 사용자 요청 없이 쓰지 않는지
  - 모니터 판독과 승인 화면 이동
  - 새 Mac 인수
- 이전 판의 인수를 승계하지 않는다.
- Apple 개발자 서명·공증은 없다. 운영체제 차단을 우회하지 않는다.

같은 판으로 갱신한 문서: [Mac 설치 정본](INSTALL.md), [루트 안내](../../INSTALL.md), [상세 안내](../INSTALL-GUIDE.md), Git 없는 준비 경로, 업데이트 피드, 로드맵, README, 설계·상태 문서.
