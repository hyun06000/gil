---
id: step/define/smallest
aliases:
  - define
title: Define the smallest problem you can run now
summary: Define does not copy the Chain goal or the proposal. Based on the deep Interview and the approved current item, it writes one smallest problem you can carry out and judge now.
offered: false
related:
  - cycle/interview/clarify
  - action/open-contract
  - current
---

[When to read]
  When you open an Experiment and write the Define's problem and success_condition.
  When one experiment seems to do too much, or, on the contrary, seems about to split even worthless preparation actions.

[Do now]
  Read the approved current item (in the approved-plan profile, the current_item of gil_plan_read) and the Interview record.
  Within the same problem and completion scope as that item, write one problem you can carry out now and whose result you can judge.
      problem            the question to solve and its scope — so the secured inputs, the first action and the stopping point are visible
      success_condition  an observable judgment condition for the same problem — a criterion that separates yes from no, not the completion of the investigation itself
  Put the hypothesis about the working method in Hypothesis and the actual run in Verify. The run order from the proposal stage is a starting point.

[Current implementation and design direction]
  The current approved-plan profile links items and experiments directly. The same-scope rules below are that product constraint.
  The new design allows several small Defines under a stable Chain requirement, but it is not active yet.
  Opening a new Chain alone does not get around this constraint. Do not change past approval or completion records.

[Invariants]
  problem must be written as a question about a single proposition answered with yes or no. Do not use activity descriptions
  such as "look into" or "check" as the problem. Fix the judgment criterion in advance and do not flip the question after seeing the result.
  Do not conclude "no" when evidence to answer is lacking, and do not count the completion of an investigation as meeting the proposition.
  It has only one concrete question. Do not mix in other goals whose success or failure can be judged separately.
  The needed inputs, prior results and permissions are secured now, or checking exactly that is this problem.
  The observable result to obtain this time and the completion judgment are clear. If it can only be judged after finishing later items, split it again.
  The scope and the stopping point are clear, and the next problem stays a separate candidate.
  Do not make a separate Cycle for preparation actions that yield no independent question or verification result even when split further.
  "Smallest" does not mean a short sentence or a single file or command. Do not measure size by run time, file count or word count.
  The approved item and the Define point to the same problem. Do not carry out only part of the item and mark the whole as complete.
  Splitting, replacing or linking partial completion of an already approved item is not yet in the contract. If needed, report that block as it is
  (gil_plan_request_interview preserves the request) and do not change the approved scope, records or partial results.
  Reasoning that narrows the problem is not a ground for adding a new goal, new permission or unapproved work.

[Correct example]
  Chain goal "make an improvement plan from the sales data". The current item is exactly as approved in the cycle/interview/clarify example.
      Item A  Can the date and amount columns of the provided table be used for monthly totals? — observation: the needed date and amount columns exist and every target row meets the agreed format and missing-value tolerance — part_of: M1 > data check — command: python3 check_sales.py sales.csv — source: Make an improvement plan from the sales data
  Define neither narrows nor widens this item's problem and completion scope, and only names the secured input (sales.csv) concretely.
      problem: Can the date and amount columns of the provided table sales.csv be used for monthly totals?
      success_condition: the needed date and amount columns exist and every target row of sales.csv meets the agreed format and missing-value tolerance
  Item B (turning points and cause candidates) and item C (draft improvement plan) are problems for after this result arrives. Do not pull them forward here.

[Common failures]
  Writing the Chain goal as is in problem — data checking, analysis, charts and the improvement plan become one experiment.
  Because the approved item is large, defining only a small part of it, carrying it out, and then recording the whole item as complete.
  Splitting even preparation with no result to verify, such as opening a file or making a folder, into an experiment.
  Writing success_condition so it cannot be judged, such as "the improvement plan is good".

[Related topics]
  cycle/interview/clarify
  action/open-contract
  current
