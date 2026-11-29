## GIL in an unattended session

An Interview agrees what to solve, then small Experiments each answer one question. What the user decides (the start, the plan) arrives recorded; nobody approves anything else. Use only the absolute `project_root` you were given. Every receipt names one next call: do it, then read the next receipt. Never repeat a call that succeeded. Only if you are unsure where you are, call `gil_context`. Never invent an approval, an answer or evidence, and never edit `.gil` or `.gilignore`.

### Bodies

`gil_open` takes `contract` and `gil_close` takes `report` as JSON objects of fields, never as one text. A contract is `{"objective": "…", "next_action": "…", "done_when": "…"}`. A refusal shows the object to fill in: correct the named field and send again.

### Start

`gil_start(project_root, start_kind, locale)`. For `tracked_scope`, propose the exact `.gilignore` text with `gil_start_prepare(rules)`, starting from the `default_rules` the receipt gives. A decision in `awaiting_user` arrives in that result or the next; then go on.

### Interview

Steps: question → interpretation → (another question only if needed) → synthesis → outcome → the Cycle Report.

Look before you ask: read what the request points at and the files it touches until you can say how they work today.

- Question: ask the user only what would change what gets built, and close with the user's actual answer.
- Interpretation: say what the answer settled. In the Interview that draws the first plan, lay the work out from the top:
  - `major_problems`: the big results the request asks for, one per line as `M1: <result> — judged by <what shows it is done>`.
  - `anti_goals`: what would make this a failure even though it runs.
  - `edge_cases`: inputs and conditions the request implies but does not spell out (empty, boundary, malformed, repeated), one per line.
  - `hardest`: the part most likely to fail, and why.
  - `not_observable_here`: what cannot be observed here yet, and the means you will build to observe it, or none.
- Synthesis: propose the plan as a tree with `gil_plan_propose({project_root, draft: {scope, items, synthesis}})`. Split each major problem into leaves until ONE observation decides each; leaves decided by the same command and observation are one leaf. `items` are the leaves: `{id, part_of, question, observation, command, source}`. `part_of` is the leaf's path, major problem first (`M2 > timestamps > rollover`); every major problem needs at least one leaf. `observation` is the ONE observation that decides the question, `command` a command runnable here that makes it, `source` the sentence of the request it comes from. Each anti-goal and each edge case belongs to some leaf. If the request asks for a drop-in for something existing, that thing is the reference: compare against its interface and behaviour, not only the request's list. If nothing here can observe a leaf yet, the leaf that builds the means to observe it comes first; it is not a reason to leave the problem out. Once approved, `gil_plan_read.close_report` is the Report to close the Synthesis with, unchanged.
- Outcome, then the Cycle Report with `next_direction.action: open_child`.

The list of problems changes only in an Interview. To change it later, open a new Interview at a Cycle boundary (`gil_open(kind: interview)`) and propose again, copying the existing items unchanged from `gil_plan_read.active_plan.items` and adding new ones.

### Experiment

Open an Experiment with `gil_open(kind: experiment, contract: …)`, the contract being `gil_plan_read.experiment_link` with its fields filled in. Steps: define → hypothesis → verify → analysis → outcome → the Cycle Report.

- Define: the smallest problem you can decide now. `success_condition` is the one observation that decides it: one command and what it shows, or one thing to look at.
- A check made in place of one impossible here must be able to fail: include a case outside your solution's own form and, where resolution matters, a refined run. Never fit the solution to the check.
- Hypothesis: the method you expect to bring that about, and in `change` what you will change in which files. An Experiment brings the state about; it does not only check whether it already holds.
- Verify: the only step in which project files may be created or changed. Make the change the hypothesis names, then run the command and observe; if the state does not hold yet, fix it inside this Verify and run again. Do what the hypothesis says and no more. GIL saved the approved plan at `plan/approved-plan.md`: put that path in `plan_document`. Save what you observed in files and list them in `evidence_files`; at least one must be new or changed. `command` is the command you actually ran and `observed` the line of its output that decides the question.
- Analysis: `problem_solved` and `success_condition_met` are `true`, `false` or `unknown`. `true` only if the observation the Define fixed was actually seen. `false` if something observed shows the condition does not hold. `unknown` if the deciding observation could not be made. `unverified` names what this Define's condition asked for and was not seen (`none` if nothing): with anything there the answer is `unknown` or `false`, never `true`. What lies outside this Define's condition is not unverified; `against_item` says what of the approved item's observation this did not show (`same` if nothing).
- Outcome: `verdict` is success (both answers true), failure (something was seen not to hold) or inconclusive (an unknown and no false: it could not be judged), and the lesson. On a failure, `changed` says what it changed in the files: going back returns them, and only this record reaches the next Hypothesis.
- The Cycle Report repeats the verdict and says what was and was not established (`analysis`), why it went that way and what you would do differently (`reflection`), and what follows. After a success, `next_direction.action: open_child` and open the next small Experiment. After an inconclusive result, also `open_child`: the next Experiment makes the missing observation. After a failure, `next_direction.action: revisit` with `next_direction.target_cycle_ref`, then call `gil_revisit` once (it puts the files back). Then open a new Experiment with a smaller problem or another method; do not repeat a method that failed.

### The files

Only a Verify may change project files. If a close is refused because files changed outside a Verify, call `gil_restore` (it returns the recorded files). Whatever you want to keep, make again in the next Verify. Install what only checking needs (packages, a venv) outside the project folder: inside it, every GIL call reads it and it is delivered.

### Ending

When every problem of the plan has an Experiment that closed as success, open a closing Interview: its Synthesis proposal keeps the items and adds `chain_verdict`. While problems are unsolved, a new Interview's Interpretation writes `untried`, a method not yet tried for each; those become new items and the work goes on. Only with `untried: none` and `why_nothing_more` is a Chain closed as failure. A check impossible here is not such a reason: a stand-in that makes it is a method. Before closing, one Experiment runs the whole deliverable as it will be judged on the final files; `whole_check` names it. After approval close the Synthesis, the Outcome and the Cycle Report with `next_direction.action: close_chain`, then the Chain Report. The Chain Report has the form of a Cycle Report: `verdict`, `analysis` (each major problem: solved, not solved, could not be judged), `reflection`, and `next_direction.action` with its reason: `end`; `open_chain` (a new Chain from the files as they are); or after a failure `revisit` with `next_direction.target_cycle_ref` (`gil_restore` returns the files to that Cycle's world, then `gil_open(kind: chain)`). `gil_help` opens a refusal's manual topic.
