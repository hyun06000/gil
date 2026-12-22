<h1 align="center">GIL</h1>

<p align="center">
  <strong>Graph of Intent from a Language model</strong><br>
  AI 에이전트의 모든 시도가 그래프의 한 점이 됩니다. 실패, 거기서 배운 것,
  그리고 그다음에 온 더 나은 결과까지.
</p>

<p align="center">
  <em>자아는 계속 나아가고, 세계는 필요할 때 되돌아간다.</em>
</p>

<p align="center">
  <sub><b>세계</b>: 에이전트가 작업하는 파일. 그 버전 기록이 <b>아티팩트(Artifact)</b>입니다.<br>
  <b>자아</b>: 에이전트가 배우고, 알아내고, 생각한 모든 것. 그 전부의 기록이 <b>여정(Journey)</b>입니다.</sub>
</p>

<div align="center">

**[인터랙티브 데모 체험하기](https://hyun06000.github.io/gil/)**<br>
<sub>포스터를 잘못 자른 뒤 원본을 복구하고 두 시도를 비교해 보세요. 설치가 필요 없으며 화면은 영어로 표시됩니다.</sub>

[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![preview](https://img.shields.io/github/v/release/hyun06000/gil-marketplace?include_prereleases&label=preview&color=C8641E)](https://github.com/hyun06000/gil-marketplace/releases)
[![Windows 11 x64 · Microsoft Store](https://img.shields.io/badge/Windows%2011%20x64-Microsoft%20Store-0078D4)](https://apps.microsoft.com/detail/9PFWKW0PPZ68)
[![MCP: Codex | Claude Desktop](https://img.shields.io/badge/MCP-Codex%20%7C%20Claude%20Desktop-2563C9)](#설치)
[![Glama: MCP server listing](https://img.shields.io/badge/Glama-MCP%20server-0E1618)](https://glama.ai/mcp/servers/hyun06000/gil)

[WHY GIL?](docs/WHY-GIL.ko.md) · [설치](#설치) · [이렇게 씁니다](#이렇게-씁니다) · [작동 방식](#작동-방식) · [English](README.md)

</div>

![Codex에서 GIL 사용: 정사각형 포스터를 가운데만 잘랐더니 행사 정보가 잘려 실패하고, GIL이 자르기 전 단계로 되돌아가 파일을 복구한 뒤 새 배치로 통과한다. 두 시도 모두 그래프에 남는다.](docs/assets/demo/revisit-ko.gif)

<p align="center"><sub>실패한 시도 뒤 되돌아가기 — 파일은 복구되고 배운 것은 남는다 (85초, 소리 없음).</sub></p>

---

AI 에이전트와 함께 프로젝트를 합니다. 다른 사람이 에이전트에게 알리지 않고 파일을 고치면, 에이전트는
알 길이 없습니다. 세션이 끝나거나 모델을 바꾸면, 다음 에이전트는 전에 무엇을 했는지, 왜 했는지 알 길이
없습니다.

**GIL은 이 둘을 해결합니다.** GIL은 파일의 버전만 남기지 않습니다. 에이전트는 무언가를 바꾸기 전에 무엇을
시도할지, 왜 하는지, 결과를 어떻게 확인할지 먼저 적고, 끝나면 실제로 본 것과 배운 것을 기록합니다. 이 의도가
파일과 함께 버전으로 남고, 어느 세션이나 어느 모델이든 언제든 다시 읽을 수 있습니다. GIL은 폴더의 마지막 기록
상태를 알고 있으므로, 에이전트는 자기가 하지 않은 변경을 알아채고 멈춘 뒤 사용자에게 묻습니다.

```text
아티팩트(세계)는 되돌릴 수 있다.
여정(자아)은 앞으로만 나아간다.
```

## 이렇게 씁니다

![Codex에서 GIL 사용: 매출 차트에 4월이 빠져 있다. Codex가 질문하고, 계획을 제안하고, 승인을 기다린 뒤 시험하고, 차트를 증거로 저장하고 전후를 비교한다.](docs/assets/demo/basic-ko.gif)

<p align="center"><sub>Codex에서의 기본 사용 — 질문, 계획, 승인, 시험, 증거 (68초, 소리 없음).</sub></p>

예시 대화(줄임):

> **나:** 이 폴더에서 GIL 프로젝트를 시작해 줘. sales.csv로 월간 매출 보고서를 만들고 싶어.\
> **에이전트:** 시작하기 전에 — 이 보고서는 누가 읽고, 어떤 결정에 쓰이나요?\
> **나:** 팀장님. 3월 프로모션을 계속할지 정할 때.\
> **에이전트:** 계획입니다. 질문 2개와, 각 질문의 답을 어떻게 확인할지 적었습니다. GIL Monitor에서 승인해 주세요.\
> *(Monitor에서 승인 버튼을 누름)*
>
> **에이전트:** 실험 1 — "프로모션이 주간 매출을 올렸나?"\
> 가설: 프로모션 전후 4주 비교. 확인 방법: 차트와 수치 표.\
> 결과: 실패 — CSV에 두 통화가 섞여 있어 비교가 의미 없음.\
> 되돌아감: report.md와 chart.png를 되돌렸고, 실패는 그래프에 남음.
>
> *(다음 날 — 새 세션, 다른 모델)*\
> **나:** 이어서 해 줘.\
> **에이전트:** GIL 기록을 읽었습니다. 실험 1은 통화가 섞여서 실패했습니다. 다음: 같은 질문을, 통화를 먼저 환산해서.
>
> **에이전트:** 실험 2 — 실험 1에서 배운 것: 통화를 먼저 환산한다.\
> 결과: 프로모션 기간 매출 +12%, 차트를 이 단계에 첨부.
>
> **에이전트:** 종료하기 전에 — 마지막 기록 이후 sales.csv가 바뀌었는데, 제가 바꾼 것이 아닙니다. 누가 고쳤나요? 새 버전을 써도 될까요?\
> **나:** 3월 마지막 주를 내가 추가했어. 그걸로 써.\
> **에이전트:** 종료: 보고서의 주장, 주장별 근거, 확인하지 못한 것을 정리했습니다. Monitor에서 종료를 승인해 주세요.

채팅 옆 **GIL Monitor**에 보이는 모습:

![인터뷰 → 실험 1(실패: 통화 혼재, 배움: 먼저 환산) → 실험 2(성공: 매출 +12%, chart.png 첨부) → 종료(승인)로 이어지는 가로 그래프](docs/assets/monitor-sketch.ko.svg)

## 얻는 것

![모든 버전 V_n에는 세계 버전 W_n(파일)과 자아 버전 S_n(에이전트가 배운 것)이 들어 있다. 세계는 W0, W1, W2로 가다가 W1로 되돌아가 새 가지 W2′, W3를 치고 W2는 남겨 둔다. 자아는 S0에서 S5까지 앞으로만 나아간다.](docs/assets/world-self-versions.svg)

- **파일만이 아니라 의도까지 버전으로 남깁니다.** 모든 변경에 에이전트가 무엇을 하려 했는지, 왜 했는지,
  결과를 어떻게 확인했는지가 붙습니다. 여정은 그 기록을, 그 변경이 만든 아티팩트 버전 옆에 둡니다.
- **실패가 배움이 됩니다.** 실패한 시도는 지워지거나 덮어써지지 않습니다. 세계는 되돌아가도 배운 것은 남고,
  다음 시도는 거기서 출발합니다.
- **어느 세션, 어느 모델이든 같은 자리에서.** 기록은 프로젝트 폴더 안에 있습니다. 새 세션이나 다른 모델이
  여정을 읽고 앞 세션이 멈춘 곳에서 계속합니다.
- **아무도 알려 주지 않은 변경을 알아챕니다.** GIL은 세계를 마지막 기록과 비교합니다. 에이전트의 단계 밖에서
  파일이 바뀌었으면, 에이전트가 멈추고 누가 왜 바꿨는지 사용자에게 묻습니다.
- **여정을 한눈에.** GIL Monitor가 채팅 옆에 그래프를 그립니다. 점을 누르면 그 단계의 보고서와, 그때 만든
  차트·스크린샷을 볼 수 있습니다.
- **계획과 종료는 사용자가 승인합니다.** 승인은 Monitor에서 합니다. 채팅의 "응"은 승인이 아닙니다. 실험마다
  결과를 어떻게 확인할지 미리 적습니다.
- **내 컴퓨터에, 쓰던 도구 그대로.** GIL은 프로젝트 기록을 내 컴퓨터의 `.gil/`에 저장합니다.
  Windows에서는 `%LOCALAPPDATA%\GIL`에도 저장할 수 있습니다. 업데이트 확인 방식은 [개인정보 처리방침](PRIVACY.md)을 참고하세요.

## 설치

GIL은 에이전트가 쓰는 도구 서버로 동작합니다. Node·Cargo·Homebrew는 필요 없습니다.

**가장 쉬운 방법 — 에이전트에게 부탁하기.** Codex나 Claude Desktop의 Claude Code 탭에서 이렇게 말합니다.

```text
https://raw.githubusercontent.com/hyun06000/gil/main/INSTALL.md 를 읽고 GIL을 설치해 줘.
```

Windows에서는 에이전트가 WinGet으로 설치하거나 Microsoft Store에서 **gil-companion** 설치를 마치도록 안내합니다.
Store 서명을 확인한 뒤 감지된 Codex와 Claude Desktop에 GIL을 등록합니다.
Mac과 Linux에서는 다운로드한 파일의 SHA-256을 확인합니다. 운영체제 보안 설정은 그대로 두세요.

| 환경 | 상태 | 직접 설치 |
|---|---|---|
| Windows 11 x64 | [0.3.6.0 · Microsoft Store](https://apps.microsoft.com/detail/9PFWKW0PPZ68) | [Windows 안내](distribution/windows/INSTALL.md) — Codex 또는 Claude Desktop |
| macOS Apple Silicon | [0.2.1-preview.35](https://github.com/hyun06000/gil-marketplace/releases/tag/v0.2.1-preview.35) | [Mac 안내](distribution/codex/INSTALL.md) — Codex 플러그인 또는 Claude Desktop |
| Linux x86-64 (glibc 2.39 이상) | [0.2.1-preview.35](https://github.com/hyun06000/gil-marketplace/releases/tag/v0.2.1-preview.35) | [Linux 안내](distribution/linux/INSTALL-preview.md) — Codex |

Store에서 직접 설치했다면 [Windows 안내](distribution/windows/INSTALL.md)에 따라 패키지를 확인하고 `gil install`과 `gil doctor`를 차례로 실행하세요.
앱을 다시 시작하고 새 대화에서 에이전트에게 `gil_help` 호출을 요청해 연결을 확인할 수 있습니다.
그다음 **새 빈 폴더**를 열고 에이전트에게 말합니다.

```text
이 폴더에서 GIL 프로젝트를 시작해 줘.
```

에이전트는 먼저 무엇을 원하는지 묻고, 채팅 옆에 GIL Monitor가 나타납니다.

## 작동 방식

GIL은 에이전트에게 단계마다 도구를 주고, 그 도구들이 쓴 기록을 보관합니다. 파일(세계)은 한 단계에서만
바뀌고, 모든 단계는 여정(자아)에 더해집니다.

1. **인터뷰.** 에이전트가 정말 원하는 것을 묻고 짧은 계획을 제안합니다. 계획에는 큰 문제들과, 각 문제의 답을
   어떻게 관측할지가 들어 있습니다. 사용자가 Monitor에서 승인합니다.
2. **실험.** 한 질문에 대한 한 번의 시도이고, 다섯 단계로 나뉩니다.
   - *정의(Define)* — 무엇을 풀지 정합니다.
   - *가설(Hypothesis)* — 무엇을 해 볼지, 결과를 어떻게 확인할지 해 보기 전에 적습니다.
   - *검증(Verify)* — 파일을 바꾸고 증거를 첨부합니다. 세계가 바뀌는 유일한 단계입니다.
   - *분석(Analysis)* — 증거가 무엇을 보여 주는지 적습니다.
   - *결과(Outcome)* — 성공인지 실패인지 판정합니다.
3. **되돌아가기.** 결과가 실패면 에이전트가 `gil_revisit`으로 되돌아갑니다. 세계는 이전 버전으로 돌아가고
   거기서 새 가지가 시작됩니다. 바뀌는 파일은 먼저 `.gil/revisit-preserved`에 보존합니다. 자아는 실패와 그 증거,
   배운 것을 안고 계속 나아갑니다.
4. **종료.** 에이전트가 한 일, 근거, 한계를 보여 줍니다. 끝내는 것은 사용자가 승인합니다.

GIL Core는 단계마다 기록을 검사합니다. 순서를 건너뛴 단계, 증거 없는 보고서, 그리고 이미지 보고서
프로젝트에서 실험이 만든 차트를 인용하지 않은 분석은 거절합니다. 안내와 확인이지 샌드박스는 아닙니다.
GIL은 다른 도구가 파일을 쓰는 것을 막지 않습니다.

## 지금의 상태와 한계

- Windows 11 x64에서는 Store 서명 MSIX를 설치합니다. 0.3.6은 인터뷰로 시작합니다. 여기서 소개하는
  Survey·Explore·Self는 Mac과 Linux 시험판에서 사용할 수 있습니다. 프로젝트를 만든 버전으로 계속 열어 주세요.
- Mac과 Linux는 **서명되지 않은 시험판**입니다. Intel Mac과 Windows ARM64는 지원하지 않습니다.
- 아직 Apple 공증이 없어 macOS가 실행을 막을 수 있습니다. 보안 검사를 꺼서 우회하지 마세요.
- 새 빈 테스트 폴더에서 시작하기를 권합니다. 예전 시험판으로 만든 GIL 기록은 자동으로 새 형식이 되지 않습니다.
- 실제 프로젝트에서의 필드 테스트가 진행 중입니다. 거친 부분은 [Issues](https://github.com/hyun06000/gil/issues)에
  알려 주세요.

설계 배경, 구현 현황, 날짜별 확인 기록은 [설계와 구현 현황](docs/DESIGN-AND-STATUS.ko.md)과
[로드맵](spec/GIL_Roadmap.md)에 있습니다.

## 기여와 지원

- [기여 안내](CONTRIBUTING.md) · [지원](SUPPORT.md) · [보안](SECURITY.md) · [개인정보](PRIVACY.md)
- 소스는 [MIT 라이선스](LICENSE)로 공개합니다.
