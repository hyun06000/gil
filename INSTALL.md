# GIL 설치 지침 (AI 에이전트용)

먼저 운영체제와 프로세서를 확인하고 해당 절차 하나를 따른다. 설치·업데이트 요청이 이미 승인됐다면
같은 승인을 다시 묻지 않는다. 파일 준비만 요청받았다면 앱 등록과 기존 설치 교체는 하지 않는다.

| 환경 | 설치 경로 |
|---|---|
| macOS Apple Silicon (M 계열) | **[Mac 시험판 설치 안내](distribution/codex/INSTALL.md)** — `0.2.1-preview.33`, Codex 플러그인 또는 Claude Desktop 직접 등록 |
| Windows | 별도 MSIX 앱으로 배포할 예정이다. 이 문서로 설치하지 않는다 |
| Intel Mac | 지원하지 않는다 |

Windows 사용자가 설치를 요청하면 Windows 판은 별도 앱으로 나올 예정이라 지금은 이 문서로 설치할 수 없다고 알리고 멈춘다.
Mac 설치 안내에는 고정 다운로드 주소,
파일 무결성 확인 값(SHA-256), 기존 설치 교체·이전 버전 복구·실패 대응을 함께 둔다.
새 시험판에서는 실패한 시도를 닫은 뒤 모델이 `gil_revisit`으로 직접 되돌아가며 사람의 승인을 기다리지 않는다.
바뀌는 파일은 먼저 보존하고 Monitor는 그 내용을 읽기 전용으로 보여 준다. 탐색형 체인과 저장 형식 범위 4–7은 그대로다.
새 빈 테스트 폴더를 권장하며 기존 체인은 자동 전환하지 않는다. 실제 필드 테스트는 사용자가 진행한다.
[변경·검증 기록](distribution/codex/PREVIEW-33-PUBLICATION-20261211.md)을 참고한다.

## macOS

macOS Apple Silicon은 아직 Plugin/archive 채널이다. [상세 통합 안내](distribution/INSTALL-GUIDE.md)의 macOS 절을 따른다.
