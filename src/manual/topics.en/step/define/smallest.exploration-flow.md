---
id: step/define/smallest
aliases:
  - define
title: Define the smallest problem you can run now
summary: Define does not copy the Chain goal or the proposal. Based on the approved requirement this Experiment is linked to (exploration contract) or the bound item (item-queue contract), it writes one smallest problem you can carry out and judge now.
offered: false
related:
  - cycle/interview/clarify
  - action/open-contract
  - current
---

[When to read]
  When you open an Experiment and write the Define's problem and success_condition.
  When one experiment seems to do too much, or, on the contrary, seems about to split even worthless preparation actions.

[Which contract]
  The run contract is recorded when the Chain is opened and does not change. Check it with gil_plan_read.
      contract: exploration  exploration contract — an Experiment is linked to one approved requirement when opened
      (no contract field)    item-queue contract — an Experiment is bound automatically to the first unrun item when opened
  Chains this Core newly opens use the exploration contract, and Chains opened before it keep the item-queue contract.
  Do not imitate one contract with the rules of the other. Do not change past approval or completion records.

[Do now]
      problem            the question to solve and its scope — so the secured inputs, the first action and the stopping point are visible
      success_condition  an observable judgment condition for the same problem — a criterion that separates yes from no, not the completion of the investigation itself
  Exploration contract — read the current_experiment of gil_plan_read (the linked requirement and the reason for the choice) and the Interview record.
  Write one smallest problem that contributes to that requirement and that you can carry out and judge now. Do not copy the whole requirement.
  Decide the next problem from this observation. Several small Defines can contribute to the same requirement in turn.
  Read the evidence of earlier experiments from the originals — open experiments[].cycle_ref of gil_plan_read with gil_report_read to get Step addresses,
  then look at each needed original Report one at a time and the stored evidence of gil_evidence_read (that Verify's Snapshot). The same holds for failed experiments you returned from.
  Item-queue contract — write one problem within the same problem and completion scope as the bound item (current_item).
  Put the hypothesis about the working method in Hypothesis and the actual run in Verify.

[Invariants]
  problem must be written as a question about a single proposition answered with yes or no. Do not use activity descriptions
  such as "look into" or "check" as the problem. Fix the judgment criterion in advance and do not flip the question after seeing the result.
  Do not conclude "no" when evidence to answer is lacking, and do not count the completion of an investigation as meeting the proposition.
  It has only one concrete question. The needed inputs, prior results and permissions exist now, or checking them is this problem.
  Do not make a separate Cycle for preparation actions that yield no independent verification result even when split further.
  "Smallest" is not sentence length, file count or run time. Narrowing reasoning does not add new goals or permissions.
  Exploration contract — the success of one experiment is not the completion of the requirement. The user approves the answer for each requirement in the Closing Interview.
  Do not pile up a separate "current answer" or provisional summary per requirement and use it as the premise of the next Define. Being in the record is not a judgment that it is true.
  If it is not met, close it as failure, go back (cycle/revisit), and open another small question.
  Do not propose the plan again by refining, changing methods or changing order. Changes to the requirements, scope, permissions or judgment criteria themselves
  are agreed in an Interview, not in Define. The Core checks only the references of the link, not whether it means a contribution.
  Item-queue contract — the item and the Define point to the same problem. Do not carry out only part and mark the whole item as complete.
  Splitting or replacing an approved item is not in this contract. Report the block as it is (gil_plan_request_interview preserves the request).

[Correct example]
  Exploration contract — the first Experiment linked to requirement R1 "Can the monthly trend be read with confidence from the provided sales table?".
      problem: Does the date column of sales.csv contain values outside the allowed format (YYYY-MM-DD)?
      success_condition: the date column of sales.csv contains one or more values outside the YYYY-MM-DD format, and those values and their row numbers are recorded in the evidence
  Even on success, R1 is not complete. Following the observation (3 format deviations), link the next Experiment to the same R1.
      problem: Can the 3 values outside the format be converted to YYYY-MM-DD without losing information?
  Item-queue contract — an Experiment bound to item A "Can the date and amount columns of the provided table be used for monthly totals?".
      problem: Can the date and amount columns of the provided table sales.csv be used for monthly totals?

[Common failures]
  Writing the Chain goal or the approved requirement's sentence as is in problem — it becomes too large to judge with one experiment.
  (exploration contract) Reporting that the requirement is done because one small experiment succeeded.
  (exploration contract) Opening a goal that was not in the requirement as a "small Define" — a link can only point to an approved requirement.
  (item-queue contract) Defining only a small part of an approved item, carrying it out, and then recording the whole item as complete.
  Splitting preparation with no result to verify into an experiment, or writing success_condition so it cannot be judged.

[Related topics]
  cycle/interview/clarify
  action/open-contract
  current
