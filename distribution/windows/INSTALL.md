# Windows 11 x64에 GIL 설치하기

Windows 11 x64(빌드 22000 이상)에서 Codex 또는 Claude Desktop을 한 번 실행해 두세요.
둘 다 사용한다면 두 앱을 각각 한 번 열어 주세요.

## 에이전트에게 맡기기

로컬 명령을 실행할 수 있는 에이전트에게 아래 한 줄을 보내세요.

```text
https://raw.githubusercontent.com/hyun06000/gil/main/INSTALL.md 를 읽고 GIL을 설치해 줘.
```

[에이전트 설치 절차](../../INSTALL.md)는 WinGet의 Microsoft Store 소스를 사용합니다.
로그인이나 약관 확인이 필요하면 직접 Store에서 설치를 마치세요.
이미 Store 앱을 설치했다면 다시 받지 않고 등록 상태부터 확인합니다.

## 직접 설치하기

1. [Microsoft Store에서 gil-companion 설치](https://apps.microsoft.com/detail/9PFWKW0PPZ68)를 누르세요.
   시작 메뉴에서 열리는 한영 안내 화면은 닫아도 됩니다. Monitor는 연결한 앱의 대화에 표시됩니다.
2. 작업을 저장하고 Codex와 Claude Desktop을 종료하세요. Claude는 트레이 아이콘에서 **종료**를 선택하세요.
3. 일반 PowerShell 창에서 정식 패키지인지 확인하세요.

```powershell
Get-AppxPackage -Name 'DavidSang-hyunPark.gil-companion' | Format-List PackageFamilyName, Version, Architecture, SignatureKind, Status, IsDevelopmentMode
```

`DavidSang-hyunPark.gil-companion_vtaekm6pzhe1y`, `X64`, `Store`, `Ok`, `False`를 확인하세요.
결과가 없거나 다르면 중단하세요. 테스트판 `GIL.Dev`나 구형 `gil.exe`가 남아 있다면
먼저 [기존 설치 확인 절차](../../INSTALL.md)를 따르세요. 임의로 파일을 지우거나 보안 설정을 바꾸지 마세요.

**등록과 확인**

다음 명령을 한 줄씩 실행하세요. `0.3.6.0`에서 첫 결과는 `gil 0.3.6`입니다.
Store에서 `0.3.8.0`을 설치한 경우에는 첫 결과가 `gil 0.2.1-preview.37`이어야 합니다.
패키지 번호와 Core 버전이 위 조합과 맞으면 `install`로 감지된 앱의 설정에 GIL을 등록하고 `doctor`로 확인하세요.

```powershell
& "$env:LOCALAPPDATA\Microsoft\WindowsApps\gil.exe" --version
& "$env:LOCALAPPDATA\Microsoft\WindowsApps\gil.exe" install
& "$env:LOCALAPPDATA\Microsoft\WindowsApps\gil.exe" doctor
```

| 결과 | 다음 단계 |
|---|---|
| `binary: OK … [store]`와 사용하는 앱의 `OK` | 앱을 다시 시작하고 새 대화를 여세요. |
| `PENDING` | Claude를 트레이에서 종료하고 등록을 기다리세요. 다시 열기 전에 `doctor`를 실행하세요. 10분이 지나 시간 초과되면 닫은 채 `install`을 다시 실행하세요. |
| `NOT_INSTALLED` | 사용할 앱이라면 한 번 실행하고 완전히 종료한 뒤 다시 등록하세요. 사용하지 않는 앱은 건너뛰세요. |
| `MISSING` | 설정 폴더는 있지만 등록되지 않았습니다. `install` 결과를 확인하세요. |
| `STALE`, `ERROR` 또는 별칭 실행 실패 | 기존 등록 경로와 Windows의 앱 실행 별칭에서 `gil.exe`가 어느 앱에 연결됐는지 확인하세요. 강제로 교체하지 마세요. |

## 실제 연결 확인

Codex 또는 Claude Desktop의 Claude Code 탭에서 아래 요청을 보내세요.

> gil MCP 서버의 gil_help를 인자 {}로 한 번 호출하고 성공 여부를 알려줘. 프로젝트나 파일은 변경하지 마.

`ok: true`와 `exit_code: 0`이면 도구 호출이 성공했습니다. 두 앱을 쓰면 각각 확인하세요.
Monitor도 확인하려면 기존 GIL 프로젝트를 선택하고 에이전트에게 Monitor를 열어 달라고 요청하세요.
채팅 안에 카드가 보이면 **모니터 펼치기**로 전체 화면을 열 수 있습니다. 자동 전환 여부는 앱에 따라 다릅니다.

## 업데이트와 제거

- **업데이트**는 Microsoft Store 라이브러리에서 확인하세요. 실행 중인 앱을 종료한 뒤 업데이트하고
  다시 열어 버전과 연결을 확인하세요.
- **제거**할 때는 두 앱을 완전히 닫고 먼저 아래 명령으로 GIL 등록을 해제하세요.

```powershell
& "$env:LOCALAPPDATA\Microsoft\WindowsApps\gil.exe" uninstall
```

등록했던 앱에 `REMOVED`가 표시됐는지 확인한 뒤 **설정 → 앱 → 설치된 앱 → gil-companion → 제거**를 선택하세요.
프로젝트 파일, `.gil` 기록, `%LOCALAPPDATA%\GIL` 아래 프로젝트 기록과 Monitor 연결 정보, 설정 백업은 남습니다.
자세한 내용은 [개인정보 처리방침](../../PRIVACY.md)을 참고하세요.

## 기존 GIL 훅 확인

Store 설치에는 훅이 필요 없습니다. 구형 Companion을 썼다면 [owner.15 당시 훅 확인 절차](https://github.com/hyun06000/gil/blob/244f8de58ec0830f3893adb3390cd7c1415f9048/distribution/windows/INSTALL.md#기존-gil-훅-확인)에서
적용 버전을 확인하세요. 다른 앱의 훅이나 설정 전체를 삭제하지 마세요.
