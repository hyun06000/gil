//! An unattended session over the real `gil mcp --serve` process: no Monitor, no person.
//!
//! The runner chooses the mode with the process environment (`GIL_MCP_DISPLAY=headless` and
//! `GIL_MCP_APPROVAL=unattended`). What this file fixes:
//!
//! - the tool list carries no display tool and no App tool, and the two runner tools are marked
//!   for the runner; a server started without the choice does not have them at all;
//! - a plan proposal and (tracked-scope builds) a start proposal — the two things a user decides —
//!   are answered through the runner tools for the exact digest read, and every such record says
//!   `unattended_runner`, never a Monitor button;
//! - the model's receipts say what waits for the user, and a wrong digest records nothing;
//! - going back after a failure waits for nobody: the agent's own gil_revisit carries it out;
//! - the choice without a headless display serves nothing.
//! - a tracked-scope project goes back inside its approved scope: tracked files return to the target
//!   Cycle's world while excluded paths, a link inside an excluded folder and the policy file stay
//!   as they are, and a recovery cut by process death rolls back and resumes.
//! - (tracked-scope builds with the world-first add-on) a tracked-scope start the user chose to begin
//!   with a Survey keeps that choice through the preparation and opens a Survey once approved.
//!
//! Not covered: a recovery after the tracked scope changed (refused by the Core; no test here).
//!
//! Scope of the evidence: synthetic tool-path checks. The runner calls are harness input standing
//! in for a user; nothing here shows that a model follows the receipts or keeps the runner tools
//! unused. This process cannot tell the model from the runner: that separation is the runner's.
#![cfg(all(
    feature = "exploration-flow",
    feature = "product-safety",
    feature = "visual-authoring",
    any(target_os = "macos", all(target_os = "linux", target_arch = "x86_64"))
))]
#[path = "support_wave1/mod.rs"]
mod support;
#[path = "support_wave1/exploration.rs"]
mod exploration;
use exploration::*;
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use support::*;

const UNATTENDED: &[(&str, &str)] = &[("GIL_MCP_DISPLAY", "headless"), ("GIL_MCP_APPROVAL", "unattended")];

fn rig(label: &str, seed: &[(&str, &str)], start: Value) -> Rig {
    let root = scratch(label);
    let settings = scratch(&format!("{label}-settings"));
    for (path, bytes) in seed {
        let at = root.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, bytes).unwrap();
    }
    let c = Client::serve_with_env(&settings, UNATTENDED);
    let record = product_state_path(&root, &private_local_app_data(&settings));
    let mut r = Rig { root, record, settings, scope: String::new(), c, last_close: String::new() };
    ok(r.model("gil_start", start), "start");
    r
}
fn pending(r: &mut Rig) -> Vec<Value> {
    let review = ok(r.model("gil_unattended_review", json!({})), "runner review");
    assert_eq!(structured(&review)["approval_source"], "unattended_runner");
    structured(&review)["pending"].as_array().unwrap().clone()
}
fn decide(r: &mut Rig, subject: &str, digest: &Value, decision: &str) -> Value {
    r.model("gil_unattended_decide", json!({"subject":subject,"digest":digest,"decision":decision}))
}
fn awaiting(frame: &Value) -> Value { structured(frame)["awaiting_user"].clone() }
/// The absolute folder a restore receipt names as keeping what it took away.
fn regex_lite_path(said: &str) -> Option<String> {
    let at = said.find("/discarded/")?;
    let start = said[..at].rfind(|c: char| c == ' ' || c == '"' || c == '\n').map_or(0, |i| i + 1);
    let end = at + said[at..].find(|c: char| c == ' ' || c == '"' || c == '\\').unwrap_or(said.len() - at);
    Some(said[start..end].trim_end_matches('.').to_owned())
}
fn everything(frame: &Value) -> String { frame["result"]["content"].to_string() }

/// The opening Interview up to an approved, closed plan, answered by the runner.
fn interview(r: &mut Rig, ids: &[&str]) { interview_sending(r, ids, ids.len()) }
/// The same, sending only `ids` as items; `listed` is how many the proposal then holds.
fn interview_sending(r: &mut Rig, ids: &[&str], listed: usize) {
    // The Interview that draws the Chain's first plan; later ones add to it or close the Chain.
    let first = r.read()["active_plan"].is_null();
    let mut basis = Vec::new();
    for (kind, report) in [("question", QUESTION), ("interpretation", INTERPRETATION)] {
        let opened = ok(r.model("gil_open", json!({"kind":kind,"contract":CONTRACT})), kind);
        basis.push(step_ref(&opened, kind));
        // Only the Interview that draws the first plan lays the work out from the top.
        if kind == "interpretation" && first {
            // The Interpretation lays the work out from the top; a close without those fields is
            // refused, and the refusal shows them.
            let bare = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"interpretation":"정리했다","unresolved":"없음"}}})), "an Interpretation without the three answers");
            assert!(everything(&bare).contains("major_problems"), "{bare}");
            // What cannot be observed here is laid out as what the delivered work does about it.
            assert!(everything(&bare).contains("실제 입력") || everything(&bare).contains("real input"), "{bare}");
            let unnamed = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"interpretation":"정리했다","unresolved":"없음",
                "major_problems":"구현과 검증","anti_goals":"없음","edge_cases":"없음","hardest":"없음","not_observable_here":"none"}}})), "major problems without names");
            assert!(everything(&unnamed).contains("M1:"), "{unnamed}");
        }
        let closed = ok(r.model("gil_close", json!({"report":report})), kind);
        assert!(awaiting(&closed).is_null(), "nothing waits for the user yet: {closed}");
        // The plan's items are what the request judges, not atomic pieces: no receipt asks to split
        // them further (Experiments split down to a smallest act in their own Define).
        assert!(!everything(&closed).contains("원자 단위") && !everything(&closed).contains("Atomic check"), "{closed}");
    }
    let opened = ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis");
    let synthesis_text = everything(&opened);
    for wrong in ["제안에 대한 사용자의 답을 기다린다", "작은 항목이 첫 항목이다", "done_when은 사용자가"] {
        assert!(!synthesis_text.contains(wrong), "conflicting synthesis instruction: {wrong}");
    }
    let synthesis = step_ref(&opened, "synthesis");
    if first {
        // The first plan is a tree under the major problems the Interpretation listed: the receipt
        // puts them back, and a leaf that hangs under none of them is refused by name.
        assert!(everything(&opened).contains("M1: the fixture's result"), "{opened}");
        // An item's observation is one this session can make: "the grader reports it" is not one.
        assert!(everything(&opened).contains("이 세션에서 할 수 있는 관측") || everything(&opened).contains("can be made in this session"), "{opened}");
        for split in ["관측 하나가 잎 하나를 판정할 때까지", "until ONE observation decides each leaf", "원자 단위", "Atomic check", "as small as they can be made", "가능한 한 작게"] {
            assert!(!everything(&opened).contains(split), "the Synthesis asks to split into atomic leaves ({split}): {opened}");
        }
        let mut loose = draft(ids, &basis, &[]);
        loose["items"] = json!(ids.iter().map(|id| json!({"id":id,"question":"q","observation":"o","command":"true","source":"s"})).collect::<Vec<_>>());
        let no_path = r.c.request("tools/call", json!({"name":"gil_plan_propose","arguments":{"project_root":r.root,"draft":loose.clone()}}));
        assert!(no_path["error"]["message"].as_str().is_some_and(|said| said.contains("part_of") && said.contains("M1")), "{no_path}");
        for item in loose["items"].as_array_mut().unwrap() { item["part_of"] = json!("M7 > elsewhere"); }
        let elsewhere = r.c.request("tools/call", json!({"name":"gil_plan_propose","arguments":{"project_root":r.root,"draft":loose}}));
        assert!(elsewhere["error"]["message"].as_str().is_some_and(|said| said.contains("M1")), "{elsewhere}");
    }
    let proposed = ok(r.model("gil_plan_propose", json!({"draft":draft(ids, &basis, &[])})), "propose");
    assert_eq!(awaiting(&proposed), json!(["plan"]), "{proposed}");
    assert!(everything(&proposed).contains("no Monitor"), "{proposed}");
    // The model has no way to close the Synthesis before the answer.
    let read = r.read();
    assert!(read["proposal"]["receipt"].is_null(), "{read}");
    let waits = pending(r);
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!((waits[0]["subject"].as_str(), waits[0]["synthesis_ref"].as_str()), (Some("plan"), Some(synthesis.as_str())));
    assert_eq!(waits[0]["draft"]["items"].as_array().unwrap().len(), listed, "the runner reads the exact proposal");
    let before = record_bytes(&r.record);
    refused(decide(r, "plan", &json!("0".repeat(64)), "approve"), "an answer for a digest that does not wait");
    assert_eq!(record_bytes(&r.record), before, "a stale answer recorded something");
    let done = ok(decide(r, "plan", &waits[0]["digest"], "approve"), "runner approves the plan");
    assert_eq!(structured(&done)["result"]["receipt"], json!({"decision":"approve","source":"unattended_runner"}));
    assert_eq!(structured(&done)["pending"], json!([]));
    let read = r.read();
    assert_eq!(read["proposal"]["receipt"]["source"], "unattended_runner");
    // The Synthesis closes with the approved Report, as gil_plan_read returns it; other words are refused.
    refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"statement":"내 말로 다시 쓴 것"}}})), "a Synthesis closed in other words");
    let closed = ok(r.model("gil_close", json!({"report":read["close_report"]})), "close synthesis");
    assert!(awaiting(&closed).is_null(), "{closed}");
    let outcome = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "open outcome");
    let outcome_ref = step_ref(&outcome, "outcome");
    ok(r.model("gil_close", json!({"report":format!("verdict: success\nlesson: 합의한 요구를 기록했다\nsynthesis_ref: {synthesis}\nnext_direction.action: close_cycle\nnext_direction.reason: 승인된 요구를 탐색한다\n")})), "close outcome");
    let boundary = ok(r.model("gil_close", json!({"report":format!("verdict: success\noutcome_ref: {outcome_ref}\nhandoff_summary: 합성 요구를 무인 실행자의 응답으로 승인받았다\nnext_direction.action: open_child\nnext_direction.reason: 다음 단계로 간다\n")})), "close interview cycle");
    let instructions = everything(&boundary);
    assert!(instructions.contains("Next Experiment,"));
    assert!(!instructions.contains("요구 id를 읽고, 지금 판정"));
}

#[test]
fn the_tool_list_has_no_display_or_app_tool_and_marks_the_runner_tools() {
    let settings = scratch("unattended-tools-settings");
    let mut c = Client::serve_with_env(&settings, UNATTENDED);
    let listed = c.request("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    let mut runner = Vec::new();
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        assert!(!name.contains("monitor") && !name.contains("companion"), "a display tool is listed: {name}");
        let visibility = &tool["_meta"]["ui"]["visibility"];
        assert_ne!(visibility, &json!(["app"]), "an App tool is listed: {name}");
        if visibility == &json!(["runner"]) { runner.push(name); }
    }
    assert_eq!(runner, ["gil_unattended_review", "gil_unattended_decide"]);
    for name in ["gil_start", "gil_open", "gil_close", "gil_context", "gil_plan_propose", "gil_plan_read", "gil_revisit"] {
        assert!(tools.iter().any(|tool| tool["name"] == name), "{name} is missing");
    }
    assert_eq!(c.request("resources/list", json!({}))["result"]["resources"], json!([]));
    // The two bodies are objects of string fields on the wire, in the list and in every refusal's skeleton.
    for (name, field) in [("gil_open", "contract"), ("gil_close", "report")] {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        let property = &tool["inputSchema"]["properties"][field];
        // A Report field that asks for true or false takes a JSON boolean, and a field that says several
        // things a list of short strings (points, not prose); a contract is strings only.
        let values = if field == "report" { json!({"anyOf":[{"type":"string"},{"type":"boolean"},{"type":"array","items":{"type":"string"},"minItems":1}]}) } else { json!({"type":"string"}) };
        assert_eq!((property["type"].as_str(), &property["additionalProperties"]), (Some("object"), &values), "{name}.{field}");
        assert!(!tool["description"].as_str().unwrap().contains("STRING"), "{name} still describes a text body");
    }
    // The removed tools are not merely hidden: they cannot be called here.
    for (name, args) in [("show_gil_monitor", json!({"scope_id":format!("project:{}", "0".repeat(64))})), ("gil_plan_review", json!({"scope_id":"x"}))] {
        rpc_error(c.call(name, args), name);
    }
    // A server started without the choice has no runner tool, listed or callable.
    for env in [&[][..], &[("GIL_MCP_DISPLAY", "headless")][..]] {
        let mut plain = Client::serve_with_env(&scratch("unattended-plain-settings"), env);
        let listed = plain.request("tools/list", json!({}));
        assert!(!listed["result"]["tools"].as_array().unwrap().iter().any(|tool| tool["name"].as_str().unwrap().contains("unattended")), "{env:?}");
        rpc_error(plain.call("gil_unattended_review", json!({"project_root":std::env::temp_dir()})), "runner tool on an ordinary server");
    }
}

