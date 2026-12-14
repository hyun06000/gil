---
id: artifact/restore
title: Return the working folder to the baseline world
summary: Return only the files to the Snapshot the current position requires. It does not choose a target and does not touch the Graph or the Journey.
applies_when:
  world_state: dirty
related:
  - artifact/dirty/non-verify
  - current
---

[When to read]
  When you changed files but are stuck because the current position cannot fix those changes.
  When gil status says `state: dirty`.

[Do now]
  First show the changes and their impact, and check the source and intent of unexplained changes.
  Keep the content and intent of needed changes. Do not discard changes without checking.
  In the current preview, do not run it automatically.

  Run it only when this Project is a disposable isolated fixture, and the user understands that files made after the
  Snapshot may disappear and explicitly asks for it.

      gil restore

  There is no argument. The world to return to is already set by where you stand now.

[Invariants]
  Do not choose the target Snapshot as an argument. You cannot choose a single file either.
  The command has no --force and no interactive confirmation. This does not mean the agent's call itself
  becomes user approval. Before running, check the intent, keep needed changes, and keep the product limits above.
  Only Artifact files are returned. The current Step, Active Will, Journey, Graph and Snapshot registry stay as they are.
  Returning is not undoing the action. The open position stays open; finish the intended work and close it with a normal Report.
  If it already matches the baseline world, it is not an error but a successful no-op.
  Even if the process dies midway, the next GIL command recovers first before it goes on.
  The current managed scope is every regular file except the root .gil/. It does not respect .gitignore,
  and may include .git/, secrets, dependencies and build output.
  Current files not in the target Snapshot are deleted. A transaction rollback is not a user trash can
  that brings back successful deletions.
  Until a safe scope plan and isolation of current-only files are implemented, do not run it on a valuable
  existing project.

[Correct example]
      gil restore

  On success it tells you the name of the Snapshot it returned to, the counts replaced, created and deleted,
  and the position still open and the bound action.

      Restored the Artifact world to snapshot:A2.

      replaced  2
      created   1
      deleted   3

[Common failures]
  Writing the Snapshot to return to as an argument.

      gil restore snapshot:A2

  It is refused. The target is not a value you choose but a value derived from the current position.

[Related topics]
  artifact/dirty/non-verify
