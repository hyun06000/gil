# GIL 0.2.1-preview.35 · macOS 및 Linux

[공개 시험판](https://github.com/hyun06000/gil-marketplace/releases/tag/v0.2.1-preview.35) · [설치 안내](../../INSTALL.md)

새 프로젝트는 Survey에서 사용자에게 데이터와 코드의 배경을 묻고 Explore에서 입력을 살펴본 뒤 계획을 세운다. Self가 관측 근거와 기억, 이전 검증에서 남은 문제를 보여 준다. 새 기록은 형식 13을 사용하며 이전 버전으로 열 수 없다. 기존 프로젝트는 자동 변환하지 않는다.

같은 위치의 숫자 표현 차이는 재검토할 후보로 표시한다. 판단과 수정에는 독립된 근거가 필요하다. 개별 실험 성공과 전체 목표 달성을 구분한다. 사용자가 계획과 종료를 승인한다.

|대상|파일|바이트|SHA-256|
|---|---|---:|---|
|macOS Apple Silicon|gil-codex-macos-arm64-0.2.1-preview.35.tar.gz|5093062|7bac0237704ec396588ebf48984ac398910d639a0099b8ad74e514231d33e403|
|Linux x86-64 GNU|gil-linux-x64.tar.gz|5416292|66bb9e1c7deb88d5872b978fae67bd81ad9692838614aa4fcb14172887502162|

두 설치물은 [소스 PR #378](https://github.com/hyun06000/gil/pull/378)의 `9c1149eed467b9791a3e8a6f26d34bceb3950f83`에서 만들었다. [Mac 제작과 검사](https://github.com/hyun06000/gil/actions/runs/50007242389) · [Linux 제작과 검사](https://github.com/hyun06000/gil/actions/runs/50007237701) · [배포 검토](https://github.com/hyun06000/gil-marketplace/pull/34). 배포 태그 커밋은 `af4ff73645a6fe0e04d240a64283f1cfb954d002`이다.

새 임시 프로젝트로 Survey와 Explore, 증거 저장 및 지식 조회, 계획 승인 절차를 검사했다. 자동화에 넣은 합성 응답을 사용했다. 실제 사용자 기기에서의 앱 화면과 업데이트는 별도 확인이 필요하다. Apple Developer ID 서명 및 공증을 제공하지 않는다. OS 보호 기능을 우회하지 않는다. 사용자 프로젝트를 자동 이전하거나 사용자 설치를 변경하지 않는다.
