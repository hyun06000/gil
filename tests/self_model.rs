//! The self pool of format 12/13 — Knowledge, Memory, Relations, managed at every Step close.
//!
//! Spec: `spec/proposals/Self_Knowledge_Memory_Objects_v0.2.md`. What these tests measure:
//!
//! 1. A project started by this build is format 12, and every Journey carries a self block.
//! 2. A Step close records new items and the management of every short-term item in the same
//!    transaction as the Report, the Will end and the Journey revision. A refusal changes nothing.
//! 3. Long-term items are demoted before they are forgotten; user-sourced memory is forgotten only on a
//!    closed Question; revising starts a new short item that replaces the old one.
//! 4. The record survives save and load, and a hand-edited file that breaks the rules is not read.
//! 5. The session checks Knowledge sources against the Snapshot's files: the path exists, text is cited
//!    with lines inside the file, images and binaries are cited whole.
//! 6. `gil close --self` and MCP `gil_close.self` carry the same update; `gil context` shows the pool.
//!
//! The bare `approved: yes` fixture is used, so the approved-plan profile does not build this file.
#![cfg(all(feature = "self-model", not(feature = "approved-plan")))]

#[path = "body_shim.rs"]
mod body_shim;
mod common;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use gil::self_model::{ItemId, SelfUpdate, Tier, WorldCheck};
use gil::{ActionError, CycleKind, NodeKind, Project, ProjectSession, Report, SessionError, StepRef, load, save};
use serde_norway::Value;

fn accept_all() -> Box<WorldCheck<'static>> {
    Box::new(|_, _, _, _| Ok(()))
}

fn report(project: &Project, kind: NodeKind) -> Report {
    common::full_report(project.cycles().rules(), project.current_cycle().kind(), kind)
}

fn update(yaml: &str) -> SelfUpdate {
    SelfUpdate::parse(yaml).expect("test YAML parses")
}

/// Closes the open Step with this self update. Interview Synthesis gets the bare approval fixture.
fn close_with(project: &mut Project, kind: NodeKind, yaml: &str) -> Result<gil::Closed, ActionError> {
    let mut body = report(project, kind);
    if kind == NodeKind::Synthesis {
        let cycle = project.current_cycle();
        let basis: Vec<String> = cycle.steps().nodes().iter()
            .filter(|n| matches!(n.kind, NodeKind::Question | NodeKind::Interpretation) && n.is_closed())
            .map(|n| cycle.step_ref(n.id).to_string()).collect();
        body.insert(common::APPROVED, common::APPROVAL);
        body.insert(common::BASIS_REFS, basis.join("\n"));
    }
    project.close_step_with_self(body, None, None, &update(yaml), &*accept_all())
}

fn open(project: &mut Project, kind: NodeKind) -> StepRef {
    common::opened(project, kind)
}

fn pool(project: &Project) -> Vec<(String, &'static str)> {
    let record = project.current_existence().journey().self_record().expect("format 12 keeps a self pool");
    record.pool().into_iter().map(|(id, tier)| (id.id(), tier.as_str())).collect()
}

fn id(text: &str) -> ItemId {
    ItemId::parse(text).unwrap()
}

fn frozen(project: &Project) -> String {
    format!("{project:?}")
}

