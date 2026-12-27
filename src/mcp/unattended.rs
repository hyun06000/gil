//! Unattended sessions: no Monitor and no person. Whoever started the server answers for the user.
//!
//! ```text
//! runner  GIL_MCP_DISPLAY=headless GIL_MCP_APPROVAL=unattended gil mcp --serve
//! model   the ordinary tools, minus every display and App tool
//! runner  gil_unattended_review(project_root)                         what waits for the user, exactly as stored
//!         gil_unattended_decide(project_root, subject, digest, decision)  the answer, for that exact digest
//! ```
//!
//! The two runner tools carry `visibility: ["runner"]`: the runner keeps them out of the tool list
//! it hands the model, as a Host keeps App tools out. This process cannot tell callers apart, so
//! the separation is the runner's routing and is not enforced here. Every approval written on this
//! path is marked `unattended_runner` (`crate::approval_source`); it is never recorded as a Monitor
//! button. The mode is chosen only by the environment of the process, never by a tool input, a
//! project file or the absence of a display, and it does not carry over to another session.
//!
//! Covered: the tracked-scope start proposal and the plan proposal of an open Synthesis — the two
//! things a user decides. Going back after a failure and restoring a changed world need no answer:
//! the agent's own gil_revisit and gil_restore carry them out. Scope changes, baseline retries and
//! archive halts have no answer here and keep waiting.
// A build without one of the three approvals keeps this module whole; the absent subject answers "nothing waits".
#![cfg_attr(not(all(feature = "approved-plan", feature = "tracking-policy", unix)), allow(dead_code, unused_variables, unreachable_code))]
use rmcp::model::{CallToolResult, Tool};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub(super) const ENV: &str = "GIL_MCP_APPROVAL";
pub(super) const MODE: &str = "unattended";
pub(super) const REVIEW: &str = "gil_unattended_review";
pub(super) const DECIDE: &str = "gil_unattended_decide";
pub(super) const NAMES: &[&str] = &[REVIEW, DECIDE];

/// The whole guidance of this mode. The shared workflow is written for a desktop session with a
/// Monitor and is some seventeen thousand tokens long; an unattended agent pays for its guidance
/// on every request, so it gets the same contract in the few rules it needs and nothing about a
/// screen. Receipts and refusals still carry the detail of each step.
pub(super) const INSTRUCTIONS: &str = include_str!("workflow_unattended.md");

