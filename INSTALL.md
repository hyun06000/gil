# GIL 설치 지침 (AI 에이전트용)

먼저 운영체제와 프로세서를 확인하고 해당 절차 하나를 따른다. 설치·업데이트 요청이 이미 승인됐다면
같은 승인을 다시 묻지 않는다. 파일 준비만 요청받았다면 앱 등록과 기존 설치 교체는 하지 않는다.

| 환경 | 설치 경로 |
|---|---|
| macOS Apple Silicon (M 계열) | **[Mac 시험판 설치 안내](distribution/codex/INSTALL.md)** — `0.2.1-preview.37`, Codex 플러그인 또는 Claude Desktop 직접 등록 |
| Linux x86-64 (glibc 2.39 이상) | 아래 **Linux** 절 — `0.2.1-preview.37`, Codex 자동 등록 |
| Windows 11 x64 (빌드 22000 이상) | 아래 **Windows** 절 — [Microsoft Store의 gil-companion](https://apps.microsoft.com/detail/9PFWKW0PPZ68), Claude Desktop·Codex 직접 등록 |
| Windows 10, Windows ARM64, Intel Mac, Linux ARM | 이 안내의 지원 범위 밖이다. 설치하지 않고 이유를 알린다 |

## Windows

현재 사용자의 **Windows PowerShell**에서 진행한다. WSL 안의 Linux 설치로 대체하지 않는다.
관리자 권한, 보안 설정 변경, 인증서 추가, `install.ps1`, GitHub의 이전 exe나 테스트 MSIX는 사용하지 않는다.

### 1. 환경과 기존 설치 확인

```powershell
Get-CimInstance Win32_OperatingSystem | Select-Object Caption, BuildNumber, OSArchitecture
Get-CimInstance Win32_Processor | Select-Object Architecture
Get-AppxPackage -Name 'GIL.Dev' | Select-Object Name, Version
Get-Command gil -All -ErrorAction SilentlyContinue | Select-Object CommandType, Source
Get-AppxPackage -Name 'DavidSang-hyunPark.gil-companion' | Select-Object PackageFamilyName, Version, Architecture, SignatureKind, Status, IsDevelopmentMode
```

Windows 11 x64(CPU Architecture `9`)에서만 진행한다. `GIL.Dev`, `%LOCALAPPDATA%\Microsoft\WindowsApps\gil.exe` 이외의 `gil` 또는
출처가 불명확한 기존 설치가 있으면 충돌을 알리고 중단한다. 기존 설치나 프로젝트는 삭제하지 않는다.
이미 정상적인 Store 패키지가 있으면 설치를 건너뛰고 3단계로 간다.

### 2. Store 패키지가 없을 때만 설치

WinGet이 있으면 [Microsoft Store](https://apps.microsoft.com/detail/9PFWKW0PPZ68) 제품 ID로 설치한다.

```powershell
winget install --id 9PFWKW0PPZ68 --source msstore --disable-interactivity
```

WinGet이 없거나 동의·로그인 등으로 진행되지 않으면 사용자에게 위 Store 링크를 열어
**gil-companion** 설치를 완료하도록 안내한다. 약관에 대신 동의하지 않는다.
설치가 끝나면 1단계의 패키지 조회를 다시 실행한다. Store가 차단되어 있으면 사유를 알리고 멈춘다.

### 3. 서명과 실행 별칭 확인 후 등록

패키지 패밀리가 `DavidSang-hyunPark.gil-companion_vtaekm6pzhe1y`이고
`X64 / Store / Ok / False`인지 확인한다. 누락·불일치 시 실행하지 않는다.
아래 명령은 **한 줄씩** 실행한다. Store 패키지 버전과 실행 별칭의 Core 버전은 따로 확인한다.
`0.3.6.0`은 `gil 0.3.6`이다. Store가 `0.3.8.0`을 제공하는 경우에는 `gil 0.2.1-preview.37`이 정상이다.
해당 조합과 첫 `doctor`의 `binary: OK` 및 `[store]`를 확인한 뒤에만 등록한다.

```powershell
& "$env:LOCALAPPDATA\Microsoft\WindowsApps\gil.exe" --version
& "$env:LOCALAPPDATA\Microsoft\WindowsApps\gil.exe" doctor
```

첫 검사에서 앱이 `MISSING`이면 미등록 상태로 종료 코드가 0이 아닐 수 있다. 이때는 아래 등록을 진행한다.
`install`은 감지한 Claude Desktop과 Codex **모두**에 등록한다. 이미 필요한 등록이 모두 `OK`면 생략한다.
한 앱만 변경하도록 요청받았고 다른 앱까지 변경될 수 있으면 그대로 진행하지 않는다.
기존 등록 충돌이나 `STALE`·`ERROR`가 있으면 변경 전에 중단하고 원인을 알린다. 임의로 `--replace`를 쓰거나 설정 파일을 편집하지 않는다.

```powershell
& "$env:LOCALAPPDATA\Microsoft\WindowsApps\gil.exe" install
```

- Claude가 `PENDING`이면 사용자가 작업을 저장하고 트레이에서 Claude Desktop을 완전히 종료해야 한다.
  도우미가 등록할 때까지 기다린다. 10분이 지나 시간 초과됐다면 Claude를 닫은 채 `install`을 다시 실행한다.
- `NOT_INSTALLED`는 해당 앱의 설정 폴더가 없다는 뜻이다. 사용할 앱이면 한 번 실행하고 완전히 종료한 뒤 다시 등록한다.
  쓰지 않는 앱은 건너뛴다.

### 4. 등록 결과와 실제 연결 구분

```powershell
& "$env:LOCALAPPDATA\Microsoft\WindowsApps\gil.exe" doctor
```

`binary: OK … [store]`와 사용할 앱별 `OK`를 확인한다. `MISSING`이나 대기·오류 상태는 등록 완료로 보고하지 않는다.
앱을 다시 시작하고 새 대화에서 `gil_help`를 `{}`로 호출해야 실제 MCP 연결을 확인할 수 있다.
설치 확인을 위해 프로젝트를 만들지 않는다. Monitor 표시는 사용자가 화면에서 따로 확인한다.
설정 내용이나 개인 경로를 노출하지 않고 버전·등록 결과·남은 단계를 알린 뒤 여기서 끝낸다.

## Mac·Linux 시험판 공통 사항

Mac 설치 안내에는 고정 다운로드 주소,
파일 무결성 확인 값(SHA-256), 기존 설치 교체·이전 버전 복구·실패 대응을 함께 둔다.
새 시험판에서는 실패한 시도를 닫은 뒤 모델이 `gil_revisit`으로 직접 되돌아가며 사람의 승인을 기다리지 않는다.
바뀌는 파일은 먼저 보존하고 Monitor는 그 내용을 읽기 전용으로 보여 준다. 새 프로젝트는 Survey에서 사용자에게 데이터와 코드의 배경을 묻고 Explore에서 입력을 살펴본 뒤 계획을 세운다. Self가 이전 판단의 핵심 수치와 출처, 서로 다른 설명, 아직 달성하지 못한 목표를 다음 작업에 전달한다. 새 기록을 열려면 형식 13을 지원하는 버전이 필요하다. 기존 프로젝트는 자동 변환하지 않는다.
새 빈 테스트 폴더를 권장하며 기존 체인은 자동 전환하지 않는다. 실제 필드 테스트는 사용자가 진행한다.
[변경·검증 기록](distribution/codex/PREVIEW-37-PUBLICATION-20261227.md)을 참고한다.

## macOS

macOS Apple Silicon은 아직 Plugin/archive 채널이다. [상세 통합 안내](distribution/INSTALL-GUIDE.md)의 macOS 절을 따른다.

## Linux

Linux x86-64 시험판은 macOS 시험판과 같은 버전·같은 기능이다. Claude Desktop은 Linux에 없으므로 Codex에 등록되고,
다른 MCP 앱은 `~/.local/share/gil/bin/gil`과 인자 `mcp --serve`를 사용자가 직접 등록한다.
관리자 권한을 쓰지 않고 운영체제 보안 설정을 바꾸지 않는다. `ldd --version`으로 glibc가 2.39 이상인지 먼저 확인하고,
낮으면 설치하지 않고 멈춘다. Linux Monitor는 업데이트 피드를 조회하지 않는다.
업데이트할 때도 아래 절차로 새 파일을 확인하고 설치한다. 기존 프로젝트와 이전 배포 파일은 보관한다.

```sh
(
set -eu
work=$(mktemp -d "$HOME/gil-download.XXXXXXXX")
cd "$work"
curl --proto '=https' --proto-redir '=https' -fLO https://github.com/hyun06000/gil-marketplace/releases/download/v0.2.1-preview.37/gil-linux-x64-0.2.1-preview.37.tar.gz
echo "39adc35a60cea1cb20460d8f8b58591fe61c9ac5f45ee8fa1ab3b4a3016c0599  gil-linux-x64-0.2.1-preview.37.tar.gz" | sha256sum -c -
mkdir gil-linux-x64
tar -xzf gil-linux-x64-0.2.1-preview.37.tar.gz -C gil-linux-x64
./gil-linux-x64/bin/gil install
~/.local/share/gil/bin/gil --version
~/.local/share/gil/bin/gil doctor
)
```

체크섬이 맞지 않으면 실행하지 않고 멈춘다. 설치 후 `gil 0.2.1-preview.37`과 Codex 등록 상태를 확인한 뒤 Codex를 다시 시작한다. 기존 설치 교체, 제거와 실패 대응은
[Linux 설치 안내](distribution/linux/INSTALL-preview.md)를 따른다.
