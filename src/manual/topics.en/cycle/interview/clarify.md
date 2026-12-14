---
id: cycle/interview/clarify
aliases:
  - interview
title: Make the request concrete with a deep interview, then propose briefly
summary: Turn a vague wish into the real situation, examples and counterexamples, scope, constraints, priorities and completion conditions, then propose the goal and small execution items as short statements that can be judged at a glance.
offered: false
related:
  - step/define/smallest
  - action/open-contract
  - current
---

[When to read]
  When you decide what to ask and what to propose at the Question, Interpretation and Synthesis places of an Interview.
  When the user's request, like "make it convenient", "analyze it well" or "automate everything", is not a completion criterion as it stands.

[Do now]
  Question — ask one open issue that affects the next decision.
      The real use situation and input · examples of the wanted result and counterexamples that are not wanted · included/excluded scope ·
      constraints · priorities · completion conditions the user can judge
  Reuse answers already received. Do not add questions to a request that is already concrete enough.
  If the user does not know how, present concrete options and their differences.

  Interpretation — write three things apart.
      Facts confirmed by the user's answers · the agent's interpretation and recommendation · what is still unknown
  If an ambiguity that matters for running or approving the next item remains, open a Question again before the Synthesis.

  Synthesis — propose with short statements.
      Goal to agree on · scope this time · important constraints · decisions to confirm
      Execution item: one problem → the one observation that decides it → the command that makes that observation here (input, preconditions and first action beside it)
  In the approved-plan profile, the same content goes into draft.scope · draft.items · draft.synthesis. Do not make new fields.
  An item is id · question · observation · command · source; when the Interpretation wrote major_problems (M1: … lines),
  the first plan names each item's major problem in part_of (done_when is not an item field).

[Exploration and the current implementation]
  In exploratory data analysis, do not assume in advance the patterns or causes to be found as the right answer. Agree on the purpose, data scope,
  constraints and judgment criteria. The current product keeps the per-item approval and binding below. The new design that builds
  several Defines under a stable requirement is not implemented yet, so do not bypass the current tool checks.
  The interview of the next Chain starts from the earlier answers, evidence, provisional interpretations and remaining questions, and agrees anew on
  follow-up experiments and substitute data. Do not treat an earlier proposal as a new approval to run.

[Invariants]
  The first item must be startable right away with the current data, permissions and scope.
  If a premise is uncertain, a small item that checks it is the first item. Do not settle later items as if they were runnable.
  An item that needs an earlier result states that dependency and does not assume the result in advance.
  Do not bundle several independent goals into one item. Do not just list feature names.
  Do not hide several decisions that can be objected to separately in one statement. Do not bury an important open question in the approval wording.
  Link statements with basis_refs to real Question and Interpretation references. Making it short does not make it an agreed requirement.
  Being brief does not leave out the approval scope, constraints, completion conditions, risks or uncertainty. Do not repeat the whole interview or the same background.
  A fixed number of questions, questions unrelated to solving, or repeating requirements already confirmed is not a basis for a deep interview.
  The Core does not judge the size of a problem in natural language. Filling a character count or question count is not a pass.

[Correct example]
  Request "Make an improvement plan from the sales data"
      Question: which table (columns, period) to use, where the improvement plan will be used and examples of unwanted results, what scope to leave out this time, how to check the data (the user's check_sales.py)
      Item A  Can the date and amount columns of the given table be used for monthly totals — observation: the needed date and amount columns exist and every target row meets the agreed format and missing-value tolerance — part_of: M1 > data check — command: python3 check_sales.py sales.csv — source: Make an improvement plan from the sales data
      Item B  (taking the result of A) The spans where sales turned down in the monthly trend and candidate causes — observation: the spans and the supporting figures are saved in out/decline.md — part_of: M1 > trend — command: cat out/decline.md — source: Make an improvement plan from the sales data
      Item C  (taking the result of B) Draft improvement plan — observation: an improvement plan per candidate cause and the points to review remain in out/proposal.md — part_of: M1 > improvement plan — command: cat out/proposal.md — source: Make an improvement plan from the sales data

[Common failures]
  Bundling "data check, cause analysis, charts, improvement plan" into one item — there is no result to look at to say it is done.
  Moving "make it convenient" as it is into success_criteria — the user cannot judge it.
  A long background buries the goal, scope and decisions — a short proposal that drops constraints is the same failure.
  Writing only short statements without basis — if basis_refs do not point to real answers, it is not an agreement.

[Related topics]
  step/define/smallest
  action/open-contract
  current
