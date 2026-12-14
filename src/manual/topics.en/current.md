---
id: current
title: Where to continue from now
summary: A new session restores with gil context; within the same session, follow the next move the command gave. Do not read the whole specification first.
related:
  - artifact/restore
---

[When to read]
  When you first meet a GIL project, or when the session broke and you do not know what you were doing.

[Do now]
  If the session changed — restore the action you take over now.

      gil context

  If you are in the same session — follow the next move the last command gave. Do not read context again.

  If you only want a short look at the current position and world —

      gil status

[Invariants]
  Only one action is open at a time.
  Do not read the whole specification first. When you need one rule, read that one address at that moment.
  gil context is onboarding and gil status is a short view of the current position. Do not swap them.

[Correct example]
  New session:

      gil context

  While walking on:

      gil status

[Common failures]
  Calling gil context again for every command in the same session.
  You read context once when taking over; after that, each command's receipt names the next move.

  Calling gil start again where a project already exists.
  It is refused and creates nothing. In context, find the [Call now] heading and follow the one move under it.
  Even if a [Resume from saved records] summary comes first, that summary is not the next move.

  Seeing a notice that a re-Interview request was kept, and trying to skip the current Step or close the Cycle at once.
  It is refused. The request is only a notice; the next move is the one legal call that line names — Hypothesis
  if Define is closed, Verify if Hypothesis is closed. The Cycle closes only after Outcome is closed.
  The request is kept meanwhile, and no command cancels it or stops the Cycle.

[Related topics]
  artifact/restore
