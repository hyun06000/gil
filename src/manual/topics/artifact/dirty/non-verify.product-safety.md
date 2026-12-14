---
id: artifact/dirty/non-verify
title: Verify 가 아닌 자리에서 Artifact 가 바뀐 경우
summary: 이 자리에는 세계를 확정할 권한이 없다. 변경을 기준 세계로 되돌린 뒤 같은 행동을 이어서 닫는다.
applies_when:
  project: present
  world_state: dirty
  artifact_confirmation: unavailable
related:
  - step/verify/close
---

[언제 읽는가]
  Verify 가 아닌 자리를 닫으려는데 「이 자리에서는 Artifact 변경을 확정할 수 없다」로 거절됐을 때.
  gil status 가 `상태: dirty` 이고 열린 자리가 verify 가 아닐 때.
  Verify 를 닫은 뒤 Cycle Report 전에 통합 보고서나 전달물 파일을 만든 경우가 흔한 원인이다.

[지금 할 일]
  세계를 고칠 수 있는 곳은 Verify 뿐이고 예외는 없다. Verify 밖에서 바뀐 세계에 남은 길은 복원 하나다.
  이 결정에 사람은 개입하지 않는다.

  추적 범위를 승인받은 프로젝트에서는 `gil restore`(MCP 의 gil_restore)가 추적 파일을 기준 세계로 되돌린다.
  승인을 기다리지 않는다. 제외한 경로와 `.gilignore` 는 건드리지 않고, 되돌린 내용은 보존하지 않는다.
  남길 변경은 지금 자리를 닫은 뒤 다음 Experiment 의 Verify 에서 다시 만든다.

  추적 범위 승인이 없는 프로젝트에서는 이 빌드는 Artifact 되돌리기(restore)를 거부한다 — 복원 명령을 불러도 거절된다.
  거기서는 닫기 거절문이 보여 준 변경 목록(새로 생김 · 바뀜 · 사라짐)대로 파일을 직접 기준 세계에 맞춘다.
  `gil status` 는 기준 Snapshot 과 dirty 여부만 보여 주고 경로는 보여 주지 않는다.
  목록을 얻으려고 일부러 닫기를 시도하지 않는다 — 아직 거절문이 없으면 이 자리의 작업으로 바꾼 파일을 사용자와 함께 확인한다.

  새로 생긴 파일은 프로젝트 밖의 새 보존 위치로 옮긴다. 그 내용을 남기려면 지금 자리를 닫은 뒤
  다음 Experiment 의 Verify 에서 다시 만들고 Report 의 evidence_files 에 적는다.
  바뀐 기존 파일은 현재 내용을 별도로 보존한 뒤 기준 내용으로 되돌린다. 사라진 파일은 기준 내용대로 다시 둔다.

  그 다음 원래 하려던 대로 이 자리를 닫는다.

      gil close

[불변식]
  Artifact 세계를 확정할 권한은 Verify 에만 있다.
  거절돼도 현재 Step 과 Active Will 은 그대로 열려 있다. 정리한 뒤에도 그대로다.
  정리는 행동을 취소하지 않는다. 하려던 일을 마치고 같은 자리를 정상 Report 로 닫는다.
  지금 이 자리에서 Verify 로 건너뛰는 길은 없다. Verify 는 Experiment Cycle 안의 자리이고,
  이 Cycle 을 닫는 것도 같은 판정에 막힌다 — 그러니 먼저 기준 세계로 맞추는 수뿐이다.

[올바른 예]
      gil restore
      gil close

[흔한 실패]
  바꾼 파일을 남겨 둔 채 계속 닫으려 하는 것. 같은 이유로 계속 거절된다.
  추적 범위 승인이 없는 프로젝트에서 복원 명령을 반복해 부르는 것. 거기서는 언제나 거절된다.
  변경이 실험의 결과라면 그 변경은 다음 Verify 자리에서 다시 만들어 확정한다.

[관련 주제]
  step/verify/close
