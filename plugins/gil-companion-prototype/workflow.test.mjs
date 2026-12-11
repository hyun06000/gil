import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile, access} from 'node:fs/promises';
import {sync, render, begin, end} from './sync-workflow.mjs';

const workflow = await readFile(new URL('../../src/mcp/workflow.md', import.meta.url), 'utf8');

test('packaged Plugin skill contains the exact Core workflow', async () => {
  await sync();
});
test('workflow synchronization preserves host-specific instructions and is idempotent', () => {
  const skill = `frontmatter\n${begin}\nstale\n${end}\nhost-specific instructions\n`;
  const expected = `frontmatter\n${begin}\nnew workflow\n${end}\nhost-specific instructions\n`;
  assert.equal(render(skill, 'new workflow\n'), expected);
  assert.equal(render(expected, 'new workflow\n'), expected);
  assert.ok(render(skill, 'new workflow\n\n').includes(`new workflow\n\n${end}`));
  for (const malformed of ['no markers', `${end}${begin}`, `${begin}${begin}${end}`, `${begin}${end}${end}`])
    assert.throws(() => render(malformed, 'text'), /exactly one/);
});

// Wave 1 / D: the shared text must give every recorded state exactly one next call and must
// not offer the shortcuts that light models took in the field. This is a guidance regression,
// not a record of any real model run.
const rows = workflow.split('\n').filter(line => line.trim().startsWith('|')).map(line =>
  line.split('|').slice(1, -1).map(cell => cell.trim()));
const next = Object.fromEntries(rows.filter(([state, call]) => state && call && !state.startsWith('---') && state !== 'Current state' && state !== 'Situation').map(([state, call]) => [state, call]));

