# GIL 설치 지침 (AI 에이전트용)

먼저 운영체제와 프로세서를 확인하고 해당 절차 하나를 따른다. 설치·업데이트 요청이 이미 승인됐다면
같은 승인을 다시 묻지 않는다. 파일 준비만 요청받았다면 앱 등록과 기존 설치 교체는 하지 않는다.

| 환경 | 설치 경로 |
|---|---|
| macOS Apple Silicon (M 계열) | **[Mac 시험판 설치 안내](distribution/codex/INSTALL.md)** — `0.2.1-preview.33`, Codex 플러그인 또는 Claude Desktop 직접 등록 |
| Windows 10/11 x64 | **공사 중** — 새로 설치하지 않는다. 이미 `v0.3.2`를 설치한 PC의 업데이트·점검·제거만 아래 절차를 따른다 |
| Intel Mac / Windows ARM64 | 이 문서의 설치 파일을 사용하지 않는다 |

Windows 배포는 공사 중이다. Windows 사용자가 새 설치를 요청하면 Windows 판은 공사 중이라 지금은 설치할 수 없다고
알리고 멈춘다. 아래 PowerShell 절차를 새 설치에 쓰지 않는다.
Mac 사용자는 아래 PowerShell 절차를 실행하지 않는다. Mac 설치 안내에는 고정 다운로드 주소,
파일 무결성 확인 값(SHA-256), 기존 설치 교체·이전 버전 복구·실패 대응을 함께 둔다.
새 시험판에서는 실패한 시도를 닫은 뒤 모델이 `gil_revisit`으로 직접 되돌아가며 사람의 승인을 기다리지 않는다.
바뀌는 파일은 먼저 보존하고 Monitor는 그 내용을 읽기 전용으로 보여 준다. 탐색형 체인과 저장 형식 범위 4–7은 그대로다.
새 빈 테스트 폴더를 권장하며 기존 체인은 자동 전환하지 않는다. 실제 필드 테스트는 사용자가 진행한다.
[변경·검증 기록](distribution/codex/PREVIEW-33-PUBLICATION-20261211.md)을 참고한다.

## Windows (공사 중 — 이미 설치한 PC 관리용)

이 절은 `v0.3.2`가 이미 설치된 PC에서 사용자가 업데이트·점검·제거를 요청한 경우에만 쓴다.

목표: 이 PC의 Claude Desktop(Claude Code 탭)과 Codex에 GIL 도구 서버 `gil`을 등록한다.
관리자 권한은 필요 없다. 보안 설정·실행 정책·registry는 바꾸지 않는다.
실행 전 설치 대상을 짧게 알리고, 기존 설치의 교체가 요청 범위 밖이면 교체 승인을 받는다.

이미 설치한 사람이 직접 업데이트하려면 PowerShell에 한 줄을 붙여 넣는다. 아래 단계와 같은 일을 한다.

```powershell
irm https://raw.githubusercontent.com/hyun06000/gil/main/install.ps1 | iex
```

## 단계 (PowerShell)

1. 폴더를 만든다.
   ```powershell
   New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\Programs\gil"
   ```

2. 실행 파일과 체크섬을 내려받는다. 실행 중인 `gil.exe`를 덮어쓰지 않도록 임시 이름으로 받는다.
   ```powershell
   Invoke-WebRequest "https://github.com/hyun06000/gil/releases/latest/download/gil-x86_64-pc-windows-msvc.exe" -OutFile "$env:LOCALAPPDATA\Programs\gil\gil-new.exe"
   Invoke-WebRequest "https://github.com/hyun06000/gil/releases/latest/download/checksums.txt" -OutFile "$env:LOCALAPPDATA\Programs\gil\checksums.txt"
   ```

3. 체크섬을 검증한다. `checksums.txt`의 `gil-x86_64-pc-windows-msvc.exe` 줄과
   `(Get-FileHash "$env:LOCALAPPDATA\Programs\gil\gil-new.exe" -Algorithm SHA256).Hash`를 비교한다.
   다르면 `gil-new.exe`를 삭제하고 중단한다.

4. 등록한다. 실행 파일이 자신을 `gil.exe`로 옮기고(이전 판은 이름만 바꿔 보존) 두 Host 설정에 `gil` 항목을 쓴다.
   ```powershell
   & "$env:LOCALAPPDATA\Programs\gil\gil-new.exe" install
   Remove-Item "$env:LOCALAPPDATA\Programs\gil\gil-new.exe"
   ```

5. 점검한다.
   ```powershell
   & "$env:LOCALAPPDATA\Programs\gil\gil.exe" doctor
   ```

## 완료 조건

`doctor`의 종료 코드가 0이고, 이 PC에 설치된 Host마다 `OK`가 출력된다. 설치되지 않은 Host는 `NOT_INSTALLED`이며 오류가 아니다.

```text
binary: OK C:\Users\name\AppData\Local\Programs\gil\gil.exe (v0.3.2)
claude-desktop: OK
codex: OK
```

`claude-desktop: PENDING …`은 Claude Desktop이 실행 중이어서 도우미가 종료를 기다리는 상태다.
사용자가 Claude Desktop을 트레이에서 완전히 종료하면 도우미가 등록을 마치고 `install-log.txt`에 결과를 남긴다.
그 뒤 `doctor`를 다시 실행하면 `OK`가 된다. Claude Desktop 안에서 실행 중인 에이전트는 자기 앱을 종료할 수 없으므로 사용자에게 종료를 요청한다.

## 마지막 안내

사용자에게 Claude Desktop(트레이 아이콘에서 완전 종료)과 Codex를 다시 시작하라고 알린다. 재시작 전에는 도구가 보이지 않는다.
설치가 끝나면 새 대화에서 빈 테스트 폴더를 선택하고 “지금 폴더에서 GIL 프로젝트를 시작해 줘”라고 말해 Monitor가 보이는지 확인한다.

## 실패하면

출력 전문을 사용자에게 보여준다. 설정 파일을 직접 수정하지 않는다. `STALE`이면 `install`을 다시 실행한다.
`gil` 항목이 GIL이 아닌 다른 명령을 가리키면 `install`은 그 항목을 건드리지 않고 보고한다. 사용자가 교체를 원할 때만 `install --replace`를 쓴다.

## 업데이트

같은 단계를 다시 실행한다. 경로가 고정이라 재등록은 필요 없다. 열려 있는 대화는 이전 판을 계속 쓰고, 새 연결부터 새 판을 쓴다.

## 제거

```powershell
& "$env:LOCALAPPDATA\Programs\gil\gil.exe" uninstall
```

두 설정에서 `gil` 항목만 제거한다. 실행 파일까지 지우려면 `uninstall --remove-binary` 뒤 폴더를 삭제한다.
Project 폴더와 `.gil` 기록은 지우지 않는다.

## macOS

macOS Apple Silicon은 아직 Plugin/archive 채널이다. [상세 통합 안내](distribution/INSTALL-GUIDE.md)의 macOS 절을 따른다.