#[test]
fn the_choice_without_a_headless_display_serves_nothing() {
    for env in [&[("GIL_MCP_APPROVAL", "unattended")][..], &[("GIL_MCP_DISPLAY", "headless"), ("GIL_MCP_APPROVAL", "always")][..]] {
        let settings = scratch("unattended-refused-settings");
        let out = isolated_command(&settings).envs(env.iter().copied()).stdin(std::process::Stdio::null()).output().expect("gil mcp --serve");
        assert!(!out.status.success(), "{env:?} served");
        assert!(out.stdout.is_empty(), "{env:?} wrote to the protocol stream");
        assert!(String::from_utf8_lossy(&out.stderr).contains("GIL_MCP_APPROVAL"), "{env:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
}

#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_plan_is_answered_by_the_runner_and_the_agent_goes_back_by_itself() {
    let mut r = rig("unattended-flow", &[("data/dates.csv", "id,date\n1,2026-01-02\n2,02/01/2026\n")], direct_start());
    assert_eq!(pending(&mut r), Vec::<Value>::new(), "a fresh project waits for nothing");
    interview(&mut r, &["R1"]);
    assert_eq!(yaml(&r.record)["chains"]["nodes"][0]["approved_plan"]["proposals"][0]["receipt"]["source"], "unattended_runner");

    let c2 = r.open_experiment("R1");
    r.run(c2, &Run { requirement: "R1", problem: "허용 날짜 형식을 벗어나는 값이 존재하는가?",
        files: &[("evidence/C2.md", "벗어나는 값 1건\n")], evidence: "evidence/C2.md", fails_back_to: None });
    let world_at_c2 = world(&r.root);
    let c3 = r.open_experiment("R1");
    r.run(c3, &Run { requirement: "R1", problem: "모든 날짜를 공통 형식으로 변환할 수 있는가?",
        files: &[("evidence/C3.md", "2행을 변환하지 못했다\n"), ("data/dates.csv", "broken\n")], evidence: "evidence/C3.md", fails_back_to: Some("cycle:C2") });
    assert_ne!(world(&r.root), world_at_c2);

    // Going back is the agent's own act: nothing waits for the user, and the runner has no answer to give.
    assert_eq!(pending(&mut r), Vec::<Value>::new());
    rpc_error(decide(&mut r, "revisit", &json!("0".repeat(64)), "approve"), "a recovery is not a subject the runner answers");
    let context = r.context();
    assert!(context.contains("gil_revisit") && !context.contains("버튼"), "{context}");
    let root = r.root.clone();
    let done = ok(revisit(&mut r.c, &root), "the agent goes back");
    let plan = structured(&done).clone();
    assert!(awaiting(&done).is_null(), "{done}");
    assert_eq!((plan["state"].as_str(), plan["from"].as_str(), plan["target"].as_str(), plan["approval_source"].as_str()),
        (Some("completed"), Some("cycle:C3"), Some("cycle:C2"), Some("agent_revisit")), "{done}");

    // The world is C2's again, the failed files are preserved, and the source record names no click.
    assert_eq!(world(&r.root), world_at_c2);
    let preserved = PathBuf::from(plan["archive"].as_str().unwrap());
    let source: Value = serde_json::from_slice(&fs::read(preserved.join("source.json")).unwrap()).unwrap();
    assert_eq!((source["approval_source"].as_str(), source["human_click"].as_bool()), (Some("agent_revisit"), Some(false)), "{source}");
    // The same call again finds the recovery done and changes nothing.
    let again = ok(revisit(&mut r.c, &root), "the same revisit again");
    assert_eq!(structured(&again)["state"], "completed", "{again}");
    assert_eq!(world(&r.root), world_at_c2);

    // The model continues from the recorded state: the next Experiment branches from the failure.
    assert_eq!(r.open_experiment("R1"), 4);
    assert_eq!(r.read()["current_experiment"]["revisit_from"], "cycle:C3");
    assert_eq!(r.experiments("R1")[..2], [("cycle:C2".to_owned(), "success".to_owned()), ("cycle:C3".to_owned(), "failure".to_owned())]);
}

#[cfg(all(feature = "tracking-policy", unix))]
#[test]
fn a_tracked_scope_start_is_approved_by_the_runner_and_recorded_as_unattended() {
    let mut r = rig("unattended-start", &[("app.py", "print('hi')\n")], json!({"start_kind":"tracked_scope", "locale":"en"}));
    assert_eq!(pending(&mut r), Vec::<Value>::new(), "no proposal yet");
    let status = ok(r.model("gil_start_status", json!({})), "status");
    assert_eq!(structured(&status)["phase"], "preparing");
    let rules = "# approved by the runner\n.env\n";
    let prepared = ok(r.model("gil_start_prepare", json!({"rules":rules})), "prepare");
    assert_eq!((structured(&prepared)["phase"].as_str(), awaiting(&prepared)), (Some("awaiting_approval"), json!(["start"])), "{prepared}");
    assert!(!everything(&prepared).contains("show_gil_monitor"), "{prepared}");
    let waits = pending(&mut r);
    assert_eq!((waits.len(), waits[0]["subject"].as_str(), waits[0]["kind"].as_str()), (1, Some("start"), Some("decide")), "{waits:?}");
    refused(decide(&mut r, "start", &json!("0".repeat(64)), "approve"), "an answer for a digest that does not wait");
    assert!(!r.root.join(".gil/state.yaml").exists(), "a stale answer started the project");
    let done = ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    assert_eq!(structured(&done)["result"]["phase"], "started", "{done}");
    let status = ok(r.model("gil_start_status", json!({})), "status after the start");
    assert_eq!(structured(&status)["phase"], "started");
    // The language named on gil_start holds through the preparation and after the start, in this
    // process and in the next one: nothing falls back to the default language in between.
    let hangul = |text: &str| text.chars().any(|c| ('가'..='힣').contains(&c));
    // (The recommendation catalog inside the proposal is still written in Korean in the Core itself;
    // that text is not from the language table and is not what this checks.)
    for (what, frame) in [("prepare", &prepared), ("status", &status)] {
        let said = format!("{} {}", structured(frame)["said"].as_str().unwrap_or_default(), structured(frame)["next"].as_str().unwrap_or_default());
        assert!(!hangul(&said), "{what} does not speak the named language: {said}");
    }
    assert!(!hangul(&r.context()), "the started project speaks the named language");
    assert_eq!(structured(&status)["history"][0]["response"], json!({"decision":"approve","source":"unattended_runner"}));
    assert!(awaiting(&status).is_null(), "{status}");
    assert_eq!(fs::read_to_string(r.root.join(".gilignore")).unwrap(), rules, "the approved bytes are the policy file");
    // The started project reads back in a new process: the stored approval mark is accepted on load.
    let (exit, noise) = std::mem::replace(&mut r.c, Client::serve_with_env(&r.settings, UNATTENDED)).eof();
    assert!(exit.success() && noise.is_empty(), "{exit:?} {noise:?}");
    let context = r.context();
    assert!(context.contains("cycle:C1") && !hangul(&context), "{context}");
}

/// A tracked-scope start in a self-model build is format 14: the tracked shape plus the self pool. The
/// agent's own `gil_close.self` records what the user said as short-term Memory, which stays short until a
/// close decides it, and the context shows it — the path the benchmark runner's model walks.
#[cfg(all(feature = "self-model", feature = "tracking-policy", not(feature = "world-cycles")))]
#[test]
fn a_tracked_scope_start_keeps_a_self_pool_that_closes_decide() {
    let mut r = rig("unattended-self", &[("app.py", "print('hi')\n")], json!({"start_kind":"tracked_scope", "locale":"en"}));
    ok(r.model("gil_start_prepare", json!({"rules":".env\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    assert!(record_bytes(&r.record).starts_with(format!("format: {}\n", gil::SELF_TRACKING_FORMAT).as_bytes()));

    ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question");
    let told = "relations: [{ with: \"participant:U1\", description: the user }]\nnew: [{ kind: memory, form: claim, text: the report is per item, source: { relation: \"participant:U1\", said_in: this } }]";
    let closed = ok(r.model("gil_close", json!({"report":QUESTION, "self": told})), "question with a told claim");
    assert!(everything(&closed).contains("M1"), "the receipt names the new short-term item: {closed}");
    let record = String::from_utf8(record_bytes(&r.record)).unwrap();
    assert!(record.contains("memory:M1") || record.contains("id: M1"), "{record}");

    ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation");
    let before = record_bytes(&r.record);
    // A broken self update is refused alone: the refusal says the report is fine and shows no
    // Report skeleton to rewrite.
    let broken = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":INTERPRETATION,"self":"manage: { promote: [memory:M9] }"}})), "a self naming no such item");
    assert!(everything(&broken).contains("memory:M9"), "{broken}");
    assert!(everything(&broken).contains("Only the self update was refused") && !everything(&broken).contains("Rewrite the report object"), "{broken}");
    assert_eq!(record_bytes(&r.record), before, "a refused close records nothing");
    // A close that names no item keeps memory:M1 short.
    ok(r.model("gil_close", json!({"report":INTERPRETATION})), "a close without self");
    let context = r.context();
    assert!(context.contains("M1") && context.contains("the report is per item"), "{context}");

    // A plan proposal takes no self and is not refused for the short-term memory:M1 (the benchmark
    // run of 2026-12-14 deadlocked there). The Synthesis close may decide it.
    ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis");
    ok(r.model("gil_plan_propose", json!({"draft":draft(&["R1"], &["step:C1/S1".to_owned(), "step:C1/S2".to_owned()], &[])})), "a proposal with M1 short");
    let waits = pending(&mut r);
    ok(decide(&mut r, "plan", &waits[0]["digest"], "approve"), "runner approves the plan");
    let read = r.read();
    ok(r.model("gil_close", json!({"report":read["close_report"], "self":"manage: { promote: [memory:M1] }"})), "the Synthesis close carries self");
    let context = r.context();
    assert!(context.contains("memory:M1 claim"), "{context}");
}

/// A build with the world Cycles begins every new project with a Survey, a tracked-scope start too:
/// a caller still naming `begin_with: survey` is accepted, an Interview start is refused and changes
/// nothing, and the scope the runner approves (a dependency folder with a link in it excluded)
/// creates a Project whose first Cycle is a Survey.
#[cfg(all(feature = "tracking-policy", feature = "world-cycles", unix))]
#[test]
fn a_tracked_scope_start_always_opens_a_survey() {
    let mut r = rig("unattended-survey", &[("app.py", "print('hi')\n"), ("node_modules/pkg/cli.js", "x\n")],
        json!({"start_kind":"tracked_scope", "locale":"en"}));
    fs::create_dir_all(r.root.join("node_modules/.bin")).unwrap();
    std::os::unix::fs::symlink("../pkg/cli.js", r.root.join("node_modules/.bin/pkg")).unwrap();
    ok(r.model("gil_start", json!({"start_kind":"tracked_scope", "begin_with":"survey"})), "a caller that still names survey");
    let ledger = fs::read(r.root.join(".gil/start/preparation.json")).unwrap();
    refused(r.model("gil_start", json!({"start_kind":"tracked_scope", "begin_with":"interview"})), "an Interview start");
    assert_eq!(fs::read(r.root.join(".gil/start/preparation.json")).unwrap(), ledger, "a refused start changed the preparation");
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    let done = ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    assert_eq!(structured(&done)["result"]["phase"], "started", "{done}");
    let status = ok(r.model("gil_start_status", json!({})), "status after the start");
    assert!(structured(&status)["next"].as_str().is_some_and(|next| next.starts_with("New Survey")), "{status}");
    let context = r.context();
    assert!(context.contains("cycle:C1 · survey"), "{context}");
    assert!(r.root.join("node_modules/.bin/pkg").symlink_metadata().unwrap().file_type().is_symlink(), "the excluded link is left alone");
}

/// A tracked-scope project goes back inside its approved scope: the tracked files return to the
/// target Cycle's world, and nothing the policy excludes — a dependency folder with a link in it,
/// a secret file, the policy file itself — is created, changed or removed.
#[cfg(all(feature = "tracking-policy", unix))]
const RULES: &str = "node_modules/\n.env\n";

/// A tracked-scope project after a successful C2 and a failed C3 that also touched excluded paths.
#[cfg(all(feature = "tracking-policy", unix))]
fn tracked_failure(label: &str) -> (Rig, std::collections::BTreeMap<String, Vec<u8>>) {
    let rules = RULES;
    let mut r = rig(label, &[("app.py", "print('hi')\n"), ("node_modules/pkg/index.js", "module.exports = 1\n"), (".env", "KEY=first\n")],
        json!({"start_kind":"tracked_scope"}));
    std::os::unix::fs::symlink("../pkg/index.js", { fs::create_dir_all(r.root.join("node_modules/.bin")).unwrap(); r.root.join("node_modules/.bin/pkg") }).unwrap();
    ok(r.model("gil_start_prepare", json!({"rules":rules})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);

    // C2 succeeds and leaves a tracked file. C3 changes tracked files, also touches excluded ones, and fails.
    let experiment = |r: &mut Rig, files: &[(&str, &str)], evidence: &str, fails_back_to: Option<&str>| {
        let n = r.open_experiment("R1");
        r.open_verify("R1", "합의한 형식으로 출력하는가?");
        for (path, bytes) in files { r.write(path, bytes); }
        let failed = fails_back_to.is_some();
        ok(r.model("gil_close", json!({"report":format!("execution: 합성 자료를 관측했다\nresult: 관측을 남겼다\nplan_document: {PLAN_DOCUMENT}\nevidence_files: {evidence}\n")})), "close verify");
        ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
        ok(r.model("gil_close", json!({"report":analysis_report(failed)})), "close analysis");
        let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
        let closed = ok(r.model("gil_close", json!({"report":outcome_report(failed)})), "close outcome");
        assert!(!everything(&closed).contains("expected_owner"), "a project without images is told to cite them: {closed}");
        ok(r.model("gil_close", json!({"report":cycle_report(n, &outcome, fails_back_to)})), "close experiment");
        n
    };
    assert_eq!(experiment(&mut r, &[("evidence/C2.md", "형식이 맞다\n"), ("app.py", "print('second')\n")], "evidence/C2.md", None), 2);
    let world_at_c2 = world(&r.root);
    assert_eq!(experiment(&mut r, &[("evidence/C3.md", "형식이 깨졌다\n"), ("app.py", "broken\n"), ("lib/new.py", "x = 1\n"),
        (".env", "KEY=changed-during-c3\n"), ("node_modules/pkg/index.js", "module.exports = 3\n"), ("node_modules/added.js", "3\n")], "evidence/C3.md", Some("cycle:C2")), 3);
    (r, world_at_c2)
}

#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_tracked_scope_project_goes_back_inside_its_approved_scope_and_leaves_excluded_paths_alone() {
    let (mut r, world_at_c2) = tracked_failure("unattended-tracked-recovery");
    let rules = RULES;

    let root = r.root.clone();
    let done = ok(revisit(&mut r.c, &root), "the agent goes back");
    let plan = structured(&done).clone();
    assert_eq!((plan["state"].as_str(), plan["from"].as_str(), plan["target"].as_str(), plan["policy"].as_str()), (Some("completed"), Some("cycle:C3"), Some("cycle:C2"), Some("approved-tracking-policy-scope-v1")), "{plan}");
    let mut listed: Vec<(&str, &str)> = plan["changes"].as_array().unwrap().iter().map(|c| (c["path"].as_str().unwrap(), c["action"].as_str().unwrap())).collect();
    listed.sort();
    assert_eq!(listed, [("app.py", "replace"), ("evidence/C3.md", "preserve"), ("lib/new.py", "preserve")], "only tracked paths are in the plan");

    // Tracked files are C2's again. Excluded paths keep what C3 left there; the policy file is untouched.
    let now = world(&r.root);
    assert_eq!(now["app.py"], b"print('second')\n");
    assert!(!now.contains_key("evidence/C3.md") && !now.contains_key("lib/new.py") && now.contains_key("evidence/C2.md"));
    assert_eq!(now[".env"], b"KEY=changed-during-c3\n");
    assert_eq!(now["node_modules/pkg/index.js"], b"module.exports = 3\n");
    assert_eq!(now["node_modules/added.js"], b"3\n");
    assert_eq!(now[".gilignore"], rules.as_bytes());
    assert!(fs::symlink_metadata(r.root.join("node_modules/.bin/pkg")).unwrap().file_type().is_symlink());
    for (path, bytes) in &world_at_c2 {
        if !path.starts_with("node_modules/") && path != ".env" { assert_eq!(&now[path], bytes, "{path}"); }
    }
    // The replaced and removed tracked files are preserved; excluded files were never copied.
    let preserved = PathBuf::from(plan["archive"].as_str().unwrap());
    let mapping: Value = serde_json::from_slice(&fs::read(preserved.join("files.json")).unwrap()).unwrap();
    let saved: Vec<&str> = mapping.as_array().unwrap().iter().map(|m| m["path"].as_str().unwrap()).collect();
    assert!(saved.contains(&"app.py") && saved.contains(&"lib/new.py") && !saved.iter().any(|p| p.starts_with("node_modules/") || *p == ".env" || *p == ".gilignore"), "{saved:?}");
    // The Chain goes on: the next Experiment branches from the failure, in a new process too.
    let (exit, noise) = std::mem::replace(&mut r.c, Client::serve_with_env(&r.settings, UNATTENDED)).eof();
    assert!(exit.success() && noise.is_empty(), "{exit:?} {noise:?}");
    assert_eq!(r.open_experiment("R1"), 4);
    assert_eq!(r.read()["current_experiment"]["revisit_from"], "cycle:C3");

    ok(r.model("gil_open", json!({"kind":"define","contract":CONTRACT})), "define after going back");
    ok(r.model("gil_close", json!({"report":{"problem":"형식이 깨진 까닭을 좁힌다","success_condition":"app.py 가 합의한 형식으로 출력한다"}})), "close define");
    ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "hypothesis after going back");
    // A Hypothesis says what it will change: an Experiment that only checks is refused, and the
    // skeleton the refusal carries has the field.
    let bare = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"hypothesis":"출력 줄을 고치면 된다","rationale":"줄이 하나다","guardrail":"다른 파일은 두지 않는다"}}})), "a Hypothesis without its change");
    assert!(everything(&bare).contains("\\\"change\\\""), "{bare}");
    ok(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"hypothesis":"출력 줄을 고치면 된다","change":"app.py 의 print 줄","rationale":"줄이 하나다","guardrail":"다른 파일은 두지 않는다"}}})), "a Hypothesis with its change");
}

