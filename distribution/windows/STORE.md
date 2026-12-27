# Microsoft Store 배포와 검증

[gil-companion](https://apps.microsoft.com/detail/9PFWKW0PPZ68) (`9PFWKW0PPZ68`)은 Windows 11 x64용 MSIX다.
[사용자 설치 안내](INSTALL.md)와 [에이전트 절차](../../INSTALL.md)는 같은 Store 제품을 사용한다.

## 공개 설치본에서 확인한 범위

Windows 11 Home x64 빌드 26300 한 대에서 테스트 패키지와 테스트 인증서를 제거한 뒤
**Microsoft Store 앱으로** 설치했다. 패키지는 `0.3.6.0 / X64 / Store / Ok / False`
(마지막은 `IsDevelopmentMode`), 실행 별칭은 `gil 0.3.6`이었다.
`gil install` 이후 `gil doctor`에서 binary, claude-desktop, codex 모두 `OK`였다.

| 앱 | 사용자가 직접 확인한 결과 |
|---|---|
| Claude Desktop | `gil_help` 성공, 기존 프로젝트 유지, 채팅 안 Monitor와 전체 화면 전환 |
| Codex | `gil_help` 성공, 기존 프로젝트 유지, 채팅 안 Monitor에서 자동 전체 화면 전환 |

이 PC에서는 Smart App Control이 꺼져 있었다. WinGet을 통한 새 설치, Smart App Control이 켜진 PC,
최소 빌드, ARM64, 다음 Store 버전으로의 업데이트는 이 확인 범위에 포함되지 않는다.
테스트 서명 패키지의 WACK 결과는 별도다.

## 실행과 저장 범위

- [manifest](msix/AppxManifest.xml)의 최소 빌드는 22000이다. 시작 메뉴는 `gil-start.exe`의 한영 안내를 연다.
  `runFullTrust`로 실행하는 Win32 CLI는 사용자 권한으로 동작한다. [등록 코드](../../src/install/mod.rs)는
  `%LOCALAPPDATA%\Microsoft\WindowsApps\gil.exe`와 인자 `mcp --serve`를 사용한다.
- 파일 가상화는 패키지 전체에서 유지하고 `unvirtualizedResources`로 아래 네 폴더만 제외한다.
  [설정 경로 탐색](../../src/install/paths.rs)에서 감지한 Claude 설정의 `mcpServers.gil`과
  Codex의 `%USERPROFILE%\.codex\config.toml` 내 GIL 등록을 관리한다. 기본 Codex 경로는 AppData 밖에 있다.

| 예외 폴더 | 용도 |
|---|---|
| `%APPDATA%\Claude` | 일반 Claude Desktop의 `claude_desktop_config.json`과 안전한 저장에 필요한 인접 파일 |
| `%LOCALAPPDATA%\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Claude` | 패키지 캐시를 쓰는 Claude의 동일 설정과 인접 파일 |
| `%LOCALAPPDATA%\Claude-Data\anthropicpbc.claude_fnn82j28hfe8t` | 실기기에서 확인한 Claude의 동일 설정과 인접 파일 |
| `%LOCALAPPDATA%\GIL` | `project-state-v1` 프로젝트 기록, `monitor-bindings-v1` 연결 정보와 설치 로그 |

`gil uninstall`은 GIL 등록을 해제한다. OS에서 패키지를 제거한 뒤에도 프로젝트, 연결 정보와 설정 백업은 남는다.
레지스트리 가상화는 기본값을 유지한다. [개인정보 처리방침](../../PRIVACY.md)도 참고한다.

## 다음 버전 준비

1. Partner Center 제품 ID와 GitHub Actions 변수 `GIL_MSIX_IDENTITY_NAME`, `GIL_MSIX_PUBLISHER`,
   `GIL_MSIX_PUBLISHER_DISPLAY_NAME`을 대조한다. [빌드 스크립트](msix/build-msix.ps1)는 manifest에 이 값을 넣는다.
2. [수동 Windows MSIX 작업](../../.github/workflows/windows-msix.yml)에서 대상 커밋과 `X.Y.Z`를 선택한다.
   검증만 하려면 `verify_only`, 제출 후보가 필요하면 `build_store_package`만 선택한다.
   태그나 GitHub Release 없이 `X.Y.Z.0` 패키지를 준비할 수 있다.
3. 검증 결과, 패키지 ID·버전과 해시를 확인한다. `prepare_device_test`는 별도 테스트 서명본이다.
   제출 파일은 `gil-msix-store-upload-<버전>` 아티팩트의 미서명 `gil-store-upload.msix`다.
4. Partner Center 제출과 게시는 별도 작업이다. 제출 시 지원 연락처, 권한 사유, 테스트 범위와 개인정보 처리방침을 확인한다.
   Store가 서명한다. 게시 후 실제 Store 설치본을 [확인](TESTER-CHECK.md)하고 공개 버전을 갱신한다.