/// Question with a told claim, Interpretation with a knowledge item and a promotion.
fn interview_with_self() -> (Project, StepRef) {
    let mut project = Project::start(common::spec(), common::first_world());
    let question = open(&mut project, NodeKind::Question);
    close_with(&mut project, NodeKind::Question, r#"
relations:
  - { with: "participant:U1", description: "the user" }
new:
  - { kind: memory, form: claim, text: "sales files are under data/", source: { relation: "participant:U1", said_in: this } }
"#).expect("the Question closes with a told claim");
    (project, question)
}

#[test]
fn a_new_project_is_format_12_and_starts_with_an_empty_pool() {
    let project = Project::start(common::spec(), common::first_world());
    assert!(project.records_self());
    let path = common::scratch("self-format").join(gil::STATE_PATH);
    save(&project, &path).unwrap();
    let file: Value = serde_norway::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(file["format"], Value::from(gil::SELF_FORMAT));
    assert_eq!(file["existences"]["X1"]["journey"]["self"]["items"], Value::Sequence(vec![]));
    assert!(file["existences"]["X1"]["journey"]["ended_wills"].is_sequence());
    let loaded = load(common::spec(), &path).unwrap();
    assert!(loaded.records_self());
}

#[test]
fn a_step_close_decides_short_items_in_the_same_transaction() {
    let (mut project, question) = interview_with_self();
    assert_eq!(pool(&project), [("M1".into(), "short")]);
    let journey = project.current_existence().current_journey();
    let revision = project.current_existence().current_revision().unwrap();
    assert_eq!(revision.memory_head().map(|m| m.to_string()), Some("memory:M1".into()));
    assert_eq!(revision.relations_head().map(|r| r.to_string()), Some("relation:R1".into()));

    // A close that names no item — the ordinary close included — keeps every short item short.
    open(&mut project, NodeKind::Interpretation);
    let mut trial = project.clone();
    let plain = report(&trial, NodeKind::Interpretation);
    trial.close_action_step(plain).unwrap();
    assert_eq!(pool(&trial), [("M1".into(), "short")]);

    close_with(&mut project, NodeKind::Interpretation, r#"
new:
  - { kind: knowledge, text: "README names the input folder", source: { snapshot: snapshot:A1, path: README.md, at: L1 } }
manage: { promote: [memory:M1] }
"#).unwrap();
    assert_eq!(pool(&project), [("K1".into(), "short"), ("M1".into(), "long")]);
    assert_ne!(project.current_existence().current_journey(), journey, "the close raised one revision");

    // Long cannot be forgotten directly, nor in the close that demotes it.
    open(&mut project, NodeKind::Synthesis);
    let before = frozen(&project);
    for yaml in ["manage: { keep: [K1], forget: [M1] }", "manage: { keep: [K1], demote: [M1], forget: [M1] }"] {
        assert!(close_with(&mut project, NodeKind::Synthesis, yaml).is_err(), "{yaml}");
        assert_eq!(frozen(&project), before, "{yaml}");
    }
    close_with(&mut project, NodeKind::Synthesis, "manage: { keep: [K1], demote: [M1] }").unwrap();
    assert_eq!(pool(&project), [("K1".into(), "short"), ("M1".into(), "short")]);

    // User-sourced memory is forgotten only on the closed Question where the user answered.
    let outcome = open(&mut project, NodeKind::Outcome);
    let synthesis = project.current_cycle().steps().nodes().iter().find(|n| n.kind == NodeKind::Synthesis).unwrap().id;
    let synthesis = project.current_cycle().step_ref(synthesis);
    let mut body = report(&project, NodeKind::Outcome).with(common::SYNTHESIS_REF, synthesis.to_string())
        .with(common::REASON, "approved");
    let refused = project.close_step_with_self(body.clone(), None, None, &update("manage: { keep: [K1], forget: [M1] }"), &*accept_all());
    assert!(matches!(&refused, Err(ActionError::SelfModel(said)) if said.contains("M1")), "{refused:?}");
    let yaml = format!("manage: {{ keep: [K1], forget: [{{ id: M1, basis: {question} }}] }}");
    body = body.with("lesson", "ask where the input is before reading it");
    project.close_step_with_self(body, None, None, &update(&yaml), &*accept_all()).unwrap();
    assert_eq!(pool(&project), [("K1".into(), "short"), ("M1".into(), "forgotten")]);
    let _ = outcome;
}

#[test]
fn revising_starts_a_new_short_item_and_the_record_survives_save_and_load() {
    let (mut project, _) = interview_with_self();
    open(&mut project, NodeKind::Interpretation);
    close_with(&mut project, NodeKind::Interpretation, r#"
new:
  - { kind: memory, form: when, when: "a file is larger than memory", text: "stream it", source: { reflected_in: this }, promote: true }
manage: { revise: [{ id: M1, text: "sales files are under data/raw/" }] }
"#).unwrap();
    assert_eq!(pool(&project), [("M1".into(), "replaced"), ("M2".into(), "long"), ("M3".into(), "short")]);
    let record = project.current_existence().journey().self_record().unwrap().clone();
    let m3 = record.item(id("M3")).unwrap();
    assert_eq!(m3.replaces, Some(id("M1")));
    assert_eq!(m3.source, record.item(id("M1")).unwrap().source, "a revision keeps the source unless a new one is given");

    let path = common::scratch("self-roundtrip").join(gil::STATE_PATH);
    save(&project, &path).unwrap();
    let loaded = load(common::spec(), &path).unwrap();
    assert_eq!(loaded.current_existence().journey().self_record(), Some(&record));
    for revision in 0..=loaded.current_existence().current_journey().revision() {
        assert_eq!(record.pool_at(revision), loaded.current_existence().journey().self_record().unwrap().pool_at(revision));
    }
    assert_eq!(record.pool()[&id("M2")], Tier::Long);
}

/// Saves the project, edits the file, and expects the load to refuse without touching the file.
fn forged(project: &Project, label: &str, edit: impl FnOnce(&mut Value)) -> gil::StoreError {
    let path = common::scratch(label).join(gil::STATE_PATH);
    save(project, &path).unwrap();
    let mut file: Value = serde_norway::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    edit(&mut file);
    std::fs::write(&path, serde_norway::to_string(&file).unwrap()).unwrap();
    let before = std::fs::read(&path).unwrap();
    let err = match load(common::spec(), &path) {
        Err(err) => err,
        Ok(_) => panic!("{label}: a record that breaks the self rules was read"),
    };
    assert_eq!(std::fs::read(&path).unwrap(), before);
    err
}

fn journey(file: &mut Value) -> &mut Value {
    &mut file["existences"]["X1"]["journey"]
}

#[test]
fn a_hand_edited_self_record_is_not_read() {
    let (mut project, _) = interview_with_self();
    open(&mut project, NodeKind::Interpretation);
    close_with(&mut project, NodeKind::Interpretation, "manage: { promote: [M1] }").unwrap();

    let err = forged(&project, "self-forged-missing", |file| {
        journey(file).as_mapping_mut().unwrap().remove(Value::from("self"));
    });
    assert!(matches!(err, gil::StoreError::SelfPool(_)), "{err}");

    let err = forged(&project, "self-forged-format", |file| file["format"] = Value::from(gil::END_HISTORY_FORMAT));
    assert!(matches!(err, gil::StoreError::SelfPool(_)), "{err}");

    // The last revision rewritten: forgetting the user's M1 with no basis, or demoting it while it is short.
    for (label, change) in [("self-forged-forget-user", "forget: [{ id: M1 }]"), ("self-forged-demote-short", "demote: [M1]")] {
        let err = forged(&project, label, |file| {
            let revisions = &mut journey(file)["revisions"];
            let last = revisions.as_mapping().unwrap().keys().last().unwrap().clone();
            // Keep the closing Step; replace what the change did.
            let at = revisions[&last]["self"]["at"].clone();
            let mut forged: Value = serde_norway::from_str(change).unwrap();
            forged["at"] = at;
            revisions[&last]["self"] = forged;
        });
        assert!(matches!(err, gil::StoreError::SelfPool(_)), "{label}: {err}");
    }

    // A head that does not name the newest item.
    let err = forged(&project, "self-forged-head", |file| {
        let revisions = &mut journey(file)["revisions"];
        let last = revisions.as_mapping().unwrap().keys().last().unwrap().clone();
        revisions[&last]["memory_head_ref"] = Value::Null;
    });
    assert!(matches!(err, gil::StoreError::SelfPool(_)), "{err}");

    // A Knowledge item sourced to what was told.
    let err = forged(&project, "self-forged-kind", |file| {
        let items = &mut journey(file)["self"]["items"];
        items[0]["id"] = Value::from("K1");
    });
    assert!(matches!(err, gil::StoreError::SelfPool(_)), "{err}");
}

// ── real files: the session checks sources against the Snapshot ──────────────

fn setup(name: &str) -> (PathBuf, ProjectSession) {
    let root = common::scratch(name);
    std::fs::write(root.join("notes.txt"), "currency: KRW\ncurrency: USD\n").unwrap();
    std::fs::write(root.join("chart.png"), [0x89u8, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0xff, 0x00, 0xfe]).unwrap();
    let mut session = ProjectSession::start(common::spec(), root.join(gil::STATE_PATH)).unwrap();
    *session.project_mut() = common::bootstrap_from(session.project().clone());
    common::up_to_verify(session.project_mut());
    session.commit().unwrap();
    (root, session)
}

fn verify_report(evidence: &str) -> Report {
    common::full_report(&common::spec(), CycleKind::Experiment, NodeKind::Verify)
        .with("evidence_files", evidence)
}

fn knowledge(path: &str, at: Option<&str>) -> String {
    let at = at.map_or(String::new(), |at| format!(", at: {at}"));
    format!("new: [{{ kind: knowledge, text: \"two currencies\", source: {{ snapshot: snapshot:A1, path: {path}{at} }} }}]")
}

#[test]
fn the_session_checks_each_knowledge_source_against_the_snapshot_files() {
    let (root, mut session) = setup("self-session-sources");
    std::fs::write(root.join("run.txt"), "checked").unwrap();
    let before = std::fs::read(root.join(gil::STATE_PATH)).unwrap();
    let memory = format!("{:?}", session.project());
    for (path, at, want) in [
        ("missing.txt", Some("L1"), "missing.txt"),
        ("notes.txt", None, "notes.txt"),
        ("notes.txt", Some("L2-L3"), "2"),
        ("chart.png", Some("L1"), "chart.png"),
    ] {
        let err = session.close_step_with_self(verify_report("run.txt"), None, &update(&knowledge(path, at))).unwrap_err();
        assert!(matches!(&err, SessionError::Action(ActionError::SelfModel(said)) if said.contains(want)), "{path} {at:?}: {err}");
        assert_eq!(format!("{:?}", session.project()), memory, "{path} {at:?}");
    }
    assert_eq!(std::fs::read(root.join(gil::STATE_PATH)).unwrap(), before);

    let both = r#"
new:
  - { kind: knowledge, text: "two currencies", source: { snapshot: snapshot:A1, path: notes.txt, at: L1-L2 } }
  - { kind: knowledge, text: "the chart is a PNG", source: { snapshot: snapshot:A1, path: chart.png } }
"#;
    session.close_step_with_self(verify_report("run.txt"), None, &update(both)).expect("sources that hold close");
    session.commit().unwrap();
    drop(session);
    let again = ProjectSession::open(common::spec(), root.join(gil::STATE_PATH)).unwrap();
    let record = again.project().current_existence().journey().self_record().unwrap().clone();
    assert_eq!(record.items().len(), 2);
    assert_eq!(record.pool()[&id("K2")], Tier::Short);
}

fn gil(root: &Path, args: &[&str], body: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_gil")).args(args).current_dir(root)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(body.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn said(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

const VERIFY: &str = "execution: ran the check\nresult: two currencies\nevidence_files: run.txt\n";

#[test]
fn the_cli_carries_the_update_and_the_context_shows_the_pool() {
    let (root, session) = setup("self-cli");
    drop(session);
    std::fs::write(root.join("run.txt"), "checked").unwrap();
    let before = std::fs::read(root.join(gil::STATE_PATH)).unwrap();

    let refused = gil(&root, &["close", "--self", "new: [{ kind: knowledge, text: t, source: { reflected_in: this } }]"], VERIFY);
    assert!(!refused.status.success(), "{}", said(&refused));
    assert!(said(&refused).contains("knowledge"), "{}", said(&refused));
    assert_eq!(std::fs::read(root.join(gil::STATE_PATH)).unwrap(), before);

    let closed = gil(&root, &["close", "--self", &knowledge("notes.txt", Some("L1-L2"))], VERIFY);
    assert!(closed.status.success(), "{}", said(&closed));
    // The receipt names what the next Step close must answer.
    // (The CLI speaks the default language; the line is checked by what every language keeps.)
    assert!(said(&closed).contains("manage(promote, forget, revise): knowledge:K1") || said(&closed).contains("manage: promote, forget or revise): knowledge:K1"), "{}", said(&closed));
    assert!(said(&closed).contains("  knowledge:K1 (snapshot:A1 notes.txt L1-L2)"), "{}", said(&closed));

    let context = said(&gil(&root, &["context"], ""));
    assert!(context.contains("knowledge:K1 (snapshot:A1 notes.txt L1-L2) two currencies"), "{context}");

    // A close that does not name K1 keeps it short; a later close decides it.
    let open = gil(&root, &["open", "analysis"], "objective: read\nnext_action: read\ndone_when: read\n");
    assert!(open.status.success(), "{}", said(&open));
    let analysis = "hypothesis_fit: yes\nproblem_solved: yes\nsuccess_condition_met: yes\nguardrail_triggered: no\ninterpretation: two currencies seen in notes.txt\n";
    let kept = gil(&root, &["close"], analysis);
    assert!(kept.status.success() && said(&kept).contains("knowledge:K1"), "{}", said(&kept));
    let open = gil(&root, &["open", "outcome"], "objective: judge\nnext_action: judge\ndone_when: judged\n");
    assert!(open.status.success(), "{}", said(&open));
    let outcome = "verdict: success\nlesson: notes.txt lists the currencies\nnext_direction.action: close_cycle\nnext_direction.reason: done\n";
    let answered = gil(&root, &["close", "--self", "manage: { promote: [knowledge:K1] }"], outcome);
    assert!(answered.status.success(), "{}", said(&answered));
    assert!(said(&answered).contains("gil_close self") && !said(&answered).contains("  knowledge:K1"), "{}", said(&answered));
}

/// The amendment of 2026-12-15 (`spec/proposals/Self_Memory_Use_And_Confirmation_v0.1.md`): long-term
/// items are listed where a check is decided, Knowledge cites the world at this close when `snapshot` is
/// left out (a Verify close: the Snapshot it records), an Outcome asks which rules its result bore out,
/// a failed one asks for its lesson, and a promote names the result it rests on.
#[test]
fn long_items_show_where_a_check_is_decided_and_results_confirm_them() {
    let root = common::scratch("self-use-confirm");
    let mut session = ProjectSession::start(common::spec(), root.join(gil::STATE_PATH)).unwrap();
    *session.project_mut() = common::bootstrap_from(session.project().clone());
    let define = open(session.project_mut(), NodeKind::Define);
    session.commit().unwrap();
    session.close_step_with_self(common::full_report(&common::spec(), CycleKind::Experiment, NodeKind::Define), None, &update(r#"
new:
  - { kind: memory, form: rule, text: "check later times too", source: { reflected_in: this } }
  - { kind: memory, form: rule, text: "convert first", source: { reflected_in: this }, promote: true }
"#)).expect("the Define closes with two rules");
    session.commit().unwrap();
    drop(session);

    // A Hypothesis shows the long rule in full and points to the provisional id.
    let hypothesis = gil(&root, &["open", "hypothesis"], "objective: change\nnext_action: change\ndone_when: changed\n");
    assert!(hypothesis.status.success(), "{}", said(&hypothesis));
    assert!(said(&hypothesis).contains(&format!("memory:M2 rule (reflected @ {define}")), "{}", said(&hypothesis));
    assert!(said(&hypothesis).contains("memory:M1") && said(&hypothesis).contains("gil_context"));
    assert!(!said(&hypothesis).contains("memory:M1 rule"), "{}", said(&hypothesis));

    let mut session = ProjectSession::open(common::spec(), root.join(gil::STATE_PATH)).unwrap();
    session.close_step(common::full_report(&common::spec(), CycleKind::Experiment, NodeKind::Hypothesis)).unwrap();
    open(session.project_mut(), NodeKind::Verify);
    session.commit().unwrap();
    // A file this Verify wrote is in the Snapshot this close records, not in snapshot:A1.
    std::fs::write(root.join("run.txt"), "checked\n").unwrap();
    let old = "new: [{ kind: knowledge, text: checked, source: { snapshot: snapshot:A1, path: run.txt, at: L1 } }]";
    let err = session.close_step_with_self(verify_report("run.txt"), None, &update(old)).unwrap_err();
    assert!(err.to_string().contains("run.txt"), "{err}");
    session.close_step_with_self(verify_report("run.txt"), None,
        &update("new: [{ kind: knowledge, text: checked, source: { path: run.txt, at: L1 } }]")).expect("cites the new Snapshot");
    let world = session.project().world_snapshot();
    assert_ne!(world.to_string(), "snapshot:A1");
    let record = session.project().current_existence().journey().self_record().unwrap().clone();
    assert_eq!(record.item(id("K1")).unwrap().source.to_string(), format!("{world} run.txt L1"));
    open(session.project_mut(), NodeKind::Analysis);
    session.commit().unwrap();
    session.close_step(common::full_report(&common::spec(), CycleKind::Experiment, NodeKind::Analysis)).unwrap();
    session.commit().unwrap();
    drop(session);

    // The Outcome asks which rules its result bore out; failed, it asks for its lesson.
    let outcome = gil(&root, &["open", "outcome"], "objective: judge\nnext_action: judge\ndone_when: judged\n");
    assert!(outcome.status.success() && said(&outcome).contains("by: this"), "{}", said(&outcome));
    let failed = "verdict: failure\nlesson: later times drift\nnext_direction.action: close_cycle\nnext_direction.reason: done\n";
    // A Define is not a result; an item already long is confirmed, not promoted again.
    let not_result = gil(&root, &["close", "--self", &format!("manage: {{ promote: [{{ id: memory:M1, by: {define} }}] }}")], failed);
    assert!(!not_result.status.success() && said(&not_result).contains("manage.promote.by"), "{}", said(&not_result));
    let again = gil(&root, &["close", "--self", "manage: { promote: [{ id: memory:M2, by: this }] }"], failed);
    assert!(!again.status.success() && said(&again).contains("manage.confirm"), "{}", said(&again));
    let closed = gil(&root, &["close", "--self",
        "manage: { promote: [{ id: memory:M1, by: this }], confirm: [{ id: memory:M2, by: this }] }"], failed);
    assert!(closed.status.success(), "{}", said(&closed));
    assert!(said(&closed).contains("(gil_close self → new)"), "{}", said(&closed));

    // The promote's result survives save and load and shows beside the item.
    let again = ProjectSession::open(common::spec(), root.join(gil::STATE_PATH)).unwrap();
    let record = again.project().current_existence().journey().self_record().unwrap().clone();
    let outcome_step = record.changes().last().unwrap().1.at.unwrap();
    assert_eq!(record.confirmed_by(id("M1")), Some(outcome_step));
    assert_eq!(record.confirmed_by(id("M2")), Some(outcome_step), "promoted at birth, confirmed later");
    assert_eq!(record.confirmation(id("K1")), None, "Knowledge rests on its file");
    drop(again);
    let context = said(&gil(&root, &["context"], ""));
    assert!(context.contains(&format!("memory:M1 rule (reflected @ {define} · ")) && context.contains(&outcome_step.to_string()), "{context}");
}

// ── MCP stdio ──────────────────────────────────────────────────────────────

struct Mcp {
    kid: std::process::Child,
    out: BufReader<std::process::ChildStdout>,
    next: i64,
    instructions: String,
}

impl Mcp {
    fn serve(settings: &Path) -> Mcp {
        let mut kid = Command::new(env!("CARGO_BIN_EXE_gil")).args(["mcp", "--serve"])
            .env("GIL_MONITOR_STATE_DIR", settings.join("bindings"))
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("gil mcp --serve");
        let out = BufReader::new(kid.stdout.take().unwrap());
        let mut mcp = Mcp { kid, out, next: 1, instructions: String::new() };
        let init = mcp.request("initialize", serde_json::json!({"protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "gil-test", "version": "0"}}));
        mcp.instructions = init["result"]["instructions"].as_str().unwrap_or_default().to_owned();
        mcp.send(&serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        mcp
    }

    fn send(&mut self, frame: &serde_json::Value) {
        let stdin = self.kid.stdin.as_mut().unwrap();
        writeln!(stdin, "{frame}").unwrap();
        stdin.flush().unwrap();
    }

    fn request(&mut self, method: &str, params: serde_json::Value) -> serde_json::Value {
        let params = body_shim::tool_call(method, params);
        let id = self.next;
        self.next += 1;
        self.send(&serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let mut line = String::new();
            assert!(self.out.read_line(&mut line).unwrap() > 0, "the server closed stdout");
            let frame: serde_json::Value = serde_json::from_str(&line).unwrap();
            if frame["id"] == id {
                return frame;
            }
        }
    }

    fn call(&mut self, name: &str, arguments: serde_json::Value) -> serde_json::Value {
        self.request("tools/call", serde_json::json!({"name": name, "arguments": arguments}))
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        drop(self.kid.stdin.take());
        let _ = self.kid.wait();
    }
}

#[test]
fn the_mcp_close_offers_self_and_refuses_what_core_refuses() {
    let (root, session) = setup("self-mcp");
    drop(session);
    std::fs::write(root.join("run.txt"), "checked").unwrap();
    let settings = common::scratch("self-mcp-settings");
    let mut mcp = Mcp::serve(&settings);
    // The instructions carry the self section: what goes in `self`, how items are named, and what is kept.
    assert!(mcp.instructions.contains("### Self: what you know and remember") && mcp.instructions.contains("memory:M1")
        && mcp.instructions.contains("a lesson"), "{}", mcp.instructions);

    let tools = mcp.request("tools/list", serde_json::json!({}));
    let close = tools["result"]["tools"].as_array().unwrap().iter().find(|t| t["name"] == "gil_close").unwrap().clone();
    assert_eq!(close["inputSchema"]["properties"]["self"]["type"], "string", "{close}");

    let before = std::fs::read(root.join(gil::STATE_PATH)).unwrap();
    let bad_yaml = mcp.call("gil_close", serde_json::json!({"project_root": root, "report": VERIFY,
        "self":"manage: {confirm: [], confirm: []}"}));
    let error = bad_yaml["result"]["structuredContent"]["problem"].as_str().unwrap();
    assert!(error.contains("gil_context") && error.contains("confirm") && !error.contains("gil help close"), "{error}");
    let not_text = mcp.call("gil_close", serde_json::json!({"project_root": root, "report": VERIFY, "self": {"new": []}}));
    assert_eq!(not_text["error"]["code"], -32602, "{not_text}");
    let refused = mcp.call("gil_close", serde_json::json!({"project_root": root, "report": VERIFY, "self": knowledge("missing.txt", Some("L1"))}));
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    // `self` written inside the report is refused with where it belongs, not kept as a Report field.
    let inside = serde_json::json!({"execution": "ran the check", "result": "two currencies", "evidence_files": "run.txt",
        "self": knowledge("notes.txt", Some("L1"))});
    let misplaced = mcp.call("gil_close", serde_json::json!({"project_root": root, "report": inside}));
    assert!(misplaced.to_string().contains("'self' is not a Report field") && misplaced.to_string().contains("nothing was closed"), "{misplaced}");
    assert_eq!(std::fs::read(root.join(gil::STATE_PATH)).unwrap(), before);

    let closed = mcp.call("gil_close", serde_json::json!({"project_root": root, "report": VERIFY, "self": knowledge("notes.txt", Some("L1"))}));
    assert_eq!(closed["result"]["structuredContent"]["ok"], true, "{closed}");
    let context = mcp.call("gil_context", serde_json::json!({"project_root": root}));
    let text = context["result"]["structuredContent"]["said"].as_str().unwrap();
    assert!(text.contains("knowledge:K1 (snapshot:A1 notes.txt L1)"), "{text}");
}

/// A project with the visual registry (format 13) closes its Verify through the typed close
/// (`expected_owner` + `visuals`), and a later Step through typed references: both carry `self`, and
/// both refuse a self update that breaks a rule without writing anything.
#[cfg(all(feature = "visual-authoring", unix))]
#[test]
fn the_typed_visual_close_carries_the_same_self_update() {
    // A bare folder: the start makes the record itself (the common scratch already sows a world in .gil).
    let root = std::env::temp_dir().join(format!("gil-test-self-visual-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let settings = common::scratch("self-visual-settings");
    let state = root.join(gil::STATE_PATH);
    let mut mcp = Mcp::serve(&settings);
    let started = mcp.call("gil_start", serde_json::json!({"project_root": root}));
    assert_eq!(started["result"]["structuredContent"]["storage_format"], gil::SELF_VISUAL_FORMAT, "{started}");
    let mut project = common::bootstrap_from(load(common::spec(), &state).unwrap());
    common::up_to_verify(&mut project);
    save(&project, &state).unwrap();
    let verify = project.active_will().unwrap().target().to_string();
    std::fs::create_dir_all(root.join("evidence")).unwrap();
    std::fs::write(root.join("evidence/run.md"), "two currencies\n").unwrap();
    let report = "execution: ran the check\nresult: two currencies\nevidence_files: evidence/run.md\n";
    let rule = "new: [{ kind: memory, form: rule, text: count before converting, source: { reflected_in: this } }]";
    let typed = serde_json::json!({"project_root": root, "report": report, "expected_owner": {"kind": "step", "ref": verify},
        "visuals": {"attachments": [], "uses": [], "declaration": {"state": "not_needed", "reason": "the check counts rows; no picture stands for it"}},
        "self": rule});
    let closed = mcp.call("gil_close", typed);
    assert_eq!(closed["result"]["structuredContent"]["confirmed"], true, "{closed}");
    let record = load(common::spec(), &state).unwrap();
    assert_eq!(pool(&record), [("M1".into(), "short")]);

    // The Analysis closes through typed references: a self naming no such item is refused and writes nothing.
    ok_open(&mut mcp, &root, "analysis");
    let analysis = load(common::spec(), &state).unwrap().active_will().unwrap().target().to_string();
    let body = "hypothesis_fit: yes\nproblem_solved: yes\nsuccess_condition_met: yes\nguardrail_triggered: no\ninterpretation: two currencies seen\n";
    let mut references = serde_json::json!({"project_root": root, "report": body, "expected_owner": {"kind": "step", "ref": analysis},
        "visuals": {"attachments": [], "uses": []}, "self": "manage: { promote: [memory:M9] }"});
    let before = std::fs::read(&state).unwrap();
    let refused = mcp.call("gil_close", references.clone());
    assert_eq!(refused["result"]["structuredContent"]["code"], "self_refused", "{refused}");
    assert!(refused["result"]["structuredContent"]["said"].as_str().unwrap().contains("memory:M9"), "{refused}");
    assert_eq!(std::fs::read(&state).unwrap(), before);
    references["self"] = serde_json::json!("manage: { promote: [memory:M1] }");
    let closed = mcp.call("gil_close", references);
    assert_eq!(closed["result"]["structuredContent"]["confirmed"], true, "{closed}");
    assert_eq!(pool(&load(common::spec(), &state).unwrap()), [("M1".into(), "long")]);
}

#[cfg(all(feature = "visual-authoring", unix))]
fn ok_open(mcp: &mut Mcp, root: &Path, kind: &str) {
    let opened = mcp.call("gil_open", serde_json::json!({"project_root": root, "kind": kind,
        "contract": "objective: read the run\nnext_action: read\ndone_when: read\n"}));
    assert_eq!(opened["result"]["structuredContent"]["ok"], true, "{opened}");
}

/// The Monitor view carries the self axis: the pool (long, short, relations, a released count), the
/// strand of changes by Step, each Step's own change, and the Snapshot a closed Verify recorded.
#[test]
fn the_monitor_view_carries_the_pool_the_strand_and_each_steps_halves() {
    let (root, mut session) = setup("self-monitor");
    std::fs::write(root.join("run.txt"), "checked").unwrap();
    session.close_step_with_self(verify_report("run.txt"), None, &update(&knowledge("notes.txt", Some("L1")))).unwrap();
    session.commit().unwrap();
    let view = gil::monitor_view_v1(&session.monitor().unwrap()).unwrap();
    let pool = view.self_pool.as_ref().expect("a format 12 project sends its pool");
    assert_eq!(pool.short.iter().map(|i| (i.id.as_str(), i.kind.as_str(), i.source_kind.as_str())).collect::<Vec<_>>(),
        [("K1", "knowledge", "world")]);
    assert_eq!(pool.short[0].source, "snapshot:A1 notes.txt L1");
    assert!(pool.long.is_empty() && pool.released == 0);
    let verify = view.timeline.iter().flat_map(|c| &c.steps).find(|s| s.kind == gil::StepKindV1::Verify).unwrap();
    assert_eq!(pool.strand.len(), 1);
    assert_eq!(pool.strand[0].step_ref, verify.step_ref);
    assert_eq!(verify.self_change.as_ref().unwrap().new, ["K1"]);
    assert!(verify.world_snapshot_ref.as_deref().is_some_and(|s| s.starts_with("snapshot:A")), "{verify:?}");
    // A Step that changed neither keeps both halves empty.
    let question = view.timeline.iter().flat_map(|c| &c.steps).find(|s| s.kind == gil::StepKindV1::Question).unwrap();
    assert!(question.self_change.is_none() && question.world_snapshot_ref.is_none());
    // The wire carries it to the App unchanged.
    let wire = gil::encode_view_v1(&view).unwrap();
    assert_eq!(gil::decode_view_v1(&wire).unwrap(), view);
    assert!(wire.contains("\"self_pool\"") && wire.contains("\"world_snapshot_ref\""));
}

#[test]
fn conflicting_counts_are_reviewed_and_a_replacement_survives_restart() {
    let (root, mut session) = setup("self-count-review");
    std::fs::write(root.join("run.txt"), "count 2 rounded, count 1 exact\nexact recount 1\n").unwrap();
    session.close_step_with_self(verify_report("run.txt"), None, &update(r#"
new:
  - {kind: knowledge, text: 'count 2', source: {path: run.txt, at: L1}, promote: true}
  - {kind: knowledge, text: 'count 1', source: {path: run.txt, at: L1}}
  - {kind: knowledge, text: 'count 3', source: {path: run.txt, at: L2}}
"#)).unwrap();
    let before = gil::context(session.project());
    assert!(before.contains("재검증 후보") && before.contains("knowledge:K3 @ snapshot:"), "{before}");
    assert!(before.contains("knowledge:K1, knowledge:K2의 입력"), "{before}");
    open(session.project_mut(), NodeKind::Analysis);
    session.commit().unwrap();
    session.close_step_with_self(common::full_report(&common::spec(), CycleKind::Experiment, NodeKind::Analysis),
        None, &update("manage: {demote: [K1], revise: [{id: K1, text: 'count 1', source: {path: run.txt, at: L2}}], forget: [K3]}")).unwrap();
    session.commit().unwrap();
    drop(session);
    let session = ProjectSession::open(common::spec(), root.join(gil::STATE_PATH)).unwrap();
    let record = session.project().current_existence().journey().self_record().unwrap();
    assert_eq!(record.item(id("K4")).unwrap().replaces, Some(id("K1")));
    assert_eq!(record.item(id("K1")).unwrap().text, "count 2");
    assert_eq!(record.pool()[&id("K4")], Tier::Short);
    let after = gil::context(session.project());
    assert!(after.contains("knowledge:K4 @ snapshot:") && after.contains("run.txt L2"));
    assert!(!after.contains("knowledge:K3 @"), "{after}");
    assert!(!after.contains("수치 표현이 다르다") && !after.contains("knowledge:K1"));
}

#[test]
fn matching_measurements_across_files_are_candidates_not_revisions() {
    let (root, mut session) = setup("cross-file-review");
    std::fs::write(root.join("a.txt"), "batch7 peak=3 Hz").unwrap();
    std::fs::write(root.join("b.txt"), "batch7 peak=30 Hz, batch8 peak=4 Hz").unwrap();
    session.close_step_with_self(verify_report("a.txt"), None, &update(r#"
new:
  - {kind: knowledge, text: 'batch7 peak=3 Hz', source: {path: a.txt, at: L1}}
  - {kind: knowledge, text: 'batch7 peak=30 Hz', source: {path: b.txt, at: L1}}
  - {kind: knowledge, text: 'batch8 peak=4 Hz', source: {path: b.txt, at: L1}}
"#)).unwrap();
    let context = gil::context(session.project());
    let line = context.lines().find(|s| s.contains("출처 간 대조")).expect("compare separate observations");
    assert!(line.contains("knowledge:K1") && line.contains("knowledge:K2") && !line.contains("knowledge:K3"));
    assert_eq!(context, gil::context(session.project()));
}

#[test]
fn changed_knowledge_points_to_the_citing_step_after_reload() {
    let (root, mut session) = setup("dependency-review");
    std::fs::write(root.join("run.txt"), "estimate 3\nrecount 2\n").unwrap();
    session.close_step_with_self(verify_report("run.txt"), None, &update(
        "new: [{kind: knowledge, text: estimate, source: {path: run.txt, at: L1}}]")).unwrap();
    open(session.project_mut(), NodeKind::Analysis);
    session.commit().unwrap();
    let report = common::full_report(&common::spec(), CycleKind::Experiment, NodeKind::Analysis)
        .with("interpretation", "Based on knowledge:K1, not knowledge:K10");
    session.close_step_with_self(report, None, &update(
        "manage: {revise: [{id: K1, text: recount, source: {path: run.txt, at: L2}}]}")).unwrap();
    session.commit().unwrap();
    drop(session);
    let session = ProjectSession::open(common::spec(), root.join(gil::STATE_PATH)).unwrap();
    let context = gil::context(session.project());
    assert!(context.contains("knowledge:K1 → knowledge:K2 @ step:C") && context.contains("run.txt L2"), "{context}");
    assert!(context.contains("knowledge:K1 → step:C") && !context.contains("knowledge:K10 →"), "{context}");
}