/// A failed Hypothesis goes back inside its own Cycle: the Outcome names this Cycle's Define, the
/// receipt says to call gil_revisit, and gil_revisit returns the tracked files to the world before the
/// Verify (keeping a copy of what it took away). A new Hypothesis then follows the same Define, and the
/// failed Verify stays on record.
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_failed_hypothesis_goes_back_inside_its_cycle_and_tries_another() {
    let mut r = rig("unattended-step-revisit", &[("app.py", "print('hi')\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":RULES})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);
    let n = r.open_experiment("R1");
    r.open_verify("R1", "Does app.py print the agreed format?");
    let before = world(&r.root);
    r.write("app.py", "broken\n");
    r.write("evidence/C2.md", "the format broke\n");
    let verified = ok(r.model("gil_close", json!({"report":format!("execution: ran app.py\nresult: the output broke\nplan_document: {PLAN_DOCUMENT}\nevidence_files: evidence/C2.md\n")})), "close verify");
    let analysis = ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    // A project that keeps no images is never told how to cite them: the hint led to expected_owner
    // sent without visuals in every task (2026-11-30).
    for receipt in [&verified, &analysis] { assert!(!everything(receipt).contains("expected_owner"), "{receipt}"); }
    // same needs the kind of input the request is judged by, not only the same metric: success was
    // judged on non-isomorphic pairs, mocked forms and easier oracles (2026-11-30).
    assert!(everything(&analysis).contains("입력의 종류") || everything(&analysis).contains("kind of input"), "{analysis}");
    // A stand-in whose error sits at rounding level lies in the method's own forms: KS trials read
    // 1e-17..1e-30 on their own fields as the item's observation and scored 5.6e-6 (2026-12-01, B4).
    assert!(everything(&analysis).contains("반올림") || everything(&analysis).contains("rounding"), "{analysis}");
    ok(r.model("gil_close", json!({"report":analysis_report(true)})), "close analysis");
    ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
    let define = format!("step:C{n}/S1");
    let closed = ok(r.model("gil_close", json!({"report":{"verdict":"failure","lesson":"this method breaks the output",
        "changed":"app.py","next_direction.action":"revisit","next_direction.target_node_ref":define,
        "next_direction.reason":"try another method for the same Define"}})), "close outcome with a step revisit");
    let said = everything(&closed);
    assert!(said.contains("gil_revisit") && !said.contains("이 Cycle 의 Report 를 적어 닫는다"), "the receipt does not lead back: {closed}");
    assert!(!said.contains("{kind: cycle}"), "{closed}");
    // "with no arguments" was read literally: trials sent {} and heard only "Invalid GIL tool
    // arguments" (2026-12-01, B4). The receipt names the one argument, and {} is told it.
    assert!(said.contains("gil_revisit(project_root)") && !said.contains("인수 없이"), "{closed}");
    let bare = r.c.request("tools/call", json!({"name":"gil_revisit","arguments":{}})).to_string();
    assert!(bare.contains("project_root") && !bare.contains("Invalid GIL tool arguments"), "{bare}");

    let root = r.root.clone();
    let done = ok(revisit(&mut r.c, &root), "the agent goes back inside the Cycle");
    let said = everything(&done);
    assert!(said.contains("이 Cycle 안에서 되돌아갔다") && said.contains("hypothesis") && !said.contains("Monitor"), "{done}");
    // The receipt names both ends of the move: the closed Outcome it leaves and the Define it returns to.
    assert!(said.contains(&format!("step:C{n}/S5")) && said.contains(&define), "the receipt leaves where it went blank: {done}");
    // Going back to the Define keeps its condition: a trial read the target as leave to rewrite it (2026-11-30).
    assert!(said.contains("성공 조건은 그대로") || said.contains("success condition stay"), "{done}");
    assert_eq!(world(&r.root)["app.py"], before["app.py"], "the tracked file is back to the world before the Verify");
    assert!(!world(&r.root).contains_key("evidence/C2.md"));
    let kept = regex_lite_path(&said).expect("the receipt names where the taken files are kept");
    assert_eq!(fs::read_to_string(PathBuf::from(&kept).join("app.py")).unwrap(), "broken\n", "{said}");

    // The same Cycle goes on with a new Hypothesis after the same Define.
    let opened = ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "a new hypothesis in the same Cycle");
    assert!(everything(&opened).contains(&format!("step:C{n}/S6")), "{opened}");
    let status = ok(r.model("gil_status", json!({})), "status");
    assert!(everything(&status).contains(&format!("cycle:C{n}")), "{status}");
}