/// The tools an unattended agent is given, each with a description of one or two sentences. The
/// shared catalog's descriptions repeat the workflow at length and name tools this mode does not
/// have. A tool that is not listed here is not offered and cannot be called in this mode.
const TOOLS: &[(&str, &str)] = &[
    ("gil_start", "Start a GIL project in the given absolute project_root. start_kind tracked_scope prepares a start whose tracked files follow a .gilignore the user approves; locale sets the language of the answers."),
    ("gil_start_prepare", "Propose the exact .gilignore text (rules) for a tracked-scope start. The user's decision arrives recorded."),
    ("gil_start_status", "Read the state of a start preparation: preparing, awaiting_approval, changes_requested, approved, blocked, policy_file_held, condition_changed, sync_outcome_unrecorded, attempt_outcome_unrecorded, canceled, started. Writes nothing."),
    ("gil_context", "Read where the project stands and the one next call. Read it whenever you are unsure, and at the start of a session on an existing project."),
    ("gil_status", "Read the open step and whether the files match the recorded world. Writes nothing."),
    ("gil_help", "Open one manual topic, or the one that fits the current place. topic close shows the fields of the Report the open step takes."),
    ("gil_open", "Open the next step with its contract object {objective, next_action, done_when}, or open a Cycle (kind interview or experiment; an experiment takes the requirement link object gil_plan_read.experiment_link shows)."),
    ("gil_close", "Close the open step or Cycle with its Report object. Use flat keys such as next_direction.action and next_direction.reason. In a Verify, evidence_files names the files that hold what was observed. For text reports omit expected_owner and visuals unless the project requires a visual Verify. Every visual-format Verify requires both even without images, as does a Report citing stored images."),
    ("gil_plan_propose", "In an open Interview Synthesis, propose the scope and the list of problems to solve: a tree of problems. The Interpretation lists the major problems (M1, M2, …); items are the leaves, {id, part_of, question, observation, command, source}, part_of being the path from the major problem down, each leaf decidable by ONE observation that the command makes here. To extend a plan, copy its existing items unchanged and add new ones."),
    ("gil_plan_read", "Read the proposal and its decision, the approved plan, which Experiments served which requirement, close_report (the Report to close an approved Synthesis with) and experiment_link (the contract to open an Experiment with)."),
    ("gil_plan_request_interview", "Record, during an Experiment, that the list of problems needs to change. It changes nothing by itself: finish the Cycle, then open a new Interview."),
    ("gil_revisit", "Go back where a closed Report said to: after an Experiment closed as failure with next_direction revisit, the tracked files return to the target Cycle's world, then open a new Cycle; after an Outcome named an earlier Step of its open Cycle, the files return to that Step's world, then open a new Hypothesis. A copy of what it takes away is kept. No approval."),
    ("gil_restore", "Return the tracked files to the recorded world of the current place, discarding changes made outside a Verify (or an open Verify's unconfirmed changes); a copy of what it discards is kept and the receipt names the folder. No approval."),
    ("gil_report_read", "Read one stored Report by its reference, or how a Cycle sits in the Chain. Changes nothing."),
    ("gil_evidence_read", "Read the stored bytes of a file a closed Verify named in evidence_files. Changes nothing."),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Review { project_root: String }
#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Subject { Start, Plan }
#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Decision { Approve, RequestChanges }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Decide { project_root: String, subject: Subject, digest: String, decision: Decision }

pub(super) fn valid(name: &str, input: &Value) -> bool {
    if serde_json::to_vec(input).map_or(true, |v| v.len() > 4096) { return false; }
    match name {
        REVIEW => serde_json::from_value::<Review>(input.clone()).is_ok(),
        DECIDE => serde_json::from_value::<Decide>(input.clone()).is_ok(),
        _ => false,
    }
}

fn root_of(given: &str) -> Result<PathBuf, String> {
    let path = Path::new(given);
    if !path.is_absolute() { return Err(crate::RootError::NotAbsolute.to_string()); }
    path.canonicalize().map_err(|_| super::actions::root_unreadable().to_owned())
}

fn started(root: &Path) -> bool {
    crate::project_state::state_for_root(root).map(|state| state.is_file()).unwrap_or(false)
}

/// The start proposal that waits for a decision, or for the retry of an approved application.
#[cfg(all(feature = "tracking-policy", unix))]
fn start(root: &Path) -> Option<(Value, u32, String, crate::start_prep::Purpose)> {
    let (value, grant) = crate::start_prep::review(root).ok()?;
    let (revision, digest, purpose) = grant?;
    Some((value, revision, digest, purpose))
}

#[cfg(feature = "approved-plan")]
fn plan_session(root: &Path) -> Result<crate::ProjectSession, String> {
    let state = crate::project_state::state_for_root(root).map_err(|e| e.to_string())?;
    crate::ProjectSession::open_plan_editor(root, &state).map_err(|e| e.to_string())
}

/// Everything that waits for the user in this project, read from the stored records. Writes nothing.
pub(super) fn pending(root: &Path) -> Vec<Value> {
    #[allow(unused_mut)]
    let mut waits: Vec<Value> = Vec::new();
    #[cfg(all(feature = "tracking-policy", unix))]
    if let Some((value, revision, digest, purpose)) = start(root) {
        let retry = purpose == crate::start_prep::Purpose::Apply;
        waits.push(json!({"subject":"start", "revision":revision, "digest":digest,
            "kind":if retry {"apply_approved"} else {"decide"}, "proposal":value["proposal"], "current":value["current"]}));
    }
    if !started(root) { return waits; }
    #[cfg(feature = "approved-plan")]
    if let Ok(session) = plan_session(root) {
        let project = session.project();
        if let Some(proposal) = project.approved_plan().and_then(|state| state.current(project)).filter(|p| p.receipt.is_none()) {
            waits.push(json!({"subject":"plan", "revision":proposal.revision, "digest":proposal.digest,
                "synthesis_ref":proposal.synthesis_ref, "draft":proposal.draft}));
        }
    }
    waits
}

/// The line a model-facing receipt gets while something waits. Names subjects only.
/// What every receipt repeats although this session's instructions already say it once. A session
/// that reads its instructions does not need them again with each of a few hundred answers: in a
/// measured trial they were most of what an opening receipt carried (2026-11-28).
const REPEATED: [&str; 6] = ["guide.file_boundary.rules", "guide.file_boundary.applicability", "cmd.opened_boundary",
    "cmd.opened_no_artifacts", "cmd.opened_verify_evidence", "cmd.opened_verify_do"];

/// What a receipt says the same way every time and that names no next call: the rules of a step
/// kind, of a Report, of the closing. An unattended session hears each once per project; the
/// receipts that follow keep only what is new and the next call. In measured trials these texts
/// came back about 200 times each, some 220k characters a trial (2026-11-30).
const SAID_ONCE: &[&str] = &["guide.define_exploration", "cmd.opened_define_note", "guide.report_brief", "guide.report_fields",
    "guide.closing_results_first", "cmd.opened_experiment_scope", "cmd.opened_analysis_boolean", "cmd.skeleton_cycle",
    "cmd.opened_outcome_note", "guide.verify_change", "guide.outcome_changed", "guide.hypothesis_change",
    "guide.interview_deepen", "cmd.opened_interview_note", "cmd.opened_synthesis_note", "cmd.opened_question_note",
    "cmd.opened_interpretation_note", "cmd.closed_interview_note", "cycle.basis_refs_rules",
    // The guidance of each step kind and of each close, the same every time it opens or closes,
    // and the notice of the project resume block: about a third of what nine trials received
    // was these, once per Experiment (2026-11-30). The skeleton and the next call stay.
    "guide.opened.experiment", "guide.opened.hypothesis", "guide.opened.verify", "guide.opened.analysis",
    "guide.closed.verify", "guide.closed.outcome_cycle", "guide.visuals.verify", "guide.visuals.analysis", "guide.visuals.outcome_cycle", "guide.closed.experiment_open_cycle_exploration",
    "cmd.exploration_after_success", "cmd.opened_define_requirement", "resume.ensured",
    // What each allowed value of a verdict and a direction means, listed beside every skeleton.
    "spec:미리 정한 성공 조건이 충족되었다 (Step 계층의 관측 판정)", "spec:미리 정한 성공 조건이 충족되지 않았다 (Step 계층의 관측 판정)",
    "spec:이 Cycle 의 Step Graph 를 끝내고 Cycle Report 경계로 옮겨 선다 (Step 계층 · Cycle 자체는 아직 열려 있다)",
    "spec:이 Cycle 안의 유효한 조상으로 돌아가 새 형제 가설을 시작한다 (Step 계층 · 대상은 `step:C2/S4` 꼴)"];

/// Which [`SAID_ONCE`] texts each project has already been told in this server.
static TOLD: std::sync::Mutex<std::collections::BTreeMap<String, std::collections::BTreeSet<&'static str>>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

/// The fixed sentences of a text: the whole text, or for a template with `{slots}` the pieces
/// between them that are long enough to be a sentence and not a word.
fn fixed_parts(template: &str) -> Vec<&str> {
    // A slot is `{name}`; braces around anything else (`{kind: cycle}`) are part of the sentence.
    let slots: Vec<(usize, usize)> = template.match_indices('{').filter_map(|(at, _)| {
        let end = template[at..].find('}')? + at;
        let name = &template[at + 1..end];
        (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then_some((at, end + 1))
    }).collect();
    let mut parts = Vec::new();
    let mut from = 0;
    for (start, end) in slots.iter().copied().chain([(template.len(), template.len())]) {
        let piece = template[from..start].trim();
        if piece.chars().count() >= 40 || (slots.is_empty() && !piece.is_empty()) { parts.push(piece); }
        from = end;
    }
    parts
}

/// Leaves out of `blocks` each [`SAID_ONCE`] text this project was told before, and notes the rest as told.
fn said_once(root: &str, blocks: &mut [String]) {
    let Ok(mut told) = TOLD.lock() else { return };
    let told = told.entry(root.to_owned()).or_default();
    let mut now = Vec::new();
    for key in SAID_ONCE {
        for locale in crate::locale::Locale::ALL {
            for text in fixed_parts(crate::locale::text_in(locale, key)) {
                if text.is_empty() || !blocks.iter().any(|block| block.contains(text)) { continue; }
                if told.contains(key) {
                    // A value's meaning follows "value — ": the dash goes with it.
                    for block in blocks.iter_mut() { *block = block.replace(&format!(" — {text}"), "").replace(text, ""); }
                } else {
                    now.push(*key);
                }
            }
        }
    }
    told.extend(now);
}

/// Sentences that send the agent to a Monitor button and to end its turn. An unattended session has
/// no Monitor, and the decision arrives in the same answer; the receipt said both at once (2026-11-30).
const MONITOR_WAITS: [&str; 2] = ["guide.plan.waiting", "ctx.plan.waiting"];

fn without_monitor_waits(said: &str) -> String {
    let mut out = said.to_owned();
    for locale in crate::locale::Locale::ALL {
        // Static guidance embedded in an opened Synthesis and a refused plan close
        // also names desktop buttons and a tool absent from the unattended catalog.
        for (desktop, runner) in [
            ("guide.opened.question", "guide.runner.question"),
            ("guide.opened.survey_question", "guide.runner.survey_question"),
            ("ctx.resume.details", "ctx.runner.details"),
            ("ctx.will_none", "ctx.runner.will_none"),
            ("guide.opened.synthesis", "guide.runner.synthesis"),
            ("cmd.opened_synthesis_note", "guide.runner.synthesis"),
            ("guide.refused.plan_close", "guide.runner.plan_close"),
            ("spec:사람이 이 제안을 승인했다 — 다음 자리는 판정(outcome)뿐이다", "guide.runner.approved"),
            ("spec:사람이 승인하지 않았다 — 왜 아닌지 다시 묻는다(question)", "guide.runner.changes"),
        ] {
            let original = crate::locale::text_in(locale, desktop).trim();
            if !original.is_empty() && out.contains(original) {
                out = out.replace(original, crate::locale::text_in(locale, runner));
            }
        }
        for key in MONITOR_WAITS {
            let template = crate::locale::text_in(locale, key).trim();
            if template.is_empty() { continue; }
            let pattern = template.split(|c| c == '{' || c == '}').enumerate()
                .map(|(i, part)| if i % 2 == 0 { regex::escape(part) } else { ".*?".to_owned() }).collect::<String>();
            if let Ok(re) = regex::Regex::new(&pattern) { out = re.replace_all(&out, "").into_owned(); }
        }
    }
    out
}

/// The shell around a receipt's fields, for an MCP session: a `gil close <<'EOF'` skeleton keeps
/// its fields under the subject it names, and a `Run` block of gil commands is left out.
fn without_cli(said: &str) -> String {
    let headings: Vec<&str> = crate::locale::Locale::ALL.iter().map(|locale| crate::locale::text_in(*locale, "receipt.run_heading").trim()).collect();
    let mut out: Vec<String> = Vec::new();
    let mut lines = said.lines().peekable();
    while let Some(line) = lines.next() {
        let bare = line.trim();
        if headings.contains(&bare) && lines.peek().is_some_and(|next| next.trim_start().starts_with("gil ")) {
            while lines.peek().is_some_and(|next| next.trim_start().starts_with("gil ")) { lines.next(); }
            continue;
        }
        if let Some(rest) = bare.strip_prefix("gil close <<'EOF'").or_else(|| bare.strip_prefix("gil open").and_then(|open| open.split_once("<<'EOF'").map(|(_, rest)| rest))) {
            let subject = rest.trim().trim_start_matches('#').trim();
            let indent = &line[..line.len() - line.trim_start().len()];
            out.push(if subject.is_empty() { format!("{indent}report:") } else { format!("{indent}report ({subject}):") });
            continue;
        }
        if bare == "EOF" { continue; }
        out.push(close_by_tool(line));
    }
    out.join("\n") + if said.ends_with('\n') { "\n" } else { "" }
}

/// "`gil close` (Report via stdin)", said by a status line the CLI and MCP share, is the tool here.
fn close_by_tool(line: &str) -> String {
    static STDIN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"`gil close`\s*[(（][^)）]*stdin[^)）]*[)）]").expect("pattern"));
    STDIN.replace_all(line, "`gil_close(project_root, report)`").into_owned()
}