test('each Interview state maps to one next call and approval is never derived', () => {
  assert.match(next['Question is open'], /Ask and wait.*gil_close.*actual response/);
  assert.match(next['Synthesis is open and the user has not answered'], /gil_plan_propose.*wait for explicit approval; no project file changes/);
  assert.match(next['Synthesis is open and the user approved its statement'], /gil_close.*approved: yes/);
  assert.match(next['Synthesis is open and the user declined'], /approved: no.*gil_open. Question/);
  assert.match(next['Synthesis is closed and Outcome has not been opened'], /^`gil_open` Outcome$/);
  assert.match(next['Outcome is closed but the Interview Cycle is still open'], /Cycle Report; there is no extra Report step/);
  assert.match(next['Interview Cycle is closed and the agreed execution work remains'], /gil_open. Experiment; never .gil_start/);
  assert.match(workflow, /silence, earlier requests and the agent's own judgment are not approval/);
});

test('each Experiment state names the next call and Verify is opened before project file changes', () => {
  assert.match(next['Experiment Cycle just opened'], /Define.*no project file changes yet/);
  assert.match(next['Hypothesis is closed'], /`gil_open` Verify\. \*\*Wait for its success\*\* before changing project files/);
  assert.match(next['Verify is open'], /save the observation as project files.*evidence_files/);
  assert.match(next['Verify is closed'], /Analysis.*interpretation/);
  assert.match(next['Analysis is closed'], /Outcome.*lesson/);
  assert.match(next['Outcome is closed but the Experiment Cycle is still open'], /Cycle Report/);
  assert.match(next['Cycle closed `failure` · `revisit`'], /Call `gil_revisit` once.*No approval is awaited.*After the recovery, `gil_open` a new Cycle/);
  assert.match(workflow, /Chat alone cannot complete\s+Verify/);
  assert.match(workflow, /Refused: an empty file, a file unchanged since the baseline, or the chat summary alone/);
});

test('file boundary covers Closing and imports without restricting outside work or claiming an OS lock', () => {
  assert.match(workflow, /Creating, modifying, deleting, renaming or moving/);
  assert.match(workflow, /importing files made elsewhere, DOCX\/PDF production, chart PNGs, rendering/);
  assert.match(workflow, /Closing.*Define, Hypothesis, Analysis, Outcome, Cycle\/Chain Reports, approval waits, boundaries/s);
  assert.match(workflow, /Work outside the project and web research that leaves project files unchanged are outside/);
  assert.match(workflow, /not an OS write lock/);
  assert.match(workflow, /do not claim it was created there/);
  assert.doesNotMatch(workflow, /no research|before reading sources|never researches/);
  const quick = workflow.slice(workflow.indexOf('**Quick rules'), workflow.indexOf('**Project file boundary'));
  assert.match(quick, /next call \*\*or wait\*\*/);
  assert.match(quick, /File-free web research, reading\s+existing evidence at any stage, and unrelated outside work remain allowed/);
  assert.match(quick, /Ask and wait.*user.s actual reply/);
});

test('approved plans are detected from the record and schema, never required on legacy projects', () => {
  const section = workflow.slice(workflow.indexOf('**Approved plans'), workflow.indexOf('**Recover and keep'));
  assert.match(section, /`supported: true`/);
  assert.match(section, /`tools\/list` offers `gil_plan_propose`/);
  assert.match(section, /never require `gil_plan_\*`/);
  assert.match(section, /Do not infer this from the OS or the install kind/);
  for (const field of ['goal', 'in_scope', 'out_of_scope', 'constraints', 'success_criteria', '`id`, `question`, `observation`, `command`, `source`', 'There is\n     no `done_when` in an item'])
    assert.ok(section.includes(field), field);
  assert.match(section, /`exploration_checklist` lists the item IDs in the same\s+order, one per line/);
  assert.match(section, /Never write `approved`, `plan_revision` or `plan_digest`/);
  assert.match(section, /End the turn and wait for the Monitor button\.\*\* Chat agreement is not approval/);
  assert.doesNotMatch(section, /Call `gil_await_user/);
  assert.match(section, /`close_report` \*\*unchanged\*\*/);
  assert.match(section, /then `gil_close` the Interview Cycle Report\. For execution,\s+then `gil_open` Experiment/);
  assert.match(section, /\*\*byte for byte\*\* \(UTF-8\)/);
  assert.match(section, /The plan file is not execution evidence/);
  assert.match(section, /an earlier approval is never reused/);
  assert.match(section, /closes nothing\. Finish the current Step and Cycle truthfully/);
  assert.match(section, /the next call is\s+still the one the latest receipt names/);
  assert.match(section, /never an early Cycle\s+close/);
  assert.match(section, /there is no cancel or interrupt call/);
  assert.match(section, /not finished by a chat summary:\s+`gil_open` Interview as the Closing Interview.*`chain_verdict`.*Chain Report/s);
  assert.match(next['Cycle closed `success`'], /Closing Interview and Chain Report follow; a chat summary alone never completes the project/);
});

// 2026-11-15 roadmap item 1: the shared text asks for short Reports and for the Closing
// Interview to show the result before asking. Guidance regression only, not a model run.
test('reports are written short and the Closing Interview shows the result before asking', () => {
  const reports = workflow.slice(workflow.indexOf('**Write every Report short.**'), workflow.indexOf('**Use the actual close contract.**'));
  assert.match(reports, /Lead with what this Step newly established/);
  assert.match(reports, /point at saved evidence files or\s+earlier records instead of pasting logs/);
  assert.match(reports, /do not restate a Step Report inside the Cycle Report or a Cycle\s+Report inside the Chain Report/);
  assert.match(reports, /Keep failure causes,\s+uncertainty, unverified scope and warnings for the next work/);
  assert.match(reports, /There is no length cap and closed Reports are never rewritten/);
  assert.match(reports, /\*\*Show the result before asking to close\.\*\*/);
  assert.match(reports, /what was made and what it is for → the actual\s+deliverable and how to open it/);
  assert.match(reports, /the verification result and\s+the remaining limits → the question whether to close/);
  assert.match(reports, /do not ask "shall I show\s+it\?" or add a separate "did you see it\?" step/);
  assert.match(reports, /creating\s+new files, captures or re-runs belongs to an earlier Verify, never to the Closing Interview/);
  assert.match(next['Cycle closed `success`'], /first message shows the result before asking to close/);
  const plans = workflow.slice(workflow.indexOf('**Approved plans'), workflow.indexOf('**Recover and keep'));
  assert.match(plans, /Chain Report\. Its first message shows the result before asking \(rule 5\)/);
});

test('recovery rows connect each failure to the current fact and forbid loops and guarantees', () => {
  assert.match(next['`gil_start` refused because a project exists'], /gil_context. once.*never start again/);
  assert.match(next['Close response lost or uncertain'], /gil_status.*close again only if the step is still open/);
  assert.match(next['Plan decision or save result uncertain'], /gil_plan_read.*never assume approval/);
  assert.match(next['Approved earlier, proposal edited since'], /old approval is gone/);
  // Wave 2 / C (R4): a preserved request never replaces the legal next call or invites an early Cycle close.
  assert.match(next['Asked to re-interview during an Experiment'], /preserved and closes nothing.*each receipt's next call.*only when its receipt offers the Cycle Report.*then `gil_open` Interview/);
  assert.doesNotMatch(next['Asked to re-interview during an Experiment'], /cancel|interrupt|abort/i);
  assert.match(next['`gil_revisit` refused'], /Read the reason.*`gil_restore`.*Never edit records, fake success or repeat the same call/);
  assert.match(workflow, /Do not loop a tool to confirm a fact that a receipt already states/);
  assert.match(workflow, /never promise that a\s+screen, button or save "always works"/);
});

// 2026-11-16 roadmap item 2: a refusal is the router. The shared text must send a repairable input
// error back to the refusal's own skeleton, an approved-plan refusal to gil_plan_read, and keep
// observation and interpretation in their own Reports. Guidance regression only, not a model run.
test('an input refusal is fixed from its own skeleton and an approved-plan refusal is a state, not an input', () => {
  const input = next['`gil_close` input/Report rejected'];
  assert.match(input, /names the missing or invalid field and shows the current input skeleton/);
  assert.match(input, /fix only those fields and resend once; no manual lookup is needed/);
  assert.match(input, /`gil_help\(\{project_root, topic: "close"\}\)` only when the refusal shows no skeleton or the position may have changed/);
  assert.match(input, /Preserve typed `expected_owner`\/`visuals`/);
  const planKey = Object.keys(next).find(k => k.startsWith('`gil_close`/`gil_open` refused with an approved-plan reason'));
  assert.ok(planKey, 'approved-plan refusal row exists');
  assert.match(planKey, /승인 계획:/);
  const plan = next[planKey];
  assert.match(plan, /^Not an input error: do not fix and resend the same call/);
  assert.match(plan, /Read `gil_plan_read` once and follow the next action its reply names/);
  for (const state of ['no proposal → `gil_plan_propose`', 'waiting → end the turn and wait for the Monitor button', 'approved → `gil_close` with `close_report` verbatim', 'changes requested → `close_report` \\(`approved: no`\\), then a Question'])
    assert.match(plan, new RegExp(state), state);
  assert.match(plan, /Never write `approved` yourself/);
  assert.match(next['Plan decision or save result uncertain'], /approval still needed \(wait\), approval recorded \(`receipt.decision`\), save result unknown \(read again; do not re-propose\)/);
  const quick = workflow.slice(workflow.indexOf('**Quick rules'), workflow.indexOf('**Project file boundary'));
  assert.match(quick, /fix the field the refusal names and resend\s+the same call once; the refusal already shows the current input skeleton/);
  assert.match(quick, /An approved-plan refusal \(`Approved plan:` \/ `승인 계획:`\) is a\s+state, not an input error: read `gil_plan_read`/);
  assert.match(workflow, /The Verify Report's `result` holds observations only\s+\(numbers, output, screens, file changes\); what they mean for the hypothesis is the Analysis\s+`interpretation`, and success or failure is the Outcome `verdict`/);
  assert.match(workflow, /The interpretation does not repeat the\s+Verify observation/);
});

test('forbidden shortcuts never appear as instructions', () => {
  assert.doesNotMatch(workflow, /gil_cycle[^.]*action: close/);
  assert.doesNotMatch(workflow, /approved: yes` (when|if) (the )?(scope|answer) (is|seems) obvious/i);
  assert.match(workflow, /`gil_cycle` cannot accept a Report/);
  assert.match(workflow, /Never repeat a call that already succeeded/);
  assert.match(workflow, /^## GIL shared workflow\n/);
});


test('project deliverables default to tracked paths; necessary external outputs disclose the tracking gap before writing', () => {
  assert.match(workflow, /Project deliverables belong in the project by default/);
  assert.match(workflow, /intermediate renders and production scripts under `project_root` during an open Verify/);
  assert.match(workflow, /Before invoking a file-producing tool, choose its output path inside this project explicitly/);
  assert.match(workflow, /If external creation is genuinely necessary/);
  assert.match(workflow, /first tell the user the concrete reason and destination/);
  assert.match(workflow, /not tracked by GIL/);
  assert.match(workflow, /Do not create an external file just to evade a gate/);
  assert.match(workflow, /Unrelated external work remains allowed/);
});

test('conversation ending is independent of workflow completion and file protection', () => {
  assert.match(workflow, /Ending a chat turn is not GIL project completion/);
  assert.match(workflow, /No special pause phrase, exact final question, or `gil_await_user` call is required/);
  assert.match(workflow, /Do not create a Question, Interview or Experiment merely/);
  assert.match(workflow, /Recovery\/revisit approval and cycle boundaries do not require it/);
  assert.match(workflow, /GIL installs no global, project-local, Plugin or Skill hooks/);
  assert.match(workflow, /it does not intercept Bash, Write or Edit/);
  assert.doesNotMatch(workflow, /End the response with that exact question|expires the handoff|detaches this chat.s turn gate/);
});

test('GIL guidance is scoped to the selected project and never registers Host hooks', () => {
  assert.match(workflow, /only when the user is working on an explicitly selected GIL project/);
  assert.match(workflow, /do not call GIL tools or demand GIL Steps just to proceed/);
  assert.match(workflow, /Do not create hooks, enroll folders.*wrap ordinary shell commands/);
  assert.match(workflow, /Use the Host's normal execution and approval flow/);
  assert.match(workflow, /not an enforced file lock/);
  assert.doesNotMatch(workflow, /Installed Host hooks automatically enroll|use the installed Host adapter/);
});

// The copy-paste installer must not restore hooks that the product retired.
test('installation prompts remove only old GIL hooks and never install them', async () => {
  for (const path of ['../../distribution/INSTALL-GUIDE.md', '../../distribution/codex/INSTALL.md']) {
    const doc = await readFile(new URL(path, import.meta.url), 'utf8');
    assert.doesNotMatch(doc, /write-guard install|matches_current_core/);
    assert.match(doc, /write-guard uninstall --auto --host codex/);
    assert.match(doc, /비-GIL/);
    assert.match(doc, /강제 차단/);
  }
  const root = await readFile(new URL('../../INSTALL.md', import.meta.url), 'utf8');
  assert.doesNotMatch(root, /write-guard install|hooks\.json|settings\.json/);
  assert.match(root, /gil(-new)?\.exe" install/);
  const skill = await readFile(new URL('./skills/gil-companion/SKILL.md', import.meta.url), 'utf8');
  assert.doesNotMatch(skill.split('---')[1], /^hooks:/m);
});

test('the shipped Plugin has no hook configuration on either Host', async () => {
  for (const manifest of ['.codex-plugin/plugin.json', '.claude-plugin/plugin.json']) {
    const doc = JSON.parse(await readFile(new URL(manifest, import.meta.url), 'utf8'));
    assert.equal(doc.hooks, undefined);
  }
  await assert.rejects(access(new URL('hooks/hooks.json', import.meta.url)), {code:'ENOENT'});
});