/// A failed Outcome may keep the world and go on (2026-12-13, Step level only): with
/// `carry_forward` nothing is restored, the receipt leads to a new Hypothesis below the Outcome, the
/// failed Verify's files stay in the folder and the new Hypothesis closes on them. This works on a
/// whole-folder project too, where a Step revisit is refused.
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_failed_outcome_keeps_the_world_and_goes_on_with_a_new_hypothesis() {
    let mut r = rig("unattended-carry-forward", &[("app.py", "print('hi')\n")], direct_start());
    interview(&mut r, &["R1"]);
    let n = r.open_experiment("R1");
    let verify = r.open_verify("R1", "Does app.py print the agreed format?");
    r.write("app.py", "print('hi', end='')\n");
    r.write("evidence/C2.md", "half of the format is there\n");
    let root = r.root.clone();
    ok(r.c.call("gil_close", verify_args(&root, &verify, &format!("execution: ran app.py\nresult: the newline is gone but the prefix is still missing\nplan_document: {PLAN_DOCUMENT}\nevidence_files: evidence/C2.md\n"))), "close verify");
    let after_verify = world(&r.root);
    ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    ok(r.model("gil_close", json!({"report":analysis_report(true)})), "close analysis");
    let opened = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
    assert!(everything(&opened).contains("carry_forward"), "the Outcome skeleton offers the choice: {opened}");
    let closed = ok(r.model("gil_close", json!({"report":{"verdict":"failure","lesson":"the newline fix holds; the prefix is still missing",
        "changed":"app.py","next_direction.action":"carry_forward",
        "next_direction.reason":"the newline change is a basis the next hypothesis builds on"}})), "close outcome keeping the world");
    let said = everything(&closed);
    assert!(said.contains("gil_open(kind: hypothesis)") && !said.contains("gil_revisit(project_root)"), "the receipt does not lead on: {closed}");
    assert_eq!(world(&r.root), after_verify, "nothing was restored");

    let refused = r.model("gil_open", json!({"kind":"verify","contract":CONTRACT}));
    assert!(everything(&refused).contains("carry_forward"), "{refused}");
    let hypothesis = ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "a new hypothesis below the Outcome");
    assert!(everything(&hypothesis).contains(&format!("step:C{n}/S6")), "{hypothesis}");
    assert_eq!(fs::read_to_string(r.root.join("app.py")).unwrap(), "print('hi', end='')\n", "the failed Verify's file is kept");
    let context = ok(r.model("gil_context", json!({})), "context");
    assert!(!everything(&context).contains("gil_revisit(project_root)"), "{context}");
}

/// The process dies after the first file of an approved tracked-scope recovery was replaced. The
/// next process rolls the half-done restore back although the folder as a whole cannot be observed
/// (the excluded dependency folder holds a link), and the same approval is then resumed by the model.
#[cfg(all(feature = "tracking-policy", unix, debug_assertions))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_tracked_scope_recovery_interrupted_by_process_death_rolls_back_and_resumes() {
    let (mut r, world_at_c2) = tracked_failure("unattended-tracked-crash");
    let world_at_c3 = world(&r.root);
    let crashing: Vec<(&str, &str)> = UNATTENDED.iter().copied().chain([("GIL_RESTORE_CRASH", "after-first-apply")]).collect();
    let (exit, noise) = std::mem::replace(&mut r.c, Client::serve_with_env(&r.settings, &crashing)).eof();
    assert!(exit.success() && noise.is_empty(), "{exit:?} {noise:?}");
    r.c.call_expecting_crash("gil_revisit", json!({"project_root":r.root}));
    assert_ne!(world(&r.root), world_at_c3, "the restore had started when the process died");

    r.c = Client::serve_with_env(&r.settings, UNATTENDED);
    // The started recovery is durable. The model's next gil_revisit first rolls the half-done restore
    // back — by the touched paths alone, since the whole folder cannot be observed — and then resumes it.
    let resumed = ok(r.model("gil_revisit", json!({})), "resume the approved recovery");
    assert!(awaiting(&resumed).is_null(), "{resumed}");
    assert_eq!(pending(&mut r), Vec::<Value>::new());
    let now = world(&r.root);
    assert_eq!(now["app.py"], world_at_c2["app.py"]);
    assert!(!now.contains_key("evidence/C3.md") && !now.contains_key("lib/new.py"));
    assert_eq!((now[".env"].as_slice(), now["node_modules/added.js"].as_slice(), now[".gilignore"].as_slice()), (&b"KEY=changed-during-c3\n"[..], &b"3\n"[..], RULES.as_bytes()));
    assert_eq!(r.open_experiment("R1"), 4);
}

/// A new Interview approves a second revision of the plan. The plan document GIL saved for the
/// first revision is its own file: the next Verify finds the second revision's document there.
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn the_saved_plan_document_follows_the_revision_a_new_interview_approved() {
    let mut r = rig("unattended-plan-revision", &[("data/in.txt", "input\n")], direct_start());
    interview(&mut r, &["R1"]);
    let c2 = r.open_experiment("R1");
    r.run(c2, &Run { requirement: "R1", problem: "입력 파일이 있는가?", files: &[("evidence/C2.md", "있다\n")], evidence: "evidence/C2.md", fails_back_to: None });
    let first = fs::read_to_string(r.root.join(PLAN_DOCUMENT)).unwrap();

    // The list changes only in an Interview; the files stay as they are.
    ok(r.model("gil_open", json!({"kind":"interview"})), "a new Interview");
    interview(&mut r, &["R1", "R2"]);
    assert_eq!(fs::read_to_string(r.root.join(PLAN_DOCUMENT)).unwrap(), first, "an Interview changes no file");
    assert_eq!(r.read()["active_plan"]["revision"], 2);

    // open_verify itself checks that the saved file is the bound document, here revision 2's.
    let c4 = r.open_experiment("R2");
    r.run(c4, &Run { requirement: "R2", problem: "두 번째 항목을 확인할 수 있는가?", files: &[("evidence/C4.md", "확인했다\n")], evidence: "evidence/C4.md", fails_back_to: None });
    let second = fs::read_to_string(r.root.join(PLAN_DOCUMENT)).unwrap();
    assert!(second != first && second.contains("R2"), "the document of revision 2 replaced GIL's earlier save");
}

/// An unattended session reads its instructions once, so its answers do not repeat them: an opening
/// receipt carries the step's own content, a plan view names each item's text once, and a closed
/// Experiment names the link the next one opens with (2026-11-28: a plan read was 28,000 characters
/// and was read fourteen times in one trial).
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn answers_say_each_thing_once() {
    let mut r = rig("unattended-concise", &[("data/in.txt", "input\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1", "R2"]);
    let read = r.read();
    assert_eq!(read["pending"], json!(["R1", "R2"]), "pending lists ids");
    assert!(read["requirements"][0]["question"].is_null() && read["requirements"][0]["id"] == "R1", "{}", read["requirements"]);
    assert!(read["active_plan"]["items"][0]["question"].is_string() && read["executed_cycles"].is_null());
    // Outside a Synthesis an item is named by id, place and question; the approved proposal does
    // not repeat the plan, and the answer says where each item is in full.
    let item = read["active_plan"]["items"][0].as_object().unwrap();
    assert!(item.keys().all(|key| matches!(key.as_str(), "id" | "part_of" | "question")), "{item:?}");
    assert!(read["proposal"]["draft"].is_null(), "{}", read["proposal"]);
    assert!(read["items_in_full"].as_str().is_some_and(|said| said.contains("plan/approved-plan.md")), "{read}");

    let n = r.open_experiment("R1");
    let define = everything(&ok(r.model("gil_open", json!({"kind":"define","contract":CONTRACT})), "define"));
    for repeated in ["GIL 훅은 설치하지", "진행 경계", "installs no hooks", "Progress boundary"] { assert!(!define.contains(repeated), "{repeated} is repeated in a receipt: {define}"); }
    assert!(define.contains("evidence 파일에 항목 R1 결과가 저장된다"), "the Define names its item in full: {define}");
    ok(r.model("gil_close", json!({"report":{"problem":"입력 파일이 있는가?","success_condition":"data/in.txt 를 읽을 수 있다"}})), "close define");
    ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "hypothesis");
    ok(r.model("gil_close", json!({"report":{"hypothesis":"읽으면 된다","change":"none","rationale":"파일이 있다","guardrail":"다른 파일은 두지 않는다"}})), "close hypothesis");
    ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
    r.write("evidence/C.md", "있다\n");
    ok(r.model("gil_close", json!({"report":{"execution":"봤다","result":"있다","command":"cat data/in.txt","observed":"input","plan_document":PLAN_DOCUMENT,"evidence_files":"evidence/C.md"}})), "close verify");
    ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    ok(r.model("gil_close", json!({"report":analysis_report(false)})), "close analysis");
    let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
    ok(r.model("gil_close", json!({"report":outcome_report(false)})), "close outcome");
    let closed = everything(&ok(r.model("gil_close", json!({"report":cycle_report(n, &outcome, None)})), "close experiment"));
    let digest = read["active_plan"]["digest"].as_str().unwrap();
    assert!(closed.contains(digest) && closed.contains("Items with no Experiment yet: R2"), "the next link is not in the closing receipt: {closed}");

    // An Interview that may close the Chain names the Experiment that checked the whole on the files
    // as they are. A citation of a command names none; the Experiment just closed is that world.
    ok(r.model("gil_open", json!({"kind":"interview"})), "a later Interview");
    ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question");
    ok(r.model("gil_close", json!({"report":QUESTION})), "close question");
    ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation");
    let raw = |r: &mut Rig, report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));
    let mut ending = json!({"interpretation":"R2 는 할 수 없다","unresolved":"없음","untried":"none","why_nothing_more":"R2 의 입력이 없다",
        "whole_check":"cat data/in.txt — printed input"});
    let cited = refused(raw(&mut r, ending.clone()), "a whole check that names no Experiment");
    assert!(everything(&cited).contains("whole_check") && everything(&cited).contains("cycle:C"), "{cited}");
    // Naming no Cycle is said as that, not as files that changed.
    assert!(everything(&cited).contains("names no") || everything(&cited).contains("가리키는 Cycle 이 없다"), "{cited}");
    // A ref followed by a colon is still that ref (two trials were refused on `cycle:C15: …`, 2026-11-30).
    ending["whole_check"] = json!(format!("cycle:C{n}: ran cat data/in.txt on the final files — printed input"));
    ok(raw(&mut r, ending), "a whole check that names the Experiment whose world is the current one");
}

