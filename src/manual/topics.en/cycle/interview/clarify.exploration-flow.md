---
id: cycle/interview/clarify
aliases:
  - interview
title: Make the request concrete with a deep interview, then propose briefly
summary: Turn a vague wish into the real situation, examples and counterexamples, scope, constraints, priorities and completion conditions, then propose the goal and the requirements to approve (exploration contract) or small execution items (item queue contract) as short statements that can be judged at a glance.
offered: false
related:
  - step/define/smallest
  - action/open-contract
  - current
---

[When to read]
  When you decide what to ask and what to propose at the Question, Interpretation and Synthesis places of an Interview.
  When the user's request, like "make it convenient", "analyze it well" or "automate everything", is not a completion criterion as it stands.

[Which contract]
  The execution contract is recorded when the Chain opens and does not change. Check it with gil_plan_read.
      contract: exploration  exploration contract — items are requirements to approve (questions to answer and judgment criteria)
      (no contract field)    item queue contract — items are small items to run in order
  Chains this Core newly opens use the exploration contract, and Chains opened before that keep the item queue contract.

[Do now]
  Question — ask one open issue that affects the next decision.
      The real use situation and input · examples of the wanted result and counterexamples that are not wanted · included/excluded scope ·
      constraints · priorities · completion conditions the user can judge
  Reuse answers already received. Do not add questions to a request that is concrete enough.
  Interpretation — write apart the facts confirmed by the user's answers · the agent's interpretation and recommendation · what is still unknown.
  If an ambiguity that matters for approval remains, open a Question again before the Synthesis.
  Synthesis — propose the goal to agree on · scope this time · important constraints · decisions to confirm as short statements.
  In the approved-plan profile, put them into draft.scope · draft.items(id · question · observation · command · source, and part_of in a first plan) · draft.synthesis. The input shape is the same.
  Exploration contract — one requirement: the question this Chain answers → the criterion by which the user judges that answer.
      Agree on the data scope, the quality of evidence, and the criteria for reporting uncertainty and limits.
      Do not settle in advance the right answer of the exploration, the patterns or causes to be found, or the experiment procedure and order.
  Item queue contract — execution item: one problem → expected result → observable completion judgment. The first item must be startable right away.

[Invariants]
  Do not bundle several independent goals into one item or requirement. Do not hide decisions that can be objected to separately in one statement.
  Link statements with basis_refs to real Question and Interpretation references. Making it short does not make it an agreement.
  Being brief does not leave out the approval scope, constraints, completion conditions, risks or uncertainty. Do not repeat the whole interview.
  The Core does not judge the size of a problem in natural language. Filling a character count or question count is not a pass.
  Exploration contract — small experiments are decided after approval, following observations. Do not propose again for splitting, method or order changes.
  Get a new approval in an Interview only when the requirement, scope, permissions or judgment criteria themselves change.
  Item queue contract — if a premise is uncertain, a small item that checks it is the first item. Do not assume earlier results in advance.
  The interview of the next Chain starts from the earlier answers, evidence, limits and remaining questions. Do not reuse the approval of the earlier Chain.
  Read the per-requirement answers, evidence and limits of the Closing Interview and the starting point of the next Chain from the original records, not from a separately kept
  summary — the Report text from gil_report_read(owner: chain | cycle | step) and the stored evidence from gil_evidence_read.
  Read tools do not combine or judge answers. The user approves ending and judgment.

[Correct example]
  Request "Make an improvement plan from the sales data"
      Question: which table (columns, period) to use, where the improvement plan will be used and examples of unwanted results, what scope to leave out this time
  Requirements of the exploration contract
      R1  Can the monthly trend be read with trust from the given sales table — observation: the format and missing-value state of the date and amount columns and their limits are reported with evidence
      R2  What are the spans where sales turned down and their candidate causes — observation: the spans, supporting figures and unconfirmed hypotheses are reported apart
  Items of the item queue contract
      A  Can the date and amount columns of the given table be used for monthly totals — observation: every target row meets the agreed format and missing-value tolerance
      B  (taking the result of A) The spans where sales turned down in the monthly trend and candidate causes — observation: the spans and the supporting figures are saved

[Common failures]
  Moving "make it convenient" as it is into success_criteria — the user cannot judge it.
  A long background buries the goal, scope and decisions — a short proposal that drops constraints is the same failure.
  (Exploration contract) Writing the experiment procedure in order in the requirement place, or writing a conclusion as the requirement, like "show that the drop is due to price".
  (Item queue contract) Bundling "data check, cause analysis, charts, improvement plan" into one item.

[Related topics]
  step/define/smallest
  action/open-contract
  current