fn without_repeats(said: &str) -> String {
    let said = &without_cli(&without_monitor_waits(said));
    let mut out = said.to_owned();
    for locale in crate::locale::Locale::ALL {
        for key in REPEATED {
            let repeated = crate::locale::text_in(locale, key);
            if repeated.is_empty() || repeated.contains('{') { continue; }
            out = out.replace(repeated, "").replace(repeated.trim(), "");
        }
    }
    // What the removals leave behind: lines holding only spaces, and runs of empty lines.
    let mut lines: Vec<&str> = Vec::new();
    for line in out.lines().map(str::trim_end) {
        if line.is_empty() && lines.last().is_some_and(|last| last.is_empty()) { continue; }
        lines.push(line);
    }
    lines.join("\n").trim().to_owned() + if out.ends_with('\n') { "\n" } else { "" }
}

/// The answer as this session's model reads it: the same facts, said once.
///
/// - The texts of [`REPEATED`] are left out of every receipt.
/// - A plan view names each approved item's text once, in `active_plan.items`, and in full only
///   while a Synthesis that copies the items is open (`copying_items`). `pending` lists
///   ids. For compact reads keep the observation alongside each requirement’s linked Experiments.
///   `executed_cycles` (the same links again) is left out.
pub(super) fn concise(name: &str, result: &mut CallToolResult, copying_items: bool, root: Option<&str>) {
    let before = result.structured_content.as_ref().map(Value::to_string);
    if let Some(fields) = result.structured_content.as_mut().and_then(Value::as_object_mut) {
        if name.starts_with("gil_plan_") {
            if let Some(pending) = fields.get_mut("pending").and_then(Value::as_array_mut) {
                for item in pending { if let Some(id) = item.get("id").cloned() { *item = id; } }
            }
            if let Some(requirements) = fields.get_mut("requirements").and_then(Value::as_array_mut) {
                for requirement in requirements.iter_mut().filter_map(Value::as_object_mut) {
                    // The plan document can be outside a headless agent's mounted files.
                    // Keep the deciding observation beside the results unless already sent in full.
                    if copying_items { requirement.remove("observation"); }
                    for text in ["question", "done_when", "command", "source"] { requirement.remove(text); }
                    // Each linked Experiment's selection text is the contract the agent wrote when it
                    // opened it; echoed back on every read it was the largest field at a close.
                    if let Some(experiments) = requirement.get_mut("experiments").and_then(Value::as_array_mut) {
                        for experiment in experiments.iter_mut().filter_map(Value::as_object_mut) { experiment.remove("selection"); }
                    }
                }
            }
            fields.remove("executed_cycles");
            // A proposal's answer does not send the agent's own draft back to it, nor the plan's items.
            if name == "gil_plan_propose" {
                if let Some(proposal) = fields.get_mut("proposal").and_then(Value::as_object_mut) { proposal.remove("draft"); }
                if let Some(plan) = fields.get_mut("active_plan").and_then(Value::as_object_mut) { plan.remove("items"); }
            }
            // A pending proposal that keeps the items unchanged (a closing one) does not carry them
            // a second time beside the active plan: at a close the two made a 34k answer (2026-11-30).
            let active_items = fields.get("active_plan").and_then(|plan| plan.get("items")).cloned();
            if let Some(draft) = fields.get_mut("proposal").and_then(|proposal| proposal.get_mut("draft")).and_then(Value::as_object_mut)
                && active_items.is_some() && draft.get("items") == active_items.as_ref() {
                draft.insert("items".into(), json!("unchanged: active_plan.items"));
            }
            // The approved proposal is the active plan: its draft repeats every item.
            let active_revision = fields.get("active_plan").and_then(|plan| plan.get("revision")).cloned();
            if let Some(proposal) = fields.get_mut("proposal").and_then(Value::as_object_mut)
                && active_revision.is_some() && proposal.get("revision") == active_revision.as_ref() {
                proposal.remove("draft");
            }
            // Outside a Synthesis that copies them, an item is named by its id, place and question.
            // Its observation, command and source are in the plan document and in the receipt of the
            // Define that serves it. Read seven times a trial, the full items were a quarter of all
            // GIL said to the model (2026-11-30).
            if !copying_items {
                if let Some(items) = fields.get_mut("active_plan").and_then(|plan| plan.get_mut("items")).and_then(Value::as_array_mut) {
                    for item in items.iter_mut().filter_map(Value::as_object_mut) {
                        item.retain(|key, _| matches!(key.as_str(), "id" | "part_of" | "question"));
                    }
                    fields.insert("items_in_full".into(), json!(crate::locale::text("plan_tool.items_in_full")));
                }
            }
        }
        if let Some(said) = fields.get("said").and_then(Value::as_str).map(without_repeats) { fields.insert("said".into(), said.into()); }
    }
    let after = result.structured_content.as_ref().map(short_fields_first);
    result.content = result.content.iter().map(|block| match block.as_text() {
        Some(said) if Some(&said.text) == before.as_ref() => rmcp::model::ContentBlock::text(after.clone().unwrap_or_default()),
        Some(said) => rmcp::model::ContentBlock::text(without_repeats(&said.text)),
        None => block.clone(),
    }).collect();
    // Said once per project: the text blocks and the structured `said` lose the same texts.
    if let Some(root) = root {
        let said = result.structured_content.as_ref().and_then(|v| v.get("said")).and_then(Value::as_str).map(str::to_owned);
        let mut blocks: Vec<String> = result.content.iter().filter_map(|block| block.as_text().map(|t| t.text.clone())).collect();
        let texts = blocks.len();
        blocks.extend(said);
        said_once(root, &mut blocks);
        if blocks.len() > texts && let Some(fields) = result.structured_content.as_mut().and_then(Value::as_object_mut) {
            fields.insert("said".into(), without_repeats(&blocks[texts]).into());
        }
        let mut next = blocks.into_iter().take(texts);
        result.content = result.content.iter().map(|block| match block.as_text() {
            Some(_) => rmcp::model::ContentBlock::text(without_repeats(&next.next().unwrap_or_default())),
            None => block.clone(),
        }).collect();
    }
    // Removing repeated guidance can empty a block before the actual receipt.
    // Never discard the only response, including a non-text payload.
    if result.content.iter().any(|b| b.as_text().is_none_or(|t| !t.text.trim().is_empty())) {
        result.content.retain(|b| b.as_text().is_none_or(|t| !t.text.trim().is_empty()));
    }
}