/// A result that could not be judged is not a failure: it closes as inconclusive, keeps the files and
/// hands on to a follow-up Experiment. An Experiment's Cycle Report and the Chain Report are one
/// form (analysis, reflection, direction). A failed Chain may go back: the Chain stays closed, the
/// files return to the world of the Cycle it named, and the next Chain starts from there.
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn an_unjudged_result_hands_on_and_a_failed_chain_goes_back_to_a_named_world() {
    let mut r = rig("unattended-report-form", &[("app.py", "print('first')\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);
    let raw = |r: &mut Rig, report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));
    let verify = |r: &mut Rig, n: u32, app: &str| {
        r.open_verify("R1", "합의한 형식으로 출력하는가?");
        r.write("app.py", app);
        r.write(&format!("evidence/C{n}.md"), "관측\n");
        ok(r.model("gil_close", json!({"report":format!("execution: 관측했다\nresult: 남겼다\nplan_document: {PLAN_DOCUMENT}\nevidence_files: evidence/C{n}.md\n")})), "close verify");
        ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    };

    // C2: the deciding observation could not be made.
    let c2 = r.open_experiment("R1");
    verify(&mut r, c2, "print('second')\n");
    let unnamed = refused(raw(&mut r, json!({"hypothesis_fit":"모른다","problem_solved":"unknown","success_condition_met":"unknown","unverified":"none","guardrail_triggered":"no","interpretation":"잴 수단이 없었다"})), "unknown with nothing unverified");
    assert!(everything(&unnamed).contains("unverified"), "{unnamed}");
    // `none` with words that place it is still none: here it contradicts unknown, as a bare none does.
    // Only an exact none is none: "none for this Define; …" names something, and beside true it is refused.
    let placed = refused(raw(&mut r, json!({"hypothesis_fit":"yes","problem_solved":"true","success_condition_met":"true","unverified":"none for this Define's fixed benchmark","against_item":"same","guardrail_triggered":"no","interpretation":"빠르다"})), "true beside a qualified none");
    assert!(everything(&placed).contains("unverified"), "{placed}");
    // An Analysis sets what it saw beside the approved item's observation.
    let bare = refused(raw(&mut r, json!({"hypothesis_fit":"모른다","problem_solved":"unknown","success_condition_met":"unknown","unverified":"속도를 잴 기준 구현이 없었다","guardrail_triggered":"no","interpretation":"잴 수단이 없었다"})), "no against_item");
    assert!(everything(&bare).contains("against_item"), "{bare}");
    ok(raw(&mut r, json!({"hypothesis_fit":"모른다","problem_solved":"unknown","success_condition_met":"unknown","unverified":"속도를 잴 기준 구현이 없었다","against_item":"the item's speed observation was not made","guardrail_triggered":"no","interpretation":"잴 수단이 없었다"})), "an Analysis that could not judge");
    let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
    let as_failure = refused(raw(&mut r, json!({"verdict":"failure","lesson":"못 쟀다","changed":"app.py","next_direction.action":"close_cycle","next_direction.reason":"판정"})), "an unjudged result called a failure");
    assert!(everything(&as_failure).contains("inconclusive"), "{as_failure}");
    ok(raw(&mut r, json!({"verdict":"inconclusive","lesson":"기준 구현부터 만들어야 잴 수 있다","next_direction.action":"close_cycle","next_direction.reason":"판정"})), "an inconclusive Outcome");
    let bare = refused(raw(&mut r, json!({"verdict":"inconclusive","outcome_ref":outcome,"handoff_summary":"못 쟀다","next_direction.action":"open_child","next_direction.reason":"후속"})), "a Cycle Report without analysis");
    assert!(everything(&bare).contains("analysis"), "{bare}");
    refused(raw(&mut r, json!({"verdict":"inconclusive","outcome_ref":outcome,"handoff_summary":"못 쟀다","analysis":"판정 못 함","reflection":"수단부터","next_direction.action":"revisit","next_direction.target_cycle_ref":"cycle:C1","next_direction.reason":"되돌아감"})), "going back from an unjudged result");
    ok(raw(&mut r, json!({"verdict":"inconclusive","outcome_ref":outcome,"handoff_summary":"못 쟀다","analysis":"출력은 봤고 속도는 판정하지 못했다","reflection":"잴 수단을 먼저 만들었어야 했다","next_direction.action":"open_child","next_direction.reason":"빠진 관측을 하는 후속 실험"})), "an inconclusive Cycle hands on");
    assert_eq!(fs::read_to_string(r.root.join("app.py")).unwrap(), "print('second')\n", "the files stay");

    // C3: the follow-up, which succeeds and changes the file again.
    let c3 = r.open_experiment("R1");
    assert_eq!(c3, c2 + 1);
    verify(&mut r, c3, "print('third')\n");
    ok(r.model("gil_close", json!({"report":analysis_report(false)})), "close analysis");
    let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
    ok(r.model("gil_close", json!({"report":outcome_report(false)})), "close outcome");
    ok(r.model("gil_close", json!({"report":cycle_report(c3, &outcome, None)})), "close experiment");

    // The closing Interview judges the Chain a failure, and its Report goes back to C2's world.
    ok(r.model("gil_open", json!({"kind":"interview"})), "closing Interview");
    let mut basis = Vec::new();
    for (kind, report) in [("question", QUESTION), ("interpretation", INTERPRETATION)] {
        basis.push(step_ref(&ok(r.model("gil_open", json!({"kind":kind,"contract":CONTRACT})), kind), kind));
        ok(r.model("gil_close", json!({"report":report})), kind);
    }
    let synthesis = step_ref(&ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis"), "synthesis");
    ok(r.model("gil_plan_propose", json!({"draft":draft(&["R1"], &basis, &[("chain_verdict", "failure")])})), "closing proposal");
    let waits = pending(&mut r);
    ok(decide(&mut r, "plan", &waits[0]["digest"], "approve"), "runner approves the closing");
    let approval = ok(r.model("gil_plan_read", json!({})), "read closing receipt");
    let read = structured(&approval);
    let guidance = &approval["result"]["content"][0]["text"];
    ok(r.model("gil_close", json!({"report":read["close_report"]})), "close synthesis");
    let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "open outcome"), "outcome");
    ok(r.model("gil_close", json!({"report":format!("verdict: success\nlesson: 닫기로 했다\nsynthesis_ref: {synthesis}\nnext_direction.action: close_cycle\nnext_direction.reason: 닫는다\n")})), "close outcome");
    let hint = everything(&ok(r.model("gil_close", json!({"report":format!("verdict: success\noutcome_ref: {outcome}\nhandoff_summary: 닫는다\nnext_direction.action: close_chain\nnext_direction.reason: 닫는다\n")})), "close the closing Interview"));
    assert!(!hint.contains("Next Experiment,") && guidance.as_str().unwrap().contains("unattended_runner"),
        "extra experiment={} closing guidance={guidance}", hint.contains("Next Experiment,"));
    let chain = |action: Value| json!({"verdict":"failure","closing_synthesis_ref":synthesis,"handoff_summary":"형식은 맞췄고 속도는 풀지 못했다",
        "analysis":"R1: 출력은 풀림, 속도는 판단할 수 없음(C2)","reflection":"측정 수단 없이 구현부터 했다","next_direction.action":action,"next_direction.reason":"C2 의 세계에서 다시 간다"});
    let no_form = refused(raw(&mut r, json!({"verdict":"failure","closing_synthesis_ref":synthesis,"handoff_summary":"끝"})), "a Chain Report without the form");
    assert!(everything(&no_form).contains("analysis"), "{no_form}");
    let shown = everything(&no_form);
    assert!(shown.contains("R1") && shown.contains("inconclusive") && shown.contains("open_chain"), "the hint shows the form and what the record holds: {shown}");
    refused(raw(&mut r, chain(json!("revisit"))), "going back without naming a Cycle");
    let mut back = chain(json!("revisit"));
    back["next_direction.target_cycle_ref"] = json!(format!("cycle:C{c2}"));
    let closed = everything(&ok(raw(&mut r, back), "the Chain goes back"));
    assert!(closed.contains("gil_restore") && closed.contains(&format!("cycle:C{c2}")), "{closed}");

    // The files are ahead of the named world until restored; the next Chain then starts from it.
    assert_eq!(fs::read_to_string(r.root.join("app.py")).unwrap(), "print('third')\n");
    refused(r.model("gil_open", json!({"kind":"chain"})), "a new Chain before the files went back");
    let restored = everything(&ok(r.model("gil_restore", json!({})), "the files go back"));
    assert_eq!(fs::read_to_string(r.root.join("app.py")).unwrap(), "print('second')\n", "C2's world");
    // What the restore took away is kept, and the receipt names where.
    let kept = regex_lite_path(&restored).expect("the receipt names the folder that keeps what was taken away");
    assert_eq!(fs::read_to_string(PathBuf::from(&kept).join("app.py")).unwrap(), "print('third')\n", "{restored}");
    assert!(!r.root.join(format!("evidence/C{c3}.md")).exists(), "what C3 added is gone from the folder");
    ok(r.model("gil_open", json!({"kind":"chain"})), "the next Chain");
    ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "its Interview goes on from a clean folder");
}

