---
id: artifact/dirty/non-verify
title: When an Artifact changed at a position that is not Verify
summary: This position has no authority to confirm the world. Restore the baseline world, then continue the same action and close.
applies_when:
  project: present
  world_state: dirty
  artifact_confirmation: unavailable
related:
  - artifact/restore
  - step/verify/close
---

[When to read]
  When closing a position that is not Verify was refused with "Artifact changes cannot be confirmed at this position".
  When gil status shows `state: dirty` and the open position is not verify.

[Do now]
  Before closing, report the changes and their impact, and confirm their source and intent with the user. Do not assert
  the author of an edit the agent cannot explain from the current context. If a change is needed, preserve its content and intent first.
  Do not discard or restore without confirmation. Make needed changes in the next cycle's Verify, after restoring
  the baseline world and closing the current node. The user confirming a need does not create authority to confirm changes at this step.
  If there is no safe way to preserve and clean up, state the limit and hold off closing.

  In the current preview, do not run restore automatically. Unless the Project is an isolated fixture that can be discarded,
  stop and preserve the changes separately. The current restore does not respect .gitignore and can delete ordinary files
  that are not in the target Snapshot.

  Run it only when the user understands that scope and explicitly asks to restore an isolated fixture.

      gil restore

  Then close this position as you first meant to.

      gil close

[Invariants]
  Only Verify has the authority to confirm the Artifact world.
  Even when refused, the current Step and Active Will stay open. They stay so after reverting too.
  Restore does not cancel the action. Finish what you meant to do and close the same position with a normal Report.
  There is no way to jump to Verify from this position now. Verify is a position inside an Experiment Cycle,
  and closing this Cycle is blocked by the same judgment — so the only move is to revert first.

[Correct example]
      gil restore
      gil close

[Common failures]
  Trying to keep closing while leaving the changed files in place. It keeps being refused for the same reason.
  If the change is a result of the experiment, make it again at the Verify position and confirm it there.

[Related topics]
  artifact/restore
  step/verify/close
