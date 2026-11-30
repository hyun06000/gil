---
id: cycle/revisit
title: Go back from a failed Cycle and open a new branch
summary: Go back to the ancestor a closed failed Cycle wrote down, restore that world, and open a new Cycle under it. It takes two steps.
applies_when:
  cycle_status: closed
related:
  - cycle/revisit/target
  - cycle/experiment/close
  - current
---

[When to read]
  When you closed an Experiment with `failure` and `revisit` and ask what to do next.
  When `gil revisit` refused.

[Do now]
  Run `gil revisit` once. It leaves the changed files in a keeping place, restores the working folder to the target world,
  and moves the position. It does not wait for approval — no person steps in to go back.
  After you confirm the restore is complete, open a new Cycle with `gil open <interview|experiment>`.
  Resume an interrupted restore by running `gil revisit` again.
  If it is refused because of files changed outside Verify, first match the baseline world with `gil restore`.
  If it is refused for a protected change or an unsupported platform, keep the existing records and files and stop.

  Going back and opening a new branch are **two steps**.

      gil revisit
      gil open <interview|experiment>

  The first step takes no argument. Where to go was already fixed when the Cycle was closed.

[Invariants]
  A failed experiment goes through an explicit revisit even with no file change. Even when it returns to the same world,
  the restore path stays in the graph. It restores the whole tracked world, including work and outputs.
  Do not keep some files on the ground of "mostly success". Keep the failure evidence and learning, but do not
  carry them over to the current world on their own.

  The place you go back to is an **ancestor** — not a sibling. What becomes a sibling is the new Cycle you open after,
  and only when the target is the direct parent of the failed Cycle. If you go to a farther ancestor, the new Cycle is
  a child of that ancestor, not a sibling of the failed Cycle.

  `gil revisit` **does not make a new Cycle.** It moves where you stand to the target, and returns the working folder
  to the world that target fixed. Choosing the Kind is the next step.

  Only the Artifact goes back. The Journey moves forward — the failed Cycle and its Report, the Knowledge gained there,
  and the completed Wills are never lost. The Snapshot object the failure fixed also stays.
  Only the image shown in the working folder goes away.

  The new Cycle takes the target it went back to as its parent, starts from that target's Exit world, and carries the
  abandoned failed Cycle as the source of the branch. That source is **not an edge of the lineage** — the lineage follows only parents.

  You cannot go back twice from the same failed Cycle. But if the newly opened Cycle also fails, that Cycle's
  Report may take the same ancestor as its target again. There is no limit on the number of attempts.

  Opening a Cycle opens a container, so it takes no action contract.

[Correct example]
      gil revisit
      → source: cycle:C3 · experiment · failure
        target: cycle:C2 · closed
        Artifact world: restored to snapshot:A2

      gil open experiment
      → opened: cycle:C4 · experiment · parent cycle:C2
        branch source: cycle:C3

[Common failures]
  Writing where to go back as an argument.

      gil revisit cycle:C2

  It is refused. Where to go was fixed in the Report the moment the Cycle was closed.

  Trying to go back while the working folder is dirty. Going back runs only when it matches the baseline world —
  keep the current changes and check why. The product build does not run `gil restore` on its own or fix records.

  Trying to reopen the failed Cycle directly. A closed Cycle does not change. A new attempt is a **new Cycle**
  under the ancestor.

[Related topics]
  cycle/revisit/target