/// While problems of the plan are unsolved, a later Interview asks what has not been tried; a
/// method named there becomes a new item instead of the Chain being closed as a failure.
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn an_unsolved_problem_with_a_method_left_goes_on_instead_of_closing_as_failure() {
    let mut r = rig("unattended-go-on", &[("app.py", "print('first')\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);
    let raw = |r: &mut Rig, report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));

    ok(r.model("gil_open", json!({"kind":"interview"})), "a later Interview with R1 unsolved");
    let question = step_ref(&ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question"), "question");
    ok(r.model("gil_close", json!({"report":QUESTION})), "close question");
    // Something the record leaves out, as an installed package folder is.
    r.write("node_modules/left.js", "x\n");
    let opened = ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation");
    let interpretation = step_ref(&opened, "interpretation");
    let shown = everything(&opened);
    assert!(shown.contains("R1") && shown.contains("untried") && shown.contains("no Experiment"), "the unsolved problems are listed: {shown}");
    // The work is looked at as a whole: the ledger, and what the folder holds outside the record.
    assert!(shown.contains("whole_check") && shown.contains("node_modules/") && shown.contains("outside_record"), "{shown}");
    // A method serves an approved item as it stands; new behaviour is a change of scope (one trial
    // rewrote a working pipeline in its last minutes as an untried method, 2026-11-30).
    assert!(shown.contains("범위 변경") || shown.contains("change of scope"), "{shown}");
    let bare = refused(raw(&mut r, json!({"interpretation":"닫자","unresolved":"없음"})), "an Interpretation without untried");
    assert!(everything(&bare).contains("untried"), "{bare}");
    refused(raw(&mut r, json!({"interpretation":"닫자","unresolved":"없음","untried":"none"})), "none without why_nothing_more");
    let tried = json!({"interpretation":"R1 은 작은 시험부터 다시 한다","unresolved":"없음","untried":"R1: 입력 하나로 좁힌 시험"});
    // Going on with a method needs no whole check yet, but says what lies outside the record.
    let left = refused(raw(&mut r, tried.clone()), "nothing said of what lies outside the record");
    assert!(everything(&left).contains("node_modules/"), "{left}");
    let mut going_on = tried.clone();
    going_on["outside_record"] = json!("node_modules/: not delivered, an item removes it");
    ok(raw(&mut r, going_on), "a method not yet tried");

    ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis");
    // While a Synthesis that keeps the items is open, the plan view carries them in full to copy.
    let copy = r.read();
    assert!(copy["active_plan"]["items"][0]["observation"].is_string() && copy["items_in_full"].is_null(), "{copy}");
    let basis = vec![question, interpretation];
    let closing = everything(&refused(r.model("gil_plan_propose", json!({"draft":draft(&["R1"], &basis, &[("chain_verdict", "failure")])})), "a failure close while a method is listed"));
    assert!(closing.contains("untried") && closing.contains("chain_verdict"), "{closing}");
    // The method serves the unsolved item itself: the plan goes on unchanged, and the next Experiment
    // links to R1. Copies of unsolved items under new ids never solved the originals (2026-11-30).
    let proposed = ok(r.model("gil_plan_propose", json!({"draft":draft(&["R1"], &basis, &[])})), "the plan unchanged");
    assert_eq!(awaiting(&proposed), json!(["plan"]));
    let waits = pending(&mut r);
    ok(decide(&mut r, "plan", &waits[0]["digest"], "approve"), "runner approves the new item");
    let read = r.read();
    ok(r.model("gil_close", json!({"report":read["close_report"]})), "close synthesis");
    let synthesis = read["proposal"]["synthesis_ref"].as_str().unwrap().to_owned();
    let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
    ok(r.model("gil_close", json!({"report":format!("verdict: success\nlesson: 새 방법을 항목으로 더했다\nsynthesis_ref: {synthesis}\nnext_direction.action: close_cycle\nnext_direction.reason: 이어 간다\n")})), "close outcome");
    ok(r.model("gil_close", json!({"report":format!("verdict: success\noutcome_ref: {outcome}\nhandoff_summary: R1 로 이어 간다\nnext_direction.action: open_child\nnext_direction.reason: 같은 항목의 새 방법\n")})), "close the Interview");
    r.open_experiment("R1");
    // What was made before the last Interview is folded to one line in the context: that Interview
    // read it and set the direction since. gil_context grew to 93 000 characters over 66 closed
    // Cycles, more than half of what one trial received (2026-12-06).
    let context = r.context();
    assert!(context.contains("한 줄씩으로 접는다") || context.contains("folded to one line"), "{context}");
    assert!(context.contains("Cycle 1 · interview · success — "), "the first Interview is one line: {context}");
    assert!(context.contains("R1 로 이어 간다"), "the last Interview is carried in full: {context}");
    // An Interview is shown in its own frame: what the user answered, the agent's reading, what
    // stayed open and what was set to try, from its own Questions and Interpretation.
    assert!(context.contains("사용자가 답한 것") || context.contains("what the user answered"), "{context}");
    assert!(context.contains("합성 자료로 항목별 보고서를 작성해줘"), "the user's answer: {context}");
    assert!(context.contains("R1 은 작은 시험부터 다시 한다") && context.contains("R1: 입력 하나로 좁힌 시험"), "the reading and what was set to try: {context}");
}

/// Two refusals say what is wrong in words an agent can act on: an item id outside the allowed
/// characters is named with the rule, and an evidence file that is not there is said to be not there.
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_bad_item_id_and_a_missing_evidence_file_are_refused_in_plain_words() {
    let mut r = rig("unattended-plain-refusals", &[("data/in.txt", "input\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    let mut basis = Vec::new();
    for (kind, report) in [("question", QUESTION), ("interpretation", INTERPRETATION)] {
        basis.push(step_ref(&ok(r.model("gil_open", json!({"kind":kind,"contract":CONTRACT})), kind), kind));
        ok(r.model("gil_close", json!({"report":report})), kind);
    }
    ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis");
    let dotted = everything(&refused(r.model("gil_plan_propose", json!({"draft":draft(&["M1.1"], &basis, &[])})), "an id with a dot"));
    assert!(dotted.contains("M1.1") && dotted.contains("M1-1"), "{dotted}");
    let proposed = ok(r.model("gil_plan_propose", json!({"draft":draft(&["R1"], &basis, &[])})), "propose");
    assert_eq!(awaiting(&proposed), json!(["plan"]));
    let waits = pending(&mut r);
    ok(decide(&mut r, "plan", &waits[0]["digest"], "approve"), "runner approves the plan");
    let read = r.read();
    // A digest retyped by hand loses characters (one trial cut its middle, another typed 28 830 hex
    // characters for four minutes, 2026-11-30). The refusal names the field that differs, and the
    // three approval fields may be left out: GIL fills them from the approval it recorded.
    let mut cut = read["close_report"].clone();
    let digest = cut["plan_digest"].as_str().unwrap().to_owned();
    cut["plan_digest"] = json!(format!("{}{}", &digest[..24], &digest[40..]));
    let said = everything(&refused(r.model("gil_close", json!({"report":cut})), "a cut digest"));
    assert!(said.contains("plan_digest") && said.contains(&digest[..24]), "{said}");
    let mut bare = read["close_report"].clone();
    for field in ["approved", "plan_revision", "plan_digest"] { bare.as_object_mut().unwrap().remove(field); }
    ok(r.model("gil_close", json!({"report":bare})), "close synthesis without the approval fields");
    let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "open outcome"), "outcome");
    let synthesis = read["proposal"]["synthesis_ref"].as_str().unwrap().to_owned();
    ok(r.model("gil_close", json!({"report":format!("verdict: success\nlesson: 합의한 요구를 기록했다\nsynthesis_ref: {synthesis}\nnext_direction.action: close_cycle\nnext_direction.reason: 승인된 요구를 탐색한다\n")})), "close outcome");
    ok(r.model("gil_close", json!({"report":format!("verdict: success\noutcome_ref: {outcome}\nhandoff_summary: 승인받았다\nnext_direction.action: open_child\nnext_direction.reason: 다음 단계로 간다\n")})), "close interview");

    r.open_experiment("R1");
    r.open_verify("R1", "입력 파일이 있는가?");
    let missing = everything(&refused(r.model("gil_close", json!({"report":{"execution":"봤다","result":"있다","command":"cat data/in.txt","observed":"input","plan_document":PLAN_DOCUMENT,"evidence_files":"evidence/gone.md"}})), "evidence that does not exist"));
    assert!(missing.contains("evidence/gone.md") && (missing.contains("There is no file") || missing.contains("파일이 없다")), "{missing}");
}

/// The skeleton a refused close shows carries every field the exploration contract asks for. An
/// agent rewrites its Report from that skeleton: a required field missing from it was left out in
/// dozens of consecutive closes (2026-11-27).
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_refused_verify_or_analysis_shows_the_fields_the_exploration_contract_asks_for() {
    let mut r = rig("unattended-skeleton", &[("data/in.txt", "input\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);
    r.open_experiment("R1");
    let verify = r.open_verify("R1", "입력 파일이 있는가?");
    r.write("evidence/C2.md", "있다\n");
    let _ = &verify;
    let bare = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"execution":"봤다","result":"있다","evidence_files":"evidence/C2.md"}}})), "a Verify without what it ran");
    let shown = everything(&bare);
    for field in ["\\\"command\\\"", "\\\"observed\\\"", "plan/approved-plan.md"] { assert!(shown.contains(field), "{field} is not in the skeleton: {shown}"); }
    ok(r.model("gil_close", json!({"report":{"execution":"봤다","result":"있다","command":"cat data/in.txt","observed":"input","plan_document":PLAN_DOCUMENT,"evidence_files":"evidence/C2.md"}})), "close verify");
    ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    let hedged = refused(r.model("gil_close", json!({"report":{"hypothesis_fit":"yes","problem_solved":true,"success_condition_met":true,"unverified":"the rest was not checked","against_item":"same","guardrail_triggered":"no","interpretation":"봤다"}})), "true beside something unverified");
    let shown = everything(&hedged);
    assert!(shown.contains("unverified") && shown.contains("true | false"), "{shown}");
    // The refusal sends the agent back to its output, case by case: a trial only rewrote unverified
    // as none and kept true over a mixed average that hid the graded case (2026-12-01, VF2 B3).
    assert!(shown.contains("경우마다") || shown.contains("case by case"), "{shown}");
    // "none of …" names what was not seen.
    refused(r.model("gil_close", json!({"report":{"hypothesis_fit":"yes","problem_solved":true,"success_condition_met":true,"unverified":"none of the edge cases were run","against_item":"same","guardrail_triggered":"no","interpretation":"봤다"}})), "true beside none of");
    ok(r.model("gil_close", json!({"report":{"hypothesis_fit":"yes","problem_solved":false,"success_condition_met":false,"unverified":"the rest was not checked","against_item":"same","guardrail_triggered":"no","interpretation":"봤다"}})), "false beside something unverified");
    // An Outcome cannot call that a success, and the Chain cannot be proposed closed as one.
    ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
    refused(r.model("gil_close", json!({"report":outcome_report(false)})), "success after a false Analysis");
    // A failure says what it changed, because going back takes the change out of the files.
    let bare = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"verdict":"failure","lesson":"나머지는 보지 못했다","next_direction.action":"close_cycle","next_direction.reason":"판정을 마쳤다"}}})), "a failure without what it changed");
    assert!(everything(&bare).contains("changed"), "{bare}");
}

