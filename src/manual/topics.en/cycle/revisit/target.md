---
id: cycle/revisit/target
title: Write the place to go back to in the Cycle Report
summary: When you close a failed Cycle, also settle which ancestor to go back to. The value is one canonical CycleRef.
applies_when:
  cycle_kind: experiment
  cycle_status: open
  step_kind: outcome
  step_status: closed
related:
  - cycle/revisit
  - cycle/experiment/close
---

[When to read]
  When `gil close` refused because `next_direction.target_cycle_ref` is missing.
  When the value you wrote was refused because it does not read as a Cycle address, or does not hold in this Graph.

[Do now]
  In reflection, trace back the evidence of the related Steps and Cycles, and explain how the wrong information arose and spread and why you chose the
  restore point. Do not pick the one just before automatically. The place of the cause and the safe place to restore can differ.
  Even if you can read evidence from another Chain, the restore targets supported now follow the structural ancestor rules below.
  Do not swap an unsupported place for some other place. State the limit.
  Next to the next direction in the Cycle Report, write one more line for where to go.

      next_direction.action: revisit
      next_direction.target_cycle_ref: cycle:C2

[Invariants]
  The value is one canonical reference of the form `cycle:C2`. A bare `2`, the screen short form `#2`, or `C2` without a kind
  is not a permanent reference and is refused. An **address of another kind**, such as `step:C1/S2` or `snapshot:A1`,
  cannot go here either.

  The target must be a **structural ancestor** of the Cycle you are closing now. Not itself, not a sibling, not a descendant.
  The path walked follows parents only.

  The target must be closed, and must be a place where a new Cycle can grow beneath it.

  This field is conditional on `action`. It is required for `revisit`, and for any other direction it
  **cannot be written** — those directions have no place to go back to.

  Once written, it is settled. `gil revisit` only reads this value; it does not choose it again from an argument.

[Correct example]
      gil close <<'EOF'
      verdict: failure
      outcome_ref: step:C3/S5
      handoff_summary: This approach cannot meet the success condition
      next_direction.action: revisit
      next_direction.target_cycle_ref: cycle:C2
      next_direction.reason: Try another hypothesis in the world that C2 settled
      EOF

[Common failures]
      next_direction.target_cycle_ref: 2
      next_direction.target_cycle_ref: #2
      next_direction.target_cycle_ref: step:C2/S5

  All three are refused. The first two have no kind, and the last is a Step's address.

  Writing a place to go while closing with success is also refused. Success opens a child; it does not go back.

[Related topics]
  cycle/revisit
