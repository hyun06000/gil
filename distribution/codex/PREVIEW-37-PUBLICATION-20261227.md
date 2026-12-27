# GIL 0.2.1-preview.37 · macOS 및 Linux

[공개 시험판](https://github.com/hyun06000/gil-marketplace/releases/tag/v0.2.1-preview.37) · [설치와 업데이트](../../INSTALL.md) · [이전 공개판](PREVIEW-35-PUBLICATION-20261217.md)

2026-12-27에 게시했다. Self가 판단을 뒷받침하는 수치와 출처, 서로 다른 설명과 미해결 목표를 다음 Cycle로 전달한다. 새 기록을 읽으려면 형식 13 지원이 필요하다. 설치 시 기존 프로젝트는 자동으로 변환하지 않는다.

| 대상 | 파일 | 바이트 | SHA-256 |
|---|---|---:|---|
| macOS Apple Silicon | `gil-codex-macos-arm64-0.2.1-preview.37.tar.gz` | 5179523 | `f5043c2c0e6e5059dca5b90abd61f62677613fa771223ec7966adad9307bb5b8` |
| Linux x86-64 GNU, glibc 2.39 이상 | `gil-linux-x64-0.2.1-preview.37.tar.gz` | 5503326 | `39adc35a60cea1cb20460d8f8b58591fe61c9ac5f45ee8fa1ab3b4a3016c0599` |

두 빌드는 [#382](https://github.com/hyun06000/gil/pull/382)가 반영된 `4c1cfca` 기반의 [소스 커밋](https://github.com/hyun06000/gil/commit/460f0c8979b80cdf63de2c91d7a69c880071fe54) `460f0c8979b80cdf63de2c91d7a69c880071fe54`에서 만들었다. 소스 스냅샷 SHA-256은 `1f07621757600ec08fb25a49c7bc8b8ce6468473123c3ba65bbbc32cd4cd2aa2`이다.

- [Mac 빌드](https://github.com/hyun06000/gil/actions/runs/52110214132)와 [Linux 빌드](https://github.com/hyun06000/gil/actions/runs/52110212370)에서 같은 기능 구성과 MCP 도구 36개, 같은 Monitor 리소스를 확인했다. Mac에서는 임시 프로젝트의 이전 기록을 다시 읽었고 Linux에서는 격리된 사용자 폴더에서 설치, 업데이트, 복구, 제거 및 설정 보존을 검사했다.
- [배포 PR #35](https://github.com/hyun06000/gil-marketplace/pull/35)의 [무결성 검사](https://github.com/hyun06000/gil-marketplace/actions/runs/52113184006)가 통과했다. 고정 태그의 커밋은 `adba3bb2347c1444b59a94906209931a1815dd86`이다. 공개 압축 파일 두 개와 [체크섬](https://github.com/hyun06000/gil-marketplace/releases/download/v0.2.1-preview.37/SHA256SUMS), [Mac 검사 자료](https://github.com/hyun06000/gil-marketplace/tree/v0.2.1-preview.37/evidence)를 다시 내려받아 원본과 대조했다. Linux 압축 파일은 CI 원본 파일명에 버전만 추가했다.
- Mac은 Apple Developer ID 서명과 공증을 제공하지 않는다. 새 기기에서의 설치와 실제 Host 화면은 별도 확인이 필요하다. Linux Core는 피드를 조회하지 않으므로 새 설치 파일을 직접 실행해 업데이트한다. Windows는 Microsoft Store에서 별도로 배포한다.
