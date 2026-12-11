---
id: step/verify/close
title: Close Verify to fix the world
summary: Write the result of running as the hypothesis said, and close. At that moment the current folder is observed and becomes a Snapshot. Verify has no verdict.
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

[When to read]
  When you finish running in an open Verify and leave the changes and observations as the world.

[Do now]
  Before closing, compare the changes with what was done and the evidence. For a change you cannot explain, hold the close and ask about its source and intent.
  Do not assume it is the user's edit, and do not silently fix or restore it. Report the changes and their impact and get Monitor approval.
  Monitor acceptance and restore for ordinary changes are not connected yet. Do not substitute a button that does not exist, or a conversation or failure-recovery approval; hold instead.
  Once the changes are resolved and the closing requirements are met, write the Report and close.

{{close_requires:experiment/verify}}

[Invariants]
  The moment Verify closes, the current project folder is observed and fixed as the Artifact world.
  Only Verify has the authority to fix the world. Other places close only when the world has not changed.
  A new Verify close requires real evidence files. Even if you only read or checked, save an observation document.
  Write project-relative paths in the Report's evidence_files, one per line.
  Evidence is a non-empty file in the Snapshot to be fixed, and at least one must be newer than or different from the base world.
  Chat text or a visuals not_needed/missing declaration does not waive this condition.
  Past records closed without evidence files can be read, but they are not turned into records that passed new verification.
  In an Experiment of the approved-plan profile, the plan document (plan_document) and the real work evidence (evidence_files)
  are kept apart. The plan document is saved with the same bytes as the export, and the run evidence must be a separate file.
  The plan document alone does not close it. Projects outside this profile have no plan_document.
  A preserved re-interview request is only a notice and does not waive this evidence rule — the next move is this Verify's close.
  Verify has no verdict. In result, write only observed facts (numbers, output, screens, file changes).
  Reading their meaning against the hypothesis is the analysis's interpretation (which does not repeat the observation), and the success or failure judgment is the outcome's verdict.

[Correct example]
      gil close <<'EOF'
      execution: Added the cache layer as the hypothesis said and applied the same load again
      result: p95 went down from 420ms to 180ms and the error rate stayed the same
      evidence_files: evidence/cache-load-test.md
      EOF

  The file above must be saved before closing, with the real measurement conditions, observed values and limits.
  Once closed, it tells you that place and the fixed world. Analysis is linked to the real Verify, and the Outcome's
  lesson is linked to the real Analysis. Interpretation and lesson cannot be empty.

[MCP input of the visual report format]
  A Verify in a format with a visual registry (odd numbers) does not close with the plain-text close example alone.
  In the connected gil_close, send project_root, report, expected_owner and visuals together.
  expected_owner is {"kind":"step","ref":"reference of the currently open Step"}.
  For document evidence that needs no image, visuals is
  {"attachments":[],"uses":[],"declaration":{"state":"not_needed","reason":"the real reason"}}.
  If you attach images, use attachments/uses and the attached declaration from the connected schema.
  evidence_files is still written in the Report. Do not look for a separate tool or repeat the text close.

[Common failures]
  Trying to write a success or failure judgment in Verify.

      verdict: success

  It is refused. verdict is a field of the outcome. Verify writes only what was done and what was seen.

[Related topics]
  artifact/dirty/non-verify
  artifact/restore