/// The fields as JSON text with the shortest first. An agent's harness cuts a long tool answer
/// (Codex keeps about 10k tokens), and the fields are otherwise written in name order: at the
/// close of a Chain `active_plan` with every item came before `close_report`, and the cut took the
/// report the agent was told to copy (2026-11-29, 3 of 15 Chains never closed). Written this way, a
/// cut answer loses only the end of its longest field.
fn short_fields_first(fields: &Value) -> String {
    let Some(map) = fields.as_object() else { return fields.to_string() };
    let mut written: Vec<(String, String)> = map.iter()
        .map(|(key, value)| (Value::String(key.clone()).to_string(), value.to_string())).collect();
    written.sort_by_key(|(_, value)| value.len());
    format!("{{{}}}", written.iter().map(|(key, value)| format!("{key}:{value}")).collect::<Vec<_>>().join(","))
}

pub(super) fn note(waits: &[Value]) -> Option<(String, Value)> {
    if waits.is_empty() { return None; }
    let subjects: Vec<&str> = waits.iter().filter_map(|wait| wait["subject"].as_str()).collect();
    Some((format!("Awaiting the user's decision ({}). This session has no Monitor: the decision is given outside this conversation. Tell the user what you proposed, end your turn and call nothing else until you are continued.", subjects.join(", ")),
        json!(subjects)))
}

