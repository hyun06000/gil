---
id: artifact/dirty/non-verify
title: When an Artifact changed at a position that is not Verify
summary: This position has no authority to confirm the world. Return the change to the baseline world, then continue the same action and close.
applies_when:
  project: present
  world_state: dirty
  artifact_confirmation: unavailable
related:
  - step/verify/close
---

[When to read]
  When closing a position that is not Verify was refused with "Artifact changes cannot be confirmed at this position".
  When gil status shows `state: dirty` and the open position is not verify.
  A common cause is making an integrated report or deliverable files after closing Verify and before the Cycle Report.

[Do now]
  Verify is the only place that can change the world, with no exception. For a world changed outside Verify, the only way left is restore.
  No person takes part in this decision.

  In a project with an approved tracked scope, `gil restore` (gil_restore in MCP) returns the tracked files to the baseline world.
  It does not wait for approval. It does not touch excluded paths or `.gilignore`, and it does not preserve what it reverted.
  Make the changes you want to keep again in the next Experiment's Verify, after closing the current position.

  In a project without an approved tracked scope, this build refuses Artifact rollback (restore) — calling the restore command is refused.
  There, match the files to the baseline world by hand, following the change list (new · changed · removed) shown by the refusal and `gil status`.

  Move newly created files to a new preserved location outside the project. To keep their content, close the current position,
  then make them again in the next Experiment's Verify and list them in the Report's evidence_files.
  For changed existing files, preserve the current content separately, then restore the baseline content. Put removed files back as in the baseline.

  Then close this position as you first meant to.

      gil close

[Invariants]
  Only Verify has the authority to confirm the Artifact world.
  Even when refused, the current Step and Active Will stay open. They stay so after cleanup too.
  Cleanup does not cancel the action. Finish what you meant to do and close the same position with a normal Report.
  There is no way to jump to Verify from this position now. Verify is a position inside an Experiment Cycle,
  and closing this Cycle is blocked by the same judgment — so the only move is to match the baseline world first.

[Correct example]
      gil restore
      gil close

[Common failures]
  Trying to keep closing while leaving the changed files in place. It keeps being refused for the same reason.
  Calling the restore command again and again in a project without an approved tracked scope. There it is always refused.
  If the change is a result of the experiment, make it again at the next Verify position and confirm it there.

[Related topics]
  step/verify/close
