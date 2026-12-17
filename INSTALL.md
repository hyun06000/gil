# GIL 설치 지침 (AI 에이전트용)

먼저 운영체제와 프로세서를 확인하고 해당 절차 하나를 따른다. 설치·업데이트 요청이 이미 승인됐다면
같은 승인을 다시 묻지 않는다. 파일 준비만 요청받았다면 앱 등록과 기존 설치 교체는 하지 않는다.

| 환경 | 설치 경로 |
|---|---|
| macOS Apple Silicon (M 계열) | **[Mac 시험판 설치 안내](distribution/codex/INSTALL.md)** — `0.2.1-preview.35`, Codex 플러그인 또는 Claude Desktop 직접 등록 |
| Linux x86-64 (glibc 2.39 이상) | 아래 **Linux** 절 — `0.2.1-preview.35`, Codex 자동 등록 |
| Windows | 별도 MSIX 앱으로 배포할 예정이다. 이 문서로 설치하지 않는다 |
| Intel Mac, Linux ARM | 지원하지 않는다 |

Windows 사용자가 설치를 요청하면 Windows 판은 별도 앱으로 나올 예정이라 지금은 이 문서로 설치할 수 없다고 알리고 멈춘다.
Mac 설치 안내에는 고정 다운로드 주소,
파일 무결성 확인 값(SHA-256), 기존 설치 교체·이전 버전 복구·실패 대응을 함께 둔다.
새 시험판에서는 실패한 시도를 닫은 뒤 모델이 `gil_revisit`으로 직접 되돌아가며 사람의 승인을 기다리지 않는다.
바뀌는 파일은 먼저 보존하고 Monitor는 그 내용을 읽기 전용으로 보여 준다. 새 프로젝트는 Survey에서 사용자에게 데이터와 코드의 배경을 묻고 Explore에서 입력을 살펴본 뒤 계획을 세운다. Self가 관측 근거와 기억, 이전 검증에서 남은 문제를 보여 준다. 새 기록은 형식 13을 사용하며 이전 버전으로 열 수 없다. 기존 프로젝트는 자동 변환하지 않는다.
새 빈 테스트 폴더를 권장하며 기존 체인은 자동 전환하지 않는다. 실제 필드 테스트는 사용자가 진행한다.
[변경·검증 기록](distribution/codex/PREVIEW-35-PUBLICATION-20261217.md)을 참고한다.

## macOS

macOS Apple Silicon은 아직 Plugin/archive 채널이다. [상세 통합 안내](distribution/INSTALL-GUIDE.md)의 macOS 절을 따른다.

## Linux

Linux x86-64 시험판은 macOS 시험판과 같은 버전·같은 기능이다. Claude Desktop은 Linux에 없으므로 Codex에 등록되고,
다른 MCP 앱은 `~/.local/share/gil/bin/gil`과 인자 `mcp --serve`를 사용자가 직접 등록한다.
관리자 권한을 쓰지 않고 운영체제 보안 설정을 바꾸지 않는다. `ldd --version`으로 glibc가 2.39 이상인지 먼저 확인하고,
낮으면 설치하지 않고 멈춘다.

```sh
mkdir -p ~/gil-download && cd ~/gil-download
curl -fLO https://github.com/hyun06000/gil-marketplace/releases/download/v0.2.1-preview.35/gil-linux-x64-0.2.1-preview.35.tar.gz
echo "66bb9e1c7deb88d5872b978fae67bd81ad9692838614aa4fcb14172887502162  gil-linux-x64-0.2.1-preview.35.tar.gz" | sha256sum -c -
mkdir gil-linux-x64 && tar -xzf gil-linux-x64-0.2.1-preview.35.tar.gz -C gil-linux-x64
./gil-linux-x64/bin/gil install
~/.local/share/gil/bin/gil doctor
```

체크섬이 맞지 않으면 실행하지 않고 멈춘다. 설치 후 Codex를 다시 시작한다. 기존 설치 교체, 제거와 실패 대응은
[Linux 설치 안내](distribution/linux/INSTALL-preview.md)를 따른다.