pub(super) fn call(name: &str, input: Value) -> CallToolResult {
    let run = || -> Result<Value, String> {
        if name == REVIEW {
            let request: Review = serde_json::from_value(input).map_err(|e| e.to_string())?;
            let root = root_of(&request.project_root)?;
            return Ok(json!({"ok":true, "approval_source":crate::approval_source::UNATTENDED, "pending":pending(&root)}));
        }
        let request: Decide = serde_json::from_value(input).map_err(|e| e.to_string())?;
        let root = root_of(&request.project_root)?;
        let approve = request.decision == Decision::Approve;
        let stale = || "Nothing with this digest waits for the user. Nothing was recorded; read gil_unattended_review again.".to_owned();
        let result: Value = match request.subject {
            #[cfg(all(feature = "tracking-policy", unix))]
            Subject::Start => {
                use crate::start_prep as sp;
                let (_, revision, digest, purpose) = start(&root).ok_or_else(stale)?;
                if digest != request.digest { return Err(stale()); }
                match purpose {
                    sp::Purpose::Decide => sp::decide_from(&root, revision, &digest, approve, crate::approval_source::UNATTENDED),
                    sp::Purpose::Apply if approve => sp::apply(&root, revision, &digest),
                    sp::Purpose::Apply => return Err("This proposal is already approved; only its application can be retried. Nothing was recorded.".into()),
                }.map_err(|refusal| refusal.said)?
            }
            #[cfg(not(all(feature = "tracking-policy", unix)))]
            Subject::Start => return Err(stale()),
            #[cfg(feature = "approved-plan")]
            Subject::Plan => {
                let mut session = plan_session(&root)?;
                let project = session.project();
                let revision = project.approved_plan().and_then(|state| state.current(project))
                    .filter(|p| p.receipt.is_none() && p.digest == request.digest).map(|p| p.revision).ok_or_else(stale)?;
                let decision = if approve { crate::approved_plan::Decision::Approve } else { crate::approved_plan::Decision::RequestChanges };
                let decided = session.project_mut().decide_plan_from(revision, &request.digest, decision, crate::approval_source::UNATTENDED)?;
                session.commit().map_err(|e| e.to_string())?;
                json!({"revision":decided.revision, "digest":decided.digest, "receipt":decided.receipt})
            }
            #[cfg(not(feature = "approved-plan"))]
            Subject::Plan => return Err(stale()),
        };
        Ok(json!({"ok":true, "approval_source":crate::approval_source::UNATTENDED, "result":result, "pending":pending(&root)}))
    };
    match run() {
        Ok(value) => CallToolResult::structured(value),
        Err(why) => super::actions::refusal(why),
    }
}