/// A success that saw less than the item's own observation does not solve the item: the item stays
/// unsolved, a later Interview asks what is untried, and the Chain is not proposed closed as a success.
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_success_weaker_than_the_item_leaves_it_unsolved_and_no_success_close() {
    let mut r = rig("unattended-weaker", &[("data/in.txt", "input\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);
    let raw = |r: &mut Rig, report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));
    let n = r.open_experiment("R1");
    ok(r.model("gil_open", json!({"kind":"define","contract":CONTRACT})), "define");
    ok(r.model("gil_close", json!({"report":{"problem":"입력 파일이 있는가?","success_condition":"data/in.txt 를 읽을 수 있다"}})), "close define");
    ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "hypothesis");
    ok(r.model("gil_close", json!({"report":{"hypothesis":"읽으면 된다","change":"none","rationale":"파일이 있다","guardrail":"다른 파일은 두지 않는다"}})), "close hypothesis");
    ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
    r.write("evidence/C.md", "있다\n");
    // Visuals sent to a project that keeps no images: the refusal says so first. A schema refusal
    // taught how to attach a PNG, and the agent built visuals for five calls (2026-12-01, KS B3).
    let report = json!({"execution":"봤다","result":"있다","command":"cat data/in.txt","observed":"input","plan_document":PLAN_DOCUMENT,"evidence_files":"evidence/C.md"});
    let root = r.root.clone();
    for extra in [json!({"visuals":{"declaration":{"state":"not_needed","reason":"text"}}}),
                  json!({"expected_owner":{"kind":"step","ref":"C2/S3"},"visuals":{"declaration":{"state":"not_needed","reason":"text"}}}),
                  json!({"expected_owner":{"kind":"step","ref":"C2/S3"}})] {
        let mut arguments = json!({"project_root":root,"report":report});
        for (key, value) in extra.as_object().unwrap() { arguments[key] = value.clone(); }
        // Refused at the wire or by the Core, whichever comes first, and nothing is closed.
        let said = r.c.request("tools/call", json!({"name":"gil_close","arguments":arguments})).to_string();
        assert!((said.contains("이미지를 보관하지 않는") || said.contains("keeps no images")) && !said.contains("New PNG"), "{extra}: {said}");
        // expected_owner alone is not about images: the refusal said "fixing visuals gets the same
        // refusal" to a close that sent no visuals, and the same close came back three times (2026-12-10, B24).
        if extra.get("visuals").is_none() {
            assert!(said.contains("expected_owner 는 이 프로젝트의 gil_close 가 받지 않는") && !said.contains("visuals 를 고쳐"), "{said}");
            assert!(said.contains("지금 열린 Step"), "the refusal says GIL finds the open step itself: {said}");
        }
    }
    // A markdown list of paths names the paths, not "- path" (2026-12-01, KS B3).
    ok(r.model("gil_close", json!({"report":{"execution":"봤다","result":"있다","command":"cat data/in.txt","observed":"input","plan_document":PLAN_DOCUMENT,"evidence_files":"- evidence/C.md"}})), "close verify");
    let analysis = ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    assert!(everything(&analysis).contains("against_item"), "the Analysis receipt names against_item: {analysis}");
    ok(raw(&mut r, json!({"hypothesis_fit":"yes","problem_solved":"true","success_condition_met":"true","unverified":"none",
        "against_item":"weaker: only that the file exists, not the item's saved result","guardrail_triggered":"no","interpretation":"파일은 있다"})), "a narrower success");
    let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
    let closed = everything(&ok(r.model("gil_close", json!({"report":outcome_report(false)})), "close outcome"));
    // The Cycle Report skeleton names what the exploration contract asks of it: without analysis and
    // reflection every trial was refused once for exactly those fields (2026-12-01, B3).
    assert!(closed.contains("analysis:") && closed.contains("reflection:"), "{closed}");
    ok(r.model("gil_close", json!({"report":cycle_report(n, &outcome, None)})), "close experiment");

    // R1 is not solved by that success: the later Interview lists it and asks what is untried.
    ok(r.model("gil_open", json!({"kind":"interview"})), "a later Interview");
    let question = step_ref(&ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question"), "question");
    ok(r.model("gil_close", json!({"report":QUESTION})), "close question");
    let opened = ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation");
    let interpretation = step_ref(&opened, "interpretation");
    assert!(everything(&opened).contains("R1") && everything(&opened).contains("untried"), "R1 is listed as unsolved: {opened}");
    // An untried method shows what the last attempt left unshown; the same kind of check again is
    // not one. Trials ran stand-in after stand-in until the time ran out (2026-12-01, VF2/KS B3).
    assert!(everything(&opened).contains("남긴 것") || everything(&opened).contains("left unshown"), "{opened}");
    // A grader the work cannot see is no reason to stop: every losing KS and VF2 trial recommended
    // closing with untried none because the hidden grader was out of reach, and its stand-ins sat at
    // rounding level inside the method's own forms (2026-12-01, B4).
    assert!(everything(&opened).contains("숨은 채점기") || everything(&opened).contains("cannot see"), "{opened}");
    assert!(everything(&opened).contains("반올림") || everything(&opened).contains("rounding"), "{opened}");
    // "none — why" is none, with its reason: a trial wrote that and was told it had named something to try (2026-11-30).
    ok(raw(&mut r, json!({"interpretation":"닫자고 해 본다","unresolved":"없음","untried":"none — the item's saved result cannot be made here",
        "whole_check":format!("cycle:C{n} ran cat data/in.txt on the final files")})), "an Interpretation that may close");
    ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis");
    let basis = vec![question, interpretation];
    let refused_close = everything(&refused(r.model("gil_plan_propose", json!({"draft":draft(&["R1"], &basis, &[("chain_verdict", "success")])})), "a success close over a weaker success"));
    assert!(refused_close.contains("R1") && refused_close.contains("against_item"), "{refused_close}");
    // It sends the work to the item itself, not to a copy of it under a new id.
    assert!(refused_close.contains("requirement_id"), "{refused_close}");
}

/// A failure the work showed on an item is answered by another way to meet it, never by none. KS
/// trials saw their own stricter stand-ins fail (8.5e-4 against 1e-7), wrote untried none because the
/// hidden grader was out of reach, and closed with four hours left (2026-12-01, B5). The untried
/// guidance read as "another way to observe", so a failure already observed left nothing to name.
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_failure_seen_on_an_item_is_answered_by_another_way_not_by_none() {
    let mut r = rig("unattended-seen-failure", &[("app.py", "print('hi')\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":RULES})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);
    let raw = |r: &mut Rig, report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));
    let n = r.open_experiment("R1");
    r.open_verify("R1", "Does app.py print the agreed format?");
    r.write("app.py", "broken\n");
    r.write("evidence/C2.md", "the format broke\n");
    ok(r.model("gil_close", json!({"report":format!("execution: ran app.py\nresult: the output broke\nplan_document: {PLAN_DOCUMENT}\nevidence_files: evidence/C2.md\n")})), "close verify");
    let analysis = everything(&ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis"));
    // A check is run the way the grader runs it: VF2 timed repeated calls on the same graphs
    // (154 102x against the grader's 446x), and another trial passed its in-process import while the
    // grader's fresh worker failed every test (2026-12-01, B5).
    assert!(analysis.contains("캐시") || analysis.contains("cache"), "{analysis}");
    ok(r.model("gil_close", json!({"report":analysis_report(true)})), "close analysis");
    ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
    let failed = format!("step:C{n}/S5");
    ok(r.model("gil_close", json!({"report":{"verdict":"failure","lesson":"this method breaks the output","changed":"app.py",
        "next_direction.action":"revisit","next_direction.target_node_ref":format!("step:C{n}/S1"),"next_direction.reason":"another method"}})), "a failure, then a step revisit");
    let root = r.root.clone();
    ok(revisit(&mut r.c, &root), "back to the Define");
    // The next method succeeds on something weaker than the item: R1 stays unsolved.
    ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "another hypothesis");
    ok(r.model("gil_close", json!({"report":"hypothesis: 작은 입력에서 본다\nrationale: 빠르다\nguardrail: 외부 데이터를 쓰지 않는다\n"})), "close hypothesis");
    ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
    r.write("evidence/C2b.md", "small input passes\n");
    ok(r.model("gil_close", json!({"report":format!("execution: ran app.py on one input\nresult: it passed\nplan_document: {PLAN_DOCUMENT}\nevidence_files: evidence/C2b.md\n")})), "close verify");
    ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    ok(raw(&mut r, json!({"hypothesis_fit":"yes","problem_solved":"true","success_condition_met":"true","unverified":"none",
        "against_item":"weaker: one small input, not the item's own inputs","guardrail_triggered":"no","interpretation":"작은 입력은 된다"})), "a narrower success");
    let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
    ok(r.model("gil_close", json!({"report":outcome_report(false)})), "close outcome");
    ok(r.model("gil_close", json!({"report":cycle_report(n, &outcome, None)})), "close experiment");

    ok(r.model("gil_open", json!({"kind":"interview"})), "a later Interview");
    ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question");
    ok(r.model("gil_close", json!({"report":QUESTION})), "close question");
    let opened = everything(&ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation"));
    // The failure is listed where it was seen, and what it asks for is another way to meet the item.
    assert!(opened.contains(&failed), "{opened}");
    assert!(opened.contains("다른 방법") || opened.contains("different way to meet"), "{opened}");
    assert!(opened.contains("캐시") || opened.contains("cache"), "the whole check runs the way the grader does: {opened}");
    let none = everything(&refused(raw(&mut r, json!({"interpretation":"닫자","unresolved":"R1","outside_record":"none",
        "untried":"none — the hidden grader is out of reach","whole_check":format!("cycle:C{n} ran app.py on the final files")})), "none after a seen failure"));
    assert!(none.contains("R1") && none.contains(&failed), "{none}");
    ok(raw(&mut r, json!({"interpretation":"다른 방법으로 간다","unresolved":"R1","outside_record":"none",
        "untried":"R1: a different way to produce the format"})), "another way to meet R1");
}

/// Every Experiment is asked where its next question comes from and what it gave up, and a check
/// that leaves the same thing unshown is asked what it added. A KS trial closed 44 Experiments as
/// successes on inputs it made just past its own last cutoff (40 → 176) while cutting its time steps
/// 8192 → 512 to stay under the limit, wrote the same "not the hidden grader" against every one, and
/// never asked what the solver is handed when the grader runs it; the grader read 0.155 against 1e-7
/// (2026-12-06). A VF2 trial delivered a build left in a temp directory and ran at 0.9x.
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn every_experiment_is_asked_where_its_next_question_comes_from_and_what_it_gave_up() {
    let mut r = rig("unattended-direction", &[("data/in.txt", "input\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);
    let raw = |r: &mut Rig, report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));
    let mut made_failure = String::new();
    let mut last = 0;
    // Twice over: none of this is said once and then dropped.
    for round in 0..2 {
        let n = r.open_experiment("R1");
        let define = everything(&ok(r.model("gil_open", json!({"kind":"define","contract":CONTRACT})), "define"));
        assert!(define.contains("방법 자신의 꼴") || define.contains("method's own forms"), "round {round}: an input the work makes itself: {define}");
        ok(r.model("gil_close", json!({"report":{"problem":"입력 파일이 있는가?","success_condition":"data/in.txt 를 읽을 수 있다"}})), "close define");
        ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "hypothesis");
        ok(r.model("gil_close", json!({"report":{"hypothesis":"읽으면 된다","change":"none","rationale":"파일이 있다","guardrail":"다른 파일은 두지 않는다"}})), "close hypothesis");
        ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
        r.write(&format!("evidence/D{round}.md"), "있다\n");
        ok(raw(&mut r, json!({"execution":"봤다","result":"있다","command":"cat data/in.txt","observed":"input","plan_document":PLAN_DOCUMENT,"evidence_files":format!("evidence/D{round}.md")})), "close verify");
        if round == 0 {
            // A failure on an input the work made for itself, then another Hypothesis in the same Cycle.
            ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
            ok(raw(&mut r, json!({"hypothesis_fit":"no","problem_solved":"false","success_condition_met":"false","unverified":"none",
                "against_item":"weaker: an input made here just past the method's limit","guardrail_triggered":"no","interpretation":"자작 입력에서 실패했다"})), "a failure on a made input");
            ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
            made_failure = format!("step:C{n}/S5");
            ok(raw(&mut r, json!({"verdict":"failure","lesson":"자작 입력에서 멈춘다","changed":"none","next_from":"none: only the made input asks for it","gave_up":"none",
                "next_direction.action":"revisit","next_direction.target_node_ref":format!("step:C{n}/S1"),"next_direction.reason":"another method"})), "a failure, then a step revisit");
            let root = r.root.clone();
            ok(revisit(&mut r.c, &root), "back to the Define");
            ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "another hypothesis");
            ok(r.model("gil_close", json!({"report":{"hypothesis":"다시 읽는다","change":"none","rationale":"파일이 있다","guardrail":"다른 파일은 두지 않는다"}})), "close hypothesis");
            ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
            r.write("evidence/D0b.md", "있다\n");
            ok(raw(&mut r, json!({"execution":"봤다","result":"있다","command":"cat data/in.txt","observed":"input","plan_document":PLAN_DOCUMENT,"evidence_files":"evidence/D0b.md"})), "close verify");
        }
        let analysis = everything(&ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis"));
        assert!(analysis.contains("무엇을 더했는지") || analysis.contains("what this check added"), "round {round}: {analysis}");
        ok(raw(&mut r, json!({"hypothesis_fit":"yes","problem_solved":"true","success_condition_met":"true","unverified":"none",
            "against_item":"weaker: a stand-in made here, not the request's own input","guardrail_triggered":"no","interpretation":"대체 입력에서는 된다"})), "a weaker success");
        let opened = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
        let said = everything(&opened);
        assert!(said.contains("next_from") && said.contains("gave_up"), "round {round}: {said}");
        // Its own words, not a box to tick: the sentence of the request the next question serves.
        assert!(said.contains("요청의 문장") || said.contains("sentence of the request"), "round {round}: {said}");
        let outcome = step_ref(&opened, "outcome");
        ok(raw(&mut r, json!({"verdict":"success","lesson":"대체 입력에서 통과했다","next_from":"the test this Experiment just ran",
            "gave_up":"none","next_direction.action":"close_cycle","next_direction.reason":"판정을 마쳤다"})), "an Outcome that says where the next question comes from");
        ok(r.model("gil_close", json!({"report":cycle_report(n, &outcome, None)})), "close experiment");
        last = n;
    }
    ok(r.model("gil_open", json!({"kind":"interview"})), "a later Interview");
    ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question");
    ok(r.model("gil_close", json!({"report":QUESTION})), "close question");
    let opened = everything(&ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation"));
    // Before another stand-in: what the delivered work is handed when it really runs.
    assert!(opened.contains("건네받는지") || opened.contains("handed when it really runs"), "{opened}");
    // The whole check runs from the delivered folder alone, with room under the request's limits.
    assert!(opened.contains("전달되는 폴더만으로") || opened.contains("delivered folder alone"), "{opened}");
    assert!(opened.contains("여유") || opened.contains("room to spare"), "{opened}");
    // The failure on a made input is listed as such, apart from one on the item's own observation.
    assert!((opened.contains("일이 만든 입력에서 실패를 봤다") || opened.contains("on an input the work made")) && opened.contains(&made_failure), "{opened}");
    assert!(!opened.contains("항목 자신의 관측에서 실패를 봤다:") && !opened.contains("seen on the item's own observation:"), "{opened}");
    // What each Experiment said its next question was for is read together here.
    assert!(opened.contains("the test this Experiment just ran") && (opened.contains("접근을 바꾸는") || opened.contains("change of approach")), "{opened}");
    // Whether the request asks for that input is the model's to judge: none is taken with its reason.
    ok(raw(&mut r, json!({"interpretation":"요청은 그 입력을 묻지 않는다","unresolved":"R1","outside_record":"none",
        "untried":"none — the request does not ask for the input that failed","whole_check":format!("cycle:C{last} read data/in.txt on the final files")})), "none after a failure on a made input");
}

/// A refusal at the wire speaks the project's language: an English session heard the no-image
/// refusal in Korean, the Core's default, because the check ran before the language was read. A
/// Cycle ref sent to gil_evidence_read is told where the Verify's own ref is: one trial sent Cycle
/// refs four times (2026-12-01, B4).
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
fn a_wire_refusal_speaks_the_projects_language_and_points_from_a_cycle_to_its_verify() {
    let mut r = rig("unattended-wire-locale", &[("data/in.txt", "input\n")], json!({"start_kind":"tracked_scope","locale":"en"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    let root = r.root.clone();
    let said = r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":root,
        "report":{"execution":"ran"},"expected_owner":{"kind":"step","ref":"step:C2/S3"}}})).to_string();
    let hangul = said.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c));
    assert!(said.contains("keeps no images") && !hangul, "{said}");
    let said = r.c.request("tools/call", json!({"name":"gil_evidence_read","arguments":{"project_root":root,
        "owner":{"kind":"step","ref":"cycle:C2"},"path":"evidence/C.md"}})).to_string();
    assert!(said.contains("is a Cycle") && said.contains("gil_report_read"), "{said}");
}

