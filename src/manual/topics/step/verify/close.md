---
id: step/verify/close
title: Verify 를 닫아 세계를 확정한다
summary: 가설대로 실행한 결과를 적어 닫는다. 그 순간 지금 폴더가 관측되어 Snapshot 이 된다. Verify 에는 판정이 없다.
applies_when:
  cycle_kind: experiment
  step_kind: verify
  step_status: open
related:
  - artifact/dirty/non-verify
  - artifact/restore
examples:
  - step/verify/close
---

[언제 읽는가]
  열린 Verify에서 실행을 마치고 변경과 관측을 세계로 남길 때.

[지금 할 일]
  종료 전 변경을 수행 내용·증거와 대조한다. 설명하지 못하는 수정은 종료를 보류하고 출처·의도를 묻는다.
  사용자 수정으로 단정하거나 조용히 확정·복원하지 않는다. 변경점·영향을 보고하고 모니터 승인을 받는다.
  일반 변경의 모니터 수용·복원은 아직 미연결이다. 없는 버튼이나 대화·실패 뒤 되돌아가기로 대신하지 말고 보류한다.
  변경을 해소하고 종료 요건을 충족하면 Report를 적어 닫는다.

{{close_requires:experiment/verify}}

[불변식]
  Verify 를 닫는 순간 지금 프로젝트 폴더가 관측되어 Artifact 세계로 확정된다.
  세계를 확정할 권한은 Verify 에만 있다. 그 밖의 자리는 세계가 바뀌지 않았을 때만 닫힌다.
  새 Verify 종료는 실제 증거 파일이 필수다. 읽기·검사만 했어도 관측 문서를 저장한다.
  Report의 evidence_files에 프로젝트 상대 경로를 한 줄에 하나씩 적는다.
  증거는 확정할 Snapshot에 있는 비어 있지 않은 파일이며, 적어도 하나는 기준 세계보다 새롭거나 달라야 한다.
  채팅 본문이나 시각자료 not_needed/missing 선언은 이 조건을 면제하지 않는다.
  과거에 증거 파일 없이 닫힌 기록은 읽을 수 있지만 새 검증을 통과한 기록으로 바꾸지 않는다.
  승인 계획 프로필의 Experiment 에서는 계획 문서(plan_document)와 실제 작업 증거(evidence_files)를
  구분한다. 계획 문서는 export 와 같은 bytes 로 저장하고, 실행 증거는 별도 파일이어야 한다.
  계획 문서만으로는 닫히지 않는다. 이 프로필이 아닌 프로젝트에는 plan_document 가 없다.
  보존된 재인터뷰 요청은 알림일 뿐 이 증거 규칙을 면제하지 않는다 — 다음 수는 이 Verify 의 close 다.
  Verify 에는 verdict 가 없다. result 에는 관측한 사실(수치 · 출력 · 화면 · 파일 변화)만 적는다.
  그 뜻을 가설과 맞춰 읽는 것은 analysis 의 interpretation(관측을 되풀이하지 않는다)이고, 성패 판정은 outcome 의 verdict 다.

[올바른 예]
      gil close <<'EOF'
      execution: 가설대로 캐시 계층을 넣고 같은 부하를 다시 걸었다
      result: p95 가 420ms 에서 180ms 로 내려갔고 오류율은 그대로였다
      evidence_files: evidence/cache-load-test.md
      EOF

  위 파일은 닫기 전에 실제 측정 조건·관측값·한계와 함께 저장되어 있어야 한다.
  닫히면 그 자리와 확정된 세계를 알려 준다. Analysis는 실제 Verify에 연결되고 Outcome의
  lesson은 실제 Analysis에 연결된다. 해석과 배움은 비어 있을 수 없다.

[시각 보고서 형식의 MCP 입력]
  시각 등록부가 있는 형식(홀수 번호)의 Verify는 일반 텍스트 close 예제만으로 닫히지 않는다.
  연결된 gil_close에서 project_root, report와 expected_owner, visuals를 함께 보낸다.
  expected_owner는 {"kind":"step","ref":"현재 열린 Step 참조"}다.
  이미지가 필요 없는 문서 증거라면 visuals는
  {"attachments":[],"uses":[],"declaration":{"state":"not_needed","reason":"실제 이유"}}다.
  이미지를 첨부하면 연결된 스키마의 attachments/uses와 attached 선언을 쓴다.
  evidence_files는 여전히 Report에 적는다. 별도 도구를 찾거나 텍스트 close를 반복하지 않는다.

[흔한 실패]
  Verify 에 성패 판정을 적으려는 것.

      verdict: success

  거절된다. verdict 는 outcome 의 칸이다. Verify 는 무엇을 했고 무엇이 보였는지만 적는다.

[관련 주제]
  artifact/dirty/non-verify
  artifact/restore
