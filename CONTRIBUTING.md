# Contributing to GIL

GIL은 공개 preview 단계다. 사용자 설치는 [통합 설치 안내](INSTALL.md)를 따르며,
아래는 **기여자용** 절차다. 현재 검수 범위는 [설계와 구현 현황](docs/DESIGN-AND-STATUS.ko.md)과 [Roadmap](spec/GIL_Roadmap.md)을 본다.

## 처음 참여하기

코드를 작성하지 않아도 된다. 사용 중 막힌 점은 **문제 제보**, 바라는 변화는 **기능 제안**,
설치·사용법은 **질문** issue 양식을 선택하면 된다. 한국어와 영어를 모두 받으며 로그, 터미널 명령,
스크린샷은 필수가 아니다. 공개해도 되는 최소한의 정보만 공유한다.

코드나 문서를 고치려면 다음의 작은 흐름으로 시작한다.

1. 기존 issue와 PR에 같은 문제가 있는지 확인한다.
2. 저장소를 fork하고 `main`에서 짧은 작업 브랜치를 만든다.
3. 한 가지 문제만 수정하고 관련된 가장 작은 시험을 실행한다.
4. PR 양식에 실행한 시험과 실행하지 못한 시험을 그대로 적는다.

오타처럼 명확하고 작은 변경은 issue 없이 바로 PR을 열어도 된다. 저장 형식, restore, 보안 경계,
MCP 계약, 설치·업데이트 경로를 바꾸는 제안은 구현 전에 issue에서 범위와 호환성을 먼저 합의한다.
첫 기여에 적당한 작업은 `good first issue`, 도움이 필요한 작업은 `help wanted` label에서 찾는다.

## 질문과 문제 제보

