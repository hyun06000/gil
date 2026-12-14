---
id: cycle/experiment/close
title: Close an Experiment Cycle
summary: Close an experiment whose inner judgment is done with a Cycle Report. Do not copy the inner Steps; point to the last Outcome and state the same verdict.
applies_when:
  cycle_kind: experiment
  cycle_status: open
  step_kind: outcome
  step_status: closed
related:
  - cycle/revisit/target
  - step/verify/close
  - current
---

[When to read]
  When the Outcome inside the Experiment is closed and it is now time to close the Cycle itself.
  When `gil close` refused a field or value of the Cycle Report.

[Do now]
  Pass the Report that closes this Cycle to `gil close` on stdin.
  These are the only fields it requires and the only values you can choose.

{{close_contract:experiment}}

[Invariants]
  verdict is the **same** verdict as the inner **last Outcome**. If the two levels say different things, it is refused.
  outcome_ref is the **address** of that last Outcome — not `#5` on the screen, and not the one with the
  largest name. It is the place you stand on now.
  handoff is the results, failures and constraints the next Cycle must receive, and it cannot be empty.
  If you choose `revisit`, also write **which ancestor to return to** —
  `next_direction.target_cycle_ref: cycle:C2`. The rules for that field are in `cycle/revisit/target`.

  next_direction follows the allowed verdict values above. The Outcome Step's close_cycle is a direction meaning "submit a Cycle Report next", so do not copy it here.
  The Cycle's open_child only records the direction to the next child Cycle. It does not run automatically, and the kind of the next gil_open follows the success receipt.

  **A Cycle Report does not duplicate the inner Steps.** What was done is already written in
  those places. If you copy it here, the same fact lives in two places and one goes stale.

  If a value in the list above is marked "not yet", it is **not a wrong value but a value you cannot
  take yet**. You can write it, but that move does not continue the walk now.

[Correct example]
      gil close <<'EOF'
      verdict: success
      outcome_ref: step:C2/S5
      handoff_summary: An invalid setting value falls back to the next priority. The boundary is integers of 1 or more only
      next_direction.action: open_child
      next_direction.reason: Verification is done, so we move on to the next experiment
      EOF

[Common failures]
  `outcome_ref: #5` — you wrote the short name seen on the screen. It is an **address**, so it must take the form
  `step:C2/S5`. Trying to close the Cycle as `success` when the inner last Outcome is `failure`
  is also refused — the Cycle Report would say something different from its own records.

[Related topics]
  step/verify/close
  current