/// The tool list of an unattended session: nothing that shows, prepares or reads a display,
/// nothing a Host would reserve for the App, and the two runner tools.
pub(super) fn catalog(tools: &[Tool]) -> Vec<Tool> {
    let app_only = |tool: &Tool| serde_json::to_value(tool).ok()
        .is_some_and(|wire| wire["_meta"]["ui"]["visibility"] == json!(["app"]));
    let display = |name: &str| name.starts_with("gil_monitor_") || matches!(name, "show_gil_monitor" | "gil_companion_status" | "show_gil_companion");
    let mut kept: Vec<Tool> = Vec::new();
    for (name, description) in TOOLS {
        // A tool this build does not have is simply absent; the schema is the build's own.
        let Some(tool) = tools.iter().find(|tool| tool.name == *name && !display(tool.name.as_ref()) && !app_only(tool)) else { continue };
        let mut tool = tool.clone();
        tool.description = Some((*description).into());
        kept.push(tool);
    }
    let root = json!({"type":"string","description":"The absolute project folder of this run."});
    for (name, description, properties, required, read) in [
        (REVIEW, "Runner-only, never given to the model: read what waits for the user in this unattended session, exactly as stored (start proposal, plan proposal). Writes nothing and approves nothing.",
            json!({"project_root":root}), vec!["project_root"], true),
        (DECIDE, "Runner-only, never given to the model: record the answer of whoever stands in for the user, for the exact digest gil_unattended_review returned. The record marks the approval unattended_runner, never a Monitor button.",
            json!({"project_root":root,"subject":{"type":"string","enum":["start","plan"]},"digest":{"type":"string"},
                "decision":{"type":"string","enum":["approve","request_changes"]}}),
            vec!["project_root","subject","digest","decision"], false),
    ] {
        kept.push(serde_json::from_value(json!({"name":name,"description":description,
            "inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false},
            "annotations":{"readOnlyHint":read,"destructiveHint":!read,"openWorldHint":false},
            "_meta":{"ui":{"visibility":["runner"]}}})).expect("unattended catalog"));
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unattended_synthesis_uses_the_recorded_decision() {
        for locale in crate::locale::Locale::ALL {
            for key in ["guide.opened.synthesis", "cmd.opened_synthesis_note", "guide.refused.plan_close"] {
                let original = crate::locale::text_in(locale, key);
                let receipt = without_monitor_waits(original);
                assert!(receipt.contains("gil_plan_read") && !receipt.contains("gil_await_user")
                    && !receipt.contains("Monitor"), "{receipt}");
            }
        }
    }

    /// The guidance says what the product does now: a restore keeps what it took away, an out-of-date
    /// whole check is named in untried, and a Define is not a copy of its item (2026-11-30).
    #[test]
    fn the_unattended_guidance_says_what_the_product_does() {
        for said in ["keeps a copy of what it took away", "name it in `untried`", "not a copy of the item"] {
            assert!(INSTRUCTIONS.contains(said), "{said}");
        }
        assert!(!INSTRUCTIONS.contains("make again in the next Verify"), "a restore no longer loses what it took away");
    }

    #[test]
    fn compact_reads_keep_the_criterion_beside_the_results() {
        for full in [false, true] {
            let item = json!({"id":"R1", "question":"Q", "observation":"observable", "command":"run", "source":"source"});
            let mut result = CallToolResult::structured(json!({
                "active_plan":{"items":[item.clone()]}, "requirements":[item]
            }));
            concise("gil_plan_read", &mut result, full, None);
            let data = result.structured_content.unwrap();
            let (a, b) = (&data["active_plan"]["items"][0], &data["requirements"][0]);
            assert_eq!(a.get("observation").is_some(), full);
            assert_eq!(b.get("observation").is_some(), !full);
            assert_eq!(if full { &a["observation"] } else { &b["observation"] }, "observable");
            assert!(b.get("command").is_none());
        }
    }

    #[test]
    fn comparison_guidance_separates_the_rule_from_measurement() {
        for phrase in ["candidate minus baseline", "leave repeatability unknown", "missing cases",
                       "the tested variant is the one delivered", "no participant evidence"] {
            assert!(INSTRUCTIONS.contains(phrase), "{phrase}");
        }
        let close = TOOLS.iter().find(|(name, _)| *name == "gil_close").unwrap().1;
        assert!(close.contains("next_direction.action") && close.contains("omit expected_owner"));
    }

    /// A third of the characters nine trials received were the same step guidance again, once per
    /// Experiment (2026-11-30). It is said the first time; a text with a slot is matched by its
    /// fixed sentences.
    #[test]
    fn step_guidance_and_slotted_notices_are_said_once_per_project() {
        let verify = crate::locale::text_in(crate::locale::Locale::En, "guide.opened.verify").to_owned();
        let notice = crate::locale::with(crate::locale::Locale::En, || crate::tr!("resume.ensured", results = "AGENTS.md ready"));
        let receipt = format!("{verify}\nOpened: step:C2/S3 · verify\n{notice}");
        let root = "/said-once-test";
        let mut first = vec![receipt.clone()];
        said_once(root, &mut first);
        assert!(first[0].contains("Now actually perform") && first[0].contains("It applies from the next session"), "{}", first[0]);
        let mut second = vec![receipt.replace("C2", "C3")];
        said_once(root, &mut second);
        assert!(!second[0].contains("Now actually perform") && !second[0].contains("It applies from the next session"), "{}", second[0]);
        assert!(second[0].contains("Opened: step:C3/S3 · verify"), "{}", second[0]);
    }

    /// Braces that are text, not a slot (`expected_owner {kind: cycle}`), stay inside the sentence:
    /// a receipt once read "this close succeeded.  {kind: cycle}" after its sentence was cut around them.
    #[test]
    fn a_literal_brace_is_part_of_the_sentence_not_a_slot() {
        let template = crate::locale::text_in(crate::locale::Locale::En, "guide.visuals.outcome_cycle");
        assert!(template.contains("{kind: cycle}"), "{template}");
        assert_eq!(fixed_parts(template), vec![template.trim()]);
        let root = "/literal-brace-test";
        let receipt = format!("GIL progress: this close succeeded. {template}\nClosed: step:C3/S5 · outcome");
        let mut first = vec![receipt.clone()];
        said_once(root, &mut first);
        let mut second = vec![receipt];
        said_once(root, &mut second);
        assert!(!second[0].contains("{kind: cycle}") && second[0].contains("Closed: step:C3/S5"), "{}", second[0]);
        assert_eq!(fixed_parts("Opened {cycle} for the item. The rest of this sentence is long enough to count."), vec!["for the item. The rest of this sentence is long enough to count."]);
    }

    /// The receipts a CLI and an MCP session share told the MCP agent to run `gil open` and to
    /// write a heredoc (1,209 times in nine trials, 2026-11-30), while the workflow says never to
    /// run a gil command. The MCP answer keeps the fields and drops the shell around them.
    #[test]
    fn an_mcp_answer_carries_no_shell_command() {
        let said = "Closed: step:C1/S4\n\nNext\n  Write the Report. In MCP, use gil_close(project_root, report).\n\n  gil close <<'EOF'   # cycle:C1 · interview\n  verdict: …\n  outcome_ref: step:C1/S4\n  EOF\n\nRun\n  gil close\n";
        let out = without_cli(said);
        assert!(!out.contains("<<'EOF'") && !out.contains("\n  EOF") && !out.contains("Run\n") && !out.contains("  gil close\n"), "{out}");
        assert!(out.contains("verdict: …") && out.contains("outcome_ref: step:C1/S4") && out.contains("cycle:C1 · interview"), "{out}");
        let ko = without_cli("다음\n  gil open hypothesis\n\n실행\n  gil open <kind>\n");
        assert!(!ko.contains("실행") && !ko.contains("gil open <kind>"), "{ko}");
    }

    /// `gil_status` told an MCP agent to close with "`gil close` (Report via stdin)" (2026-12-01).
    #[test]
    fn an_mcp_answer_names_gil_close_not_the_cli_and_its_stdin() {
        for language in crate::locale::Locale::ALL {
            let said = crate::locale::text_in(language, "moves.close_here").to_owned() + crate::locale::text_in(language, "status.next_after_dirty");
            let out = without_cli(&said);
            assert!(!out.contains("stdin") && !out.contains("`gil close`") && out.contains("gil_close"), "{language}: {out}");
        }
    }

    /// A value's meaning, said once, left "success —" with nothing after the dash (2026-12-01).
    #[test]
    fn a_meaning_said_before_leaves_no_dangling_dash() {
        let meaning = crate::locale::spec("미리 정한 성공 조건이 충족되었다 (Step 계층의 관측 판정)").to_owned();
        let receipt = format!("Opened: step:C2/S5 · outcome\n  verdict\n    success — {meaning}\n");
        let root = "/dangling-dash-test";
        let mut first = vec![receipt.clone()];
        said_once(root, &mut first);
        let mut second = vec![receipt];
        said_once(root, &mut second);
        assert!(second[0].contains("    success\n") && !second[0].contains("—"), "{}", second[0]);
    }

    #[test]
    fn a_cut_answer_loses_only_the_end_of_its_longest_field() {
        let fields = json!({"active_plan":{"items":["x".repeat(5000)]}, "close_report":{"approved":"yes"}, "ok":true});
        let written = short_fields_first(&fields);
        assert_eq!(serde_json::from_str::<Value>(&written).unwrap(), fields, "the same fields");
        let report = written.find("close_report").unwrap();
        assert!(written.find("\"ok\"").unwrap() < report && report < written.find("active_plan").unwrap(), "{written}");
    }
}

#[test]
fn concise_omits_blank_text_without_losing_the_receipt() {
    use rmcp::model::ContentBlock;
    let mut result = CallToolResult::success(vec![ContentBlock::text("  "), ContentBlock::text("receipt")]);
    concise("gil_open", &mut result, true, None);
    assert_eq!(result.content.len(), 1);
    assert_eq!(result.content[0].as_text().unwrap().text, "receipt");
}

#[test]
fn runner_question_and_context_use_available_tools() {
    for lang in crate::locale::Locale::ALL {
        for key in ["guide.opened.question","guide.opened.survey_question","ctx.resume.details","ctx.will_none"] {
            let shown=without_monitor_waits(crate::locale::text_in(lang,key));
            assert!(!shown.is_empty() && !shown.contains("gil_await_user") && !shown.contains("gil_story") && !shown.contains("gil open"), "{shown}");
        }
    }
}
