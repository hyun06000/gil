---
id: artifact/restore
title: Direct file restore is blocked in the product build
summary: This product build refuses gil restore and does not change files. The approved revisit of a failed Cycle and a direct restore are different paths.
applies_when:
  world_state: dirty
related:
  - artifact/dirty/non-verify
  - cycle/revisit
  - current
---

[When to read]
  When a direct restore was refused in the product build, or when you check how to recover from a dirty state.

[Do now]
  If a change is unexplained, report the changes and their impact, and first check their source and intent.
  Keep the content and intent of needed changes, and do not restore or discard without checking.
  Monitor approval of ordinary changes and the approved recovery of a failed experiment below are different paths.
  Do not use the failure recovery button in place of an ordinary approval feature that does not exist.

  Read the list of changes and the current position with gil status. Do not run a direct restore again and again.
  If it is a revisit of a failed Cycle, follow the Monitor's change review and approved recovery path and the current response.
  For other non-Verify changes, follow the artifact/dirty/non-verify guidance: keep the originals and let a person sort them out.

[Invariants]
  This setup refuses a direct restore with or without arguments. It does not change files, the Graph or the Journey,
  and does not start a restore transaction. It cannot be bypassed with --force or extra arguments.
  This block does not forbid the approved revisit of a failed Cycle. The recovery target and approval checks stay.
  Do not confuse the read and recovery rules of an earlier interrupted transaction with the refusal of a new direct restore request.

[Correct example]
  When a direct restore is refused, check the current changes and whether this is a failed Cycle, and follow an allowed recovery path.
  Do not say files were restored, and do not turn a failure into a success.

[Common failures]
  Running the gil restore example of the default development setup again and again in the product build.
  Editing project records to bypass the direct restore block.

[Related topics]
  artifact/dirty/non-verify
  cycle/revisit