/// With every item solved, a later Interview whose whole check is out of date was stuck: it could
/// not close without a current whole check, and no Experiment opens while it is open (a trial
/// stopped there with 23 minutes left, 2026-11-30). It says in untried what must still run; then it
/// does not close the Chain, needs no whole check yet, and what it named becomes a new item.
#[cfg(all(feature = "tracking-policy", unix))]
#[test]
#[cfg_attr(feature = "world-cycles", ignore = "an Interview-first Chain: a build with the world Cycles begins every new project with a Survey")]
fn a_closing_interview_with_an_old_whole_check_goes_on_to_run_it_again() {
    let mut r = rig("unattended-stale-whole", &[("data/in.txt", "input\n")], json!({"start_kind":"tracked_scope"}));
    ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
    interview(&mut r, &["R1"]);
    let raw = |r: &mut Rig, report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));
    let experiment = |r: &mut Rig, evidence: &str| {
        let n = r.open_experiment("R1");
        r.open_verify("R1", "입력 파일이 있는가?");
        r.write(evidence, "있다\n");
        ok(r.model("gil_close", json!({"report":{"execution":"봤다","result":"있다","command":"cat data/in.txt","observed":"input","plan_document":PLAN_DOCUMENT,"evidence_files":evidence}})), "close verify");
        ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
        ok(r.model("gil_close", json!({"report":analysis_report(false)})), "close analysis");
        let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
        ok(r.model("gil_close", json!({"report":outcome_report(false)})), "close outcome");
        ok(r.model("gil_close", json!({"report":cycle_report(n, &outcome, None)})), "close experiment");
        n
    };
    let whole = experiment(&mut r, "evidence/whole.md");
    // A later Experiment adds files after the whole check: that check is no longer of these files.
    experiment(&mut r, "evidence/more.md");

    ok(r.model("gil_open", json!({"kind":"interview"})), "a later Interview with nothing unsolved");
    let question = step_ref(&ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question"), "question");
    ok(r.model("gil_close", json!({"report":QUESTION})), "close question");
    let opened = ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation");
    let interpretation = step_ref(&opened, "interpretation");
    let old = json!({"interpretation":"다 풀렸다","unresolved":"없음","outside_record":"none",
        "whole_check":format!("cycle:C{whole} ran cat data/in.txt — printed input")});
    let stale = everything(&refused(raw(&mut r, old.clone()), "a whole check of files that changed since"));
    assert!(stale.contains("untried"), "the refusal names the way on: {stale}");
    // The way on: name what must still run. The Interview then does not close the Chain.
    let mut going_on = old.clone();
    going_on["untried"] = json!("W1: run the whole check again on the final files");
    going_on.as_object_mut().unwrap().remove("whole_check");
    ok(raw(&mut r, going_on), "an Interview that goes on to run the whole check again");
    ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis");
    let basis = vec![question, interpretation];
    let early = everything(&refused(r.model("gil_plan_propose", json!({"draft":draft(&["R1"], &basis, &[("chain_verdict", "success")])})), "a success close while something is named to run"));
    assert!(early.contains("untried"), "{early}");
    ok(r.model("gil_plan_propose", json!({"draft":draft(&["R1", "W1"], &basis, &[])})), "what it named as a new item");
}

/// Same feature combination as the tracked, world-first lab. Exercise Self across a real
/// process boundary, including an atomic refusal while Verify evidence is still pending.
#[cfg(all(feature = "self-model", feature = "tracking-policy", feature = "world-cycles", unix))]
#[test]
fn world_first_self_carries_a_provisional_rule_and_verified_knowledge() {
    let mut r = rig("self-world-first", &[("data.txt", "x\ny\n")],
        json!({"start_kind":"tracked_scope", "locale":"en"}));
    ok(r.model("gil_start_prepare", json!({"rules":".env\n"})), "prepare");
    let waits = pending(&mut r);
    ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "fixture start");
    ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question");
    let report = json!({"question":"What is known?", "choices":"free text", "response":"No additional context."});
    let bad = refused(r.model("gil_close", json!({"report":report,"self":"manage: {confirm: [], confirm: []}"})), "duplicate key");
    let problem = structured(&bad)["problem"].as_str().unwrap();
    assert!(problem.contains("gil_context") && !problem.contains("gil help close"), "{problem}");
    ok(r.model("gil_close", json!({"report":report})), "same question");
    ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation");
    ok(r.model("gil_close", json!({"report":{
        "told_given":"none","real_input":"data.txt","judged_by":"none","reference":"none",
        "look_first":"data.txt","keep_out":"none","deadline":"none","user_unknown":"file contents"
    }})), "interpretation");
    let opened = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
    let owner = said(&opened).split_whitespace().find(|part| part.starts_with("step:")).unwrap().to_owned();
    ok(r.model("gil_close", json!({"report":{
        "verdict":"success","lesson":"Check the input before assuming a row count.",
        "next_direction.action":"close_cycle","next_direction.reason":"Survey complete"
    },"self":"new: [{kind: memory, form: rule, text: 'Check the input row count.', source: {reflected_in: this}}]"})), "short rule");
    ok(r.model("gil_close", json!({"report":{
        "verdict":"success","outcome_ref":owner,"handoff_summary":"Inspect data.txt",
        "next_direction.action":"open_child","next_direction.reason":"Check input"
    }})), "survey");
    ok(r.model("gil_open", json!({"kind":"explore"})), "explore");
    let opened = ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
    assert!(said(&opened).contains("Knowledge"), "{opened}");
    r.write("evidence/count.txt", "data.txt contains two rows\n");
    let mut args = json!({"report":{
        "execution":"counted input lines","result":"two rows","command":"wc -l data.txt",
        "observed":"2 rows","evidence_files":"evidence/count.txt"
    },"self":"new: [{kind: knowledge, text: 'two rows', source: {path: evidence/count.txt, at: L99}}]"});
    refused(r.model("gil_close", args.clone()), "bad citation");
    assert!(!r.context().contains("knowledge:K1"));
    args["self"] = json!("new: [{kind: knowledge, text: 'two rows', source: {path: evidence/count.txt, at: L1}}]");
    ok(r.model("gil_close", args), "same Verify");
    let (exit, noise) = std::mem::replace(&mut r.c, Client::serve_with_env(&r.settings, UNATTENDED)).eof();
    assert!(exit.success() && noise.is_empty());
    let context = r.context();
    assert!(context.contains("knowledge:K1") && context.contains("evidence/count.txt L1")
        && context.contains("memory:M1 rule"), "{context}");
    let analysis = ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    assert!(said(&analysis).contains("evidence/count.txt L1") && said(&analysis).contains("two rows"), "lost knowledge at analysis");
    assert!(said(&analysis).contains("Compare the observation"), "{analysis}");
}

#[cfg(all(feature = "tracking-policy", unix, not(feature = "world-cycles")))]
#[test]
fn unknown_with_unachieved_will_can_close_without_rewriting_analysis() {
    for at_analysis in [true, false] {
        let mut r = rig("unachieved-unknown", &[("app.py", "print('first')\n")], json!({"start_kind":"tracked_scope"}));
        ok(r.model("gil_start_prepare", json!({"rules":"node_modules/\n"})), "prepare");
        let waits = pending(&mut r);
        ok(decide(&mut r, "start", &waits[0]["digest"], "approve"), "runner approves the start");
        interview(&mut r, &["R1"]);
        let raw = |r: &mut Rig, report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));
        let verify = |r: &mut Rig, n: u32, app: &str| {
            r.open_verify("R1", "합의한 형식으로 출력하는가?");
            r.write("app.py", app);
            r.write(&format!("evidence/C{n}.md"), "관측\n");
            ok(r.model("gil_close", json!({"report":format!("execution: 관측했다\nresult: 남겼다\nplan_document: {PLAN_DOCUMENT}\nevidence_files: evidence/C{n}.md\n")})), "close verify");
            ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
        };

        // C2: the deciding observation could not be made.
        let c2 = r.open_experiment("R1");
        verify(&mut r, c2, "print('second')\n");

        let active = |r: &mut Rig| {
            let context = everything(&ok(r.model("gil_context", json!({})), "context"));
            let id = context.split("will:W").skip(1)
                .filter_map(|s| s.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u64>().ok())
                .max().expect("active will");
            format!("will:W{id}")
        };
        let mut analysis = json!({"report":{"hypothesis_fit":"unknown","problem_solved":"unknown",
            "success_condition_met":"unknown","unverified":"no timing reference",
            "against_item":"missing the timing check","guardrail_triggered":"none","interpretation":"no reference"}});
        if at_analysis { analysis["unachieved_will"] = json!(active(&mut r)); }
        ok(r.model("gil_close", analysis), "unknown analysis");
        let outcome = step_ref(&ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome"), "outcome");
        let mut end = json!({"report":{"verdict":"failure","lesson":"reference missing",
            "next_direction.action":"close_cycle","next_direction.reason":"unfinished action"}});
        if !at_analysis { end["unachieved_will"] = json!(active(&mut r)); }
        refused(r.model("gil_close", end.clone()), "changed remains mandatory");
        end["report"]["changed"] = json!("app.py");
        let mut wrong = end.clone();
        wrong["report"]["verdict"] = json!("inconclusive");
        refused(r.model("gil_close", wrong), "unachieved cannot hand on");
        ok(r.model("gil_close", end), "unachieved closes failure");
        ok(raw(&mut r, json!({"verdict":"failure","outcome_ref":outcome,"handoff_summary":"missing reference",
            "analysis":"not measured","reflection":"get the reference first","next_direction.action":"revisit",
            "next_direction.target_cycle_ref":"cycle:C1","next_direction.reason":"restore"})), "failure cycle");
    }
}