코드를 작성하지 않아도 불편한 점, 설명이 어려운 부분, 화면 문제를 알려 줄 수 있다.
[도움받기](SUPPORT.md)와 [Issues](https://github.com/hyun06000/gil/issues)에서 시작한다.
issue와 PR은 공개되므로 개인 자료를 포함하지 않는다.

- 한국어 또는 영어로 원하는 일, 실제로 일어난 일, 기대한 결과를 적는다.
- 가능하면 OS, 앱 이름과 모드, 설치 경로의 종류(Plugin / 직접 MCP / Companion), 버전을 적는다.
  모르면 모른다고 적어도 된다. 터미널 명령이나 진단 로그는 제보의 필수 조건이 아니다.
- 화면 문제는 도구의 성공 응답과 실제 화면 표시를 구분한다. 그래프가 보였는지,
  fullscreen으로 전환됐는지, 대화를 이어갈 때 남았는지를 관측한 만큼만 적는다.
- 스크린샷은 선택 사항이다. 올리기 전에 대화·사용자 이름·파일 경로·다른 앱 내용을 가린다.

## 변경 제안과 검토

- 문제, 재현 절차, 기대/실제 결과, OS/CPU와 사용한 Host의 모드를 함께 적는다.
- domain 계약은 `spec/`가 정본이다. 구현과 충돌하면 조용히 의미를 바꾸지 말고 먼저 드러낸다.
- 작은 변경 단위로 코드·회귀시험·필요한 문서를 함께 제안한다. 기존 사용자 변경을 섞지 않는다.
- 공개 issue/PR에는 token, 개인 경로, 사용자 대화, 실제 Project의 `.gil`, credential을 넣지 않는다.
  민감한 데이터 대신 최소한의 합성 fixture로 재현한다. 보안 취약점의 상세/악용 절차도 공개하지 않는다.

기여자는 [행동 강령](CODE_OF_CONDUCT.md)을 따른다. 유지관리자는 문제의 범위, 계약과의 일치,
회귀시험, 사용자에게 미치는 영향과 공개 가능한 증거를 검토한다. 큰 의미론·저장 형식·배포 변경은
먼저 제안하고 합의한다. PR을 만드는 것만으로 병합·배포·지원 기한을 약속하지 않는다.

`main` 변경은 작업 브랜치에서 PR을 만들어 검토·검증한 뒤 병합한다. `main` 직접 push,
force push와 보호 규칙 우회는 하지 않는다. 1인 유지관리 중에는 타인의 승인을 필수로 요구하지
않지만 PR과 실행 증거는 남긴다. 2026-09-30 공개 전환 후 관리자에게도 PR과 필수 CI를 요구하는
main 보호를 적용·재조회했다. force push·main 삭제도 금지한다.
[현재 검증](distribution/codex/PREVIEW-2-PUBLICATION-20260930.md)을 따른다.

취약점은 일반 issue/PR에 자세히 쓰지 말고
[비공개 보안 제보](SECURITY.md)를 이용한다.
현재 존재하지 않는 연락처나 응답 기한을 약속하지 않는다.

## 개발과 시험

### 공통 Agent 작업 규칙

OS·설치 방식과 무관한 핵심 작업 지침은 `src/mcp/workflow.md` 한 곳에서 수정한다.
Rust MCP 서버는 이 원문을 컴파일 때 포함하고, Plugin Skill은 같은 원문을 생성 영역에 담는다.
수정 후 `node plugins/gil-companion-prototype/sync-workflow.mjs --write`를 실행한다.
Skill의 생성 영역은 직접 수정하지 않는다. 기본 실행은 파일을 바꾸지 않는 일치 검사다.
macOS·Windows의 Core 시험과 Plugin 시험이 원문과 Skill의 차이를 거절한다.
설치·권한·화면 표시 절차와 기능별 입력 형식은 달라도 Interview·Verify·배움·종료 규칙은 같다.
연결된 도구 schema와 프로젝트 형식을 기준으로 동작하며 OS 이름으로 기능을 추측하지 않는다.
설치본에 반영하려면 두 배포를 각각 갱신해야 한다. 소스 변경은 기존 설치본을 갱신하지 않는다.

현재 검증한 제작 환경은 macOS arm64, Rust 1.97.1, Node 22 이상이다. Node는 UI 제작과 비교시험용이며
native Plugin 설치본의 실행 의존성은 아니다. 새 환경의 필요 의존성·지원 범위는 별도 확인한다.

```sh
npm ci --prefix mcp-app
node mcp-app/build.mjs
cargo test --locked -p gil
cargo build --locked -p gil --all-targets
```

UI 빌드는 Plugin의 생성 HTML을 갱신한다. 의도하지 않은 차이는 포함하지 않는다. JS 회귀시험:

```sh
npm ci --prefix plugins/gil-companion-prototype
node --test ui/layout.test.mjs mcp-app/*.test.mjs plugins/gil-companion-prototype/*.test.mjs
node --test distribution/codex/*.test.mjs distribution/compliance/notices.test.mjs
```

OS마다 하나의 사용자 설치물을 만드는 제품 빌드(`tracking-policy,exploration-flow,visual-authoring,product-safety`,
macOS arm64·Linux x64)의 기능 대응표·새 시작 선택 계약·제작·검증 절차는
[distribution/product/README.md](distribution/product/README.md)에 있다. 기본 Core의 성공은 그 조합의 성공이 아니며,
조건부 컴파일로 빠지는 시험은 `tools/ci/expect-tests.mjs`로 건수를 확인한다.
`node --test distribution/product/*.test.mjs`는 합성 입력으로 포장 계약만 검사하고 어떤 산출물도 실행하지 않는다.

실제 Project 조작 시험은 독립 임시 폴더에서 한다. GIL 자체 source 저장소에 `gil start`를 실행하거나
실제 사용자 기록을 시험 데이터로 쓰지 않는다. native MCP/화면 인수는
[NATIVE-ACCEPTANCE](mcp-app/NATIVE-ACCEPTANCE.md)와 [ACCEPTANCE](mcp-app/ACCEPTANCE.md)를 따른다.

GIL은 Host 훅을 설치하지 않는다. 선택한 GIL 프로젝트의 단계별 MCP 응답과 공통 지침으로 파일 작업을
안내하며 무관한 세션의 도구 호출에는 관여하지 않는다. 기존 훅의 정리는 [훅 제거 계약](distribution/codex/WRITE-GUARD.md)을
따른다. `automatic_guard` 시험은 구형 훅의 무동작·정확한 제거·일반 세션 비간섭을 검사한다.
`write_guard`의 explicit inspect/run은 개발자가 직접 실행하는 정책·macOS sandbox 회귀 도구이며
설치된 Host 보호나 실제 화면 인수를 뜻하지 않는다. 기존 OS·프로필 검사 범위를 유지한다.

PR CI는 기존 필수 check(`macos-arm64-preview`)와 macOS·Windows x64 기능 프로필 검사를 유지한다. 2026-11-12부터
Windows ARM64 native job, Windows Companion 빌드·검토 묶음, 런처/runtime-update 통합 검사는 PR을 막지 않는다
(단일 실행 파일 결정; `u2-capability-probe`는 수동 실행만 남는다). 같은 PR의
이전 실행만 취소하며 수동 실행은 취소하지 않는다. 같은 기능 조합의 Cargo 검사를 연속 배치하여
프로필 전환 재빌드를 줄인다. Rust 프로필과 무관한 Windows 설치 대상 감지는 CPU별 기본 프로필에서
모든 케이스를 한 번 실행한다. 네이티브 프로토콜 검사는 runtime-testbed 빌드 전의 제품 프로필을 쓴다.

의존성 캐시 키에는 Rust 버전·OS·CPU·프로필·lockfile·workflow/정리 스크립트 해시를 넣으며 소스 커밋은
넣지 않는다. 정확한 캐시가 있으면 모든 검사는 다시 수행하되 정리·재업로드는 생략한다. 캐시가 없거나
이전 키만 있으면 검증·산출물 업로드 뒤 workspace 출력만 제거하고 새 키를 저장한다. 명시적 `--target`
빌드도 별도로 정리하여 의존성 출력만 남긴다. 의존성·CI 입력이 main에 병합될 때 기준 캐시를 갱신한다.
`node --test tools/ci/*.test.mjs`는 키 안정성·프로필 순서·실제 Cargo 정리/의존성 보존을 검사한다.
한 기능 프로필에서만 컴파일되는 통합 시험은 `node tools/ci/expect-tests.mjs <최소 건수> cargo test …`로
실행한다. 조건부 컴파일로 `running 0 tests`가 된 실행은 통과로 세지 않는다.
캐시 적중은 시험 성공이 아니다. 최초 캐시 생성과 GitHub runner 배정 대기는 여전히 시간이 든다.

Chain workflow job은 CI에서만 `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, `CARGO_INCREMENTAL=0`으로
dev·test 빌드의 디버그 정보와 증분 상태를 줄인다. 최적화·assertion·overflow·panic 설정, release 프로필,
시험 목록·필터·실패 판정은 같다. 역추적의 파일·줄은 남고 디버거용 변수 정보만 빠진다. 디버그 정보 값은
캐시 복원 접두사에 들어가 다른 값의 의존성 캐시를 섞지 않는다. 측정·검증 범위 대응은
[tools/ci/CHAIN-CORE-TIMING.md](tools/ci/CHAIN-CORE-TIMING.md)에 있고, job 로그는
`node tools/ci/job-timing.mjs <job.log>`로 대기 외의 시간을 겹치지 않는 범주로 나눈다.

Companion을 변경하면 해당 package의 시험과 실제 플랫폼 검수를 추가한다. `gil` 시험 성공을
Tauri 포함 workspace 전체 성공이라고 부르지 않는다. 시험마다 실행한 명령, 통과/실패/미실행,
첫 실패와 재실행을 구분한다. protocol 성공은 화면 표시의 증거가 아니다.

저장소 전체에는 기존 수동 formatting이 남아 있다. 기능 변경과 무관한 전체 `cargo fmt`를 섞지 않는다.
`git diff --check`로 whitespace를 확인하고 필요한 범위만 수정한다.

## 배포·공개 준비

현재 source는 MIT LICENSE로 공개한다. 기여할 코드·fixture·이미지의 권한과 외부 의존성 고지를
확인한다. 별도 CLA나 라이선스 변경 정책을 이 문서로 새로 정하지 않는다.

서명되지 않은 개발 preview는 정식 출시물이 아니다. source 공개, GitHub CI artifact 공유,
marketplace 게시를 구분하며 [오픈소스 공개 준비 게이트](spec/GIL_Open_Source_Readiness_v0.1.md)를
정식 출시 전에 닫는다. 비밀·서명 키는 source, 공개 로그 또는 artifact에 포함하지 않는다.
첫 unsigned 시험판은 별도 승인된 제한 채널이며 [배포 계약](distribution/codex/RELEASE-macos.md)을
따른다. 친구·테스터의 unsigned 인수를 서명·공증된 일반 공개판 통과로 표시하지 않는다.

### Headless MCP runner

Start the stdio server with `GIL_MCP_DISPLAY=headless gil mcp --serve` for a runner without an App renderer.
After direct creation or reconnection, follow `structuredContent.next_action` (the recorded next action or wait).
Tracked-scope preparation and plan approvals retain their existing human approval requirements; going back after a failure (`gil_revisit`) waits for no person (2026-12-11).
Omitting the environment setting keeps the desktop Monitor handoff.
