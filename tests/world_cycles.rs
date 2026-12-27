//! World-first order over the real `gil mcp --serve` process (`world-cycles` add-on).
//!
//! What this file fixes:
//!
//! - every new project begins with a Survey (user decision 2026-12-14): a start without `begin_with`
//!   opens one, a caller still naming `begin_with: survey` is accepted, and an Interview start or
//!   any other value is refused and creates nothing;
//! - a Chain opens with a Survey; its Interpretation takes what the user said about the world
//!   (told_given · look_first · keep_out · user_unknown) and it closes without any approval;
//! - no Interview opens before an Explore has closed;
//! - an Explore's Verify may change its declared evidence only: another changed file refuses the
//!   close and names the path, and nothing is put back;
//! - an Explore's Analysis takes the six reading fields, and after it closes the Interview opens
//!   and a plan with requirements is approved and an Experiment runs as before.
//!
//! - the first plan's Interpretation names what must be running where the work is called and
//!   what the work measures on its real input; that line is shown again at every check, and a
//!   check that started or replaced something is not `same` under a plan that said none;
//! - an item's first Hypothesis names ways of another kind and what would move the work to
//!   them, and after a failure the next Hypothesis is shown those words, not a general sentence;
//! - an Analysis writes the spread of a measure and what a check made here said of a known-right
//!   answer; a check that was not checked judges nothing.
//!
//! Scope of the evidence: synthetic tool-path checks. Nothing here shows that a model follows the
//! receipts, asks good questions or looks at the right things.
#![cfg(all(
    feature = "world-cycles",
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
use support::*;

const UNATTENDED: &[(&str, &str)] = &[("GIL_MCP_DISPLAY", "headless"), ("GIL_MCP_APPROVAL", "unattended")];

fn rig(label: &str, seed: &[(&str, &str)]) -> Rig {
    rig_with(label, seed, None)
}
fn rig_with(label: &str, seed: &[(&str, &str)], begin_with: Option<&str>) -> Rig {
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
    let mut start = direct_start();
    if let Some(chosen) = begin_with { start["begin_with"] = json!(chosen); }
    ok(r.model("gil_start", start), "start");
    r
}
fn everything(frame: &Value) -> String { frame["result"]["content"].to_string() }
fn close_cycle(r: &mut Rig, kind: &str, n: u32) -> Value {
    let o = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
    let outcome_ref = step_ref(&o, "outcome");
    assert!(said(&o).contains(r#""next_direction.action": "close_cycle""#), "{o}");
    assert!(!everything(&o).contains("Experiment Outcome"), "{o}");
    let boundary = ok(r.model("gil_close", json!({"report":"verdict: success\nlesson: 더 볼 것이 없다\nnext_direction.action: close_cycle\nnext_direction.reason: 다음 Cycle 로 넘긴다\n"})), "close outcome");
    assert!(said(&boundary).contains("open_child"), "{boundary}");
    assert!(!everything(&boundary).contains("analysis · reflection"), "{boundary}");
    let closed = ok(r.model("gil_close", json!({"report":format!("verdict: success\noutcome_ref: {outcome_ref}\nhandoff_summary: 세계에 대해 알게 된 것을 넘긴다\nnext_direction.action: open_child\nnext_direction.reason: 다음 Cycle 을 연다\n")})), "close cycle");
    assert!(said(&closed).contains(&format!("cycle:C{n} · {kind} · success")), "{closed}");
    closed
}

#[test]
fn no_background_and_a_refused_outcome_still_lead_to_explore() {
    let mut r = rig("survey-no-background", &[("data/in.txt", "input\n")]);
    ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "question");
    ok(r.model("gil_close", json!({"report":"question: 자료에 대해 아는 것이 있나요?\nchoices: 자유 응답\nresponse: 추가 정보는 없습니다.\n"})), "answer");
    ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "interpretation");
    let noted = "told_given: none\nreal_input: data/in.txt\njudged_by: none\nreference: none\nlook_first: data/in.txt\nkeep_out: none\ndeadline: none\nuser_unknown: 파일 내용\n";
    ok(r.model("gil_close", json!({"report":noted})), "interpretation");
    let o = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
    let owner = step_ref(&o, "outcome");
    let mut close = |report: Value| r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":report}}));
    let bad = close(json!({"verdict":"success","lesson":"직접 확인한다","next_direction":{"action":"close_cycle","reason":"응답을 받았다"}}));
    let error = bad["error"]["message"].as_str().unwrap();
    assert!(error.contains("next_direction.action") && error.contains("next_direction.reason"), "{error}");
    ok(close(json!({"verdict":"success","lesson":"직접 확인한다","next_direction.action":"close_cycle","next_direction.reason":"응답을 받았다"})), "corrected outcome");
    let closed = ok(close(json!({"verdict":"success","outcome_ref":owner,"handoff_summary":"자료를 직접 살펴본다","next_direction.action":"open_child","next_direction.reason":"추가 정보 없음"})), "survey");
    assert!(said(&closed).contains("gil_open(kind: explore)"), "{closed}");
    ok(r.model("gil_open", json!({"kind":"explore"})), "explore");
    ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
}

#[test]
fn a_chain_reads_the_world_before_it_defines_the_problem() {
    walk_world(false);
}

#[test]
fn tied_observations_do_not_identify_the_mechanism() {
    walk_world(true);
}

fn walk_world(ask_cause: bool) {
    let mut r = rig(if ask_cause { "world-tie" } else { "world-first" }, &[("data/dates.csv", "id,date\n1,2026-01-02\n2,02/01/2026\n")]);
    // The Chain opened with a Survey, and the next call says so.
    let context = r.context();
    assert!(context.contains("cycle:C1") && context.contains("survey"), "{context}");
    assert!(context.contains("새 서베이") || context.contains("New Survey"), "{context}");

    // ── Survey: question → interpretation → outcome, no Synthesis and no approval.
    let q = ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "survey question");
    assert!(everything(&q).contains("세계가 무엇인지") || everything(&q).contains("what the world is"), "{q}");
    ok(r.model("gil_close", json!({"report":"question: 준비된 자료와 코드에 대해 아는 것을 알려 주세요\nchoices: 자유 응답\nresponse: data/dates.csv 에 날짜가 두 형식으로 섞여 있어요. 그 파일부터 보세요.\n"})), "close question");
    let noting = ok(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "survey interpretation");
    assert!(everything(&noting).contains("told_given"), "{noting}");
    // The Interview's plan-drawing fields are not asked of a Survey.
    assert!(!everything(&noting).contains("major_problems"), "{noting}");
    let bare = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"interpretation":"들었다"}}})), "a Survey Interpretation without what was told");
    assert!(everything(&bare).contains("told_given") && everything(&bare).contains("look_first"), "{bare}");
    assert!(everything(&bare).contains("real_input") && everything(&bare).contains("judged_by") && everything(&bare).contains("reference"), "{bare}");
    assert!(everything(&bare).contains("deadline"), "{bare}");
    let noted = "told_given: data/dates.csv 에 날짜가 두 형식으로 섞여 있다\nreal_input: 같은 형식의 더 큰 파일\njudged_by: none\nreference: none\nlook_first: data/dates.csv\nkeep_out: none\ndeadline: none\nuser_unknown: none\n";
    // A Survey defines nothing: the Interview's fields are refused by name.
    let defined = refused(r.model("gil_close", json!({"report":format!("{noted}major_problems: M1: 날짜를 맞춘다 — judged by 변환 결과\n")})), "a Survey that lays the work out");
    assert!(everything(&defined).contains("major_problems") && everything(&defined).contains("Interview"), "{defined}");
    ok(r.model("gil_close", json!({"report":noted})), "close survey interpretation");
    assert!(refused(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "a Survey has no Synthesis")["result"].is_object());
    let closed = close_cycle(&mut r, "survey", 1);
    assert!(everything(&closed).contains("explore"), "the receipt names the Explore as next: {closed}");

    // The list of next actions must agree with the world-first gate below.
    let receipt = said(&closed);
    for kind in ["interview", "experiment"] {
        assert!(!receipt.lines().any(|line| line.split_whitespace().next() == Some(kind)), "{receipt}");
    }

    // ── No Interview and no Experiment before an Explore has closed.
    let early = refused(r.model("gil_open", json!({"kind":"interview"})), "an Interview before any Explore");
    assert!(everything(&early).contains("explore"), "{early}");

    // ── Explore: verify → analysis → outcome.
    let opened = ok(r.model("gil_open", json!({"kind":"explore"})), "open explore");
    assert_eq!(cycle_number(&opened), 2);
    let v = ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "explore verify");
    assert!(!said(&v).contains("check_checked"), "{v}");
    let verify = step_ref(&v, "verify");
    assert!(everything(&v).contains("evidence"), "{v}");
    // Only evidence changes: a changed project file refuses the close and names the path.
    r.write("evidence/C2-look.md", "두 형식: ISO 1건, 일/월/년 1건\n");
    r.write("data/dates.csv", "id,date\n1,2026-01-02\n");
    let report = "execution: data/dates.csv 를 읽고 형식을 셌다\nresult: 두 형식이 섞여 있다\ncommand: cat data/dates.csv\nobserved: 2026-01-02 와 02/01/2026\nevidence_files: evidence/C2-look.md\n";
    let touched = refused(r.c.call("gil_close", verify_args(&r.root, &verify, report)), "an Explore that changed the world");
    assert!(everything(&touched).contains("data/dates.csv"), "{touched}");
    let mut disguised = verify_args(&r.root, &verify, report);
    disguised["report"] = json!({"execution":"read input","result":"two dates","observed":"two dates",
        "command":"cat data/dates.csv","evidence_files":["evidence/C2-look.md","data/dates.csv"]});
    let protected = refused(r.c.call("gil_close", disguised), "declaring an input as evidence cannot authorize overwrite");
    assert!(everything(&protected).contains("data/dates.csv") && everything(&protected).contains("Explore"), "{protected}");
    assert_eq!(fs::read_to_string(r.root.join("data/dates.csv")).unwrap(), "id,date\n1,2026-01-02\n", "nothing is put back");
    r.write("data/dates.csv", "id,date\n1,2026-01-02\n2,02/01/2026\n");
    ok(r.c.call("gil_close", verify_args(&r.root, &verify, report)), "close explore verify");
    let reading = ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "explore analysis");
    assert!(everything(&reading).contains("input_kinds") && everything(&reading).contains("told_vs_seen"), "{reading}");
    // The Experiment's answers are not asked of an Explore.
    assert!(!everything(&reading).contains("problem_solved"), "{reading}");
    assert!(everything(&reading).contains("이미 본 입력으로 새 가설") && everything(&reading).contains("cannot_be_seen"), "{reading}");
    let bare = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"given":"data/dates.csv"}}})), "a reading without its fields");
    assert!(everything(&bare).contains("input_kinds"), "{bare}");
    assert!(everything(&bare).contains("not_seen") && everything(&bare).contains("measure") && everything(&bare).contains("cannot_be_seen"), "{bare}");
    assert!(everything(&bare).contains("before_judged"), "{bare}");
    assert!(everything(&bare).contains("unseen input kind") && everything(&bare).contains("in Experiment"), "{bare}");
    let read_with = |not_seen: &str, by_answer: &str, empty: &str| format!("given: data/dates.csv 한 파일\nran: cat 으로 두 행을 읽었다 (evidence/C2-look.md)\nreference: none named\nonly_at_run_time: 채점 때 시험이 변환기를 직접 부른다. 그 밖에 떠 있는 것은 없다\nbefore_judged: 시험은 재기 전에 변환기 객체를 먼저 만든다\nhow_much: not said\ninput_kinds: ISO 형식 — seen in evidence/C2-look.md; 일/월/년 형식 — seen in evidence/C2-look.md; 빈 값 — {empty}\nby_answer: {by_answer}\nmeasure: none\nnot_seen: {not_seen}\ncannot_be_seen: none\ntold_vs_seen: 두 형식이 섞여 있다는 말은 확인됐다\nunanswered: 어느 형식으로 맞출지\n");
    let read = |not_seen: &str| read_with(not_seen, "none: 값을 돌려준다", "seen in evidence/C2-look.md").replace("measure: none", "measure: EARLY_PATTERN sample only, violations concentrated in ISO; zero rejections in sample evidence/C2-look.md");
    let mut missing = Vec::new();
    if !said(&v).contains("look_first = data/dates.csv") { missing.push("survey to verify"); }
    let next = ok(r.model("gil_close", json!({"report":read("none; 빈 값 — 다음 Verify 에서 빈 값 행을 만들어 읽는다")})), "close explore analysis with a kind left");
    assert!(said(&next).contains("열 수 있는 것: verify") && !next.to_string().contains("verify, outcome"), "{next}");
    // A kind that was not seen and can be seen here keeps the Outcome shut; another Verify opens.
    let shut = refused(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "an Explore's Outcome with a kind left unseen");
    assert!(everything(&shut).contains("빈 값") && everything(&shut).contains("verify"), "{shut}");
    let v = ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "second explore verify");
    let verify = step_ref(&v, "verify");
    r.write("evidence/C2-empty.md", "빈 값 행을 만들어 읽었다: 형식 없음으로 분류된다\n");
    ok(r.c.call("gil_close", verify_args(&r.root, &verify, "execution: 프로젝트 밖에서 빈 값 행을 만들어 읽었다\nresult: 형식 없음으로 분류된다\ncommand: printf\nobserved: 빈 값 1건\nevidence_files: evidence/C2-empty.md\n")), "close second explore verify");
    ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "second explore analysis");
    assert!(everything(&bare).contains("by_answer"), "{bare}");
    // A line that still says "not seen" keeps the Outcome shut even when not_seen says none.
    let next = ok(r.model("gil_close", json!({"report":read_with("none", "변환됨 — seen in evidence/C2-look.md; 변환 안 됨 — not seen", "seen in evidence/C2-empty.md").replace("cannot_be_seen: none", "cannot_be_seen: 숨은 기준 — 제공되지 않음")})), "close explore analysis with an answer left");
    assert!(said(&next).contains("열 수 있는 것: verify") && !next.to_string().contains("verify, outcome"), "{next}");
    let shut = refused(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "an Explore's Outcome with an answer left unseen");
    assert!(everything(&shut).contains("변환 안 됨"), "{shut}");
    let v = ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "third explore verify");
    let verify = step_ref(&v, "verify");
    r.write("evidence/C2-answers.md", "변환 안 되는 값도 만들어 읽었다\n");
    ok(r.c.call("gil_close", verify_args(&r.root, &verify, "execution: 변환 안 되는 값을 만들어 읽었다\nresult: 형식 없음으로 남는다\ncommand: printf\nobserved: 1건\nevidence_files: evidence/C2-answers.md\n")), "close third explore verify");
    ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "third explore analysis");
    let next = ok(r.model("gil_close", json!({"report":read_with("none", "변환됨 — seen in evidence/C2-look.md; 변환 안 됨 — seen in evidence/C2-answers.md", "seen in evidence/C2-empty.md")})), "close explore analysis with nothing left");
    assert!(said(&next).contains("  outcome ") && next.to_string().contains("verify, outcome"), "{next}");
    if !said(&next).contains("문제 정의") { missing.push("coverage"); }
    let closed = close_cycle(&mut r, "explore", 2);
    assert!(everything(&closed).contains("interview"), "the receipt names the Interview as next: {closed}");
    let blocked = refused(r.model("gil_open", json!({"kind":"experiment"})), "no approved plan");
    assert!(!everything(&blocked).is_empty());
    assert!(!said(&closed).lines().any(|line| line.split_whitespace().next() == Some("experiment")),
        "unapproved experiment offered");
    // The closing receipt says the three things the plan must keep: answers judged apart, the
    // work judged where it is called, and a one-answer question being a confirmation.
    assert!(everything(&closed).contains("따로 판정") && everything(&closed).contains("띄우지 않는") && everything(&closed).contains("확인"), "{closed}");

    // ── The Interview now opens, a plan with requirements is approved, and an Experiment runs.
    let opened = ok(r.model("gil_open", json!({"kind":"interview"})), "open interview");
    assert_eq!(cycle_number(&opened), 3);
    let context = r.context();
    for source in ["step:C2/S2", "step:C2/S4", "step:C2/S6"] {
        if !context.contains(&format!("{source} not_seen =")) { missing.push("analysis versions"); }
    }
    if !context.contains("gil_report_read") { missing.push("read source"); }
    if !context.contains("EARLY_PATTERN sample only, violations concentrated in ISO; zero rejections in sample") { missing.push("history"); }
    // What the two Cycles read is in front of the Interview.
    assert!(context.contains("일/월/년") && context.contains("data/dates.csv"), "{context}");

    let mut basis = Vec::new();
    for (kind, report) in [("question", QUESTION), ("interpretation", INTERPRETATION)] {
        let opened = ok(r.model("gil_open", json!({"kind":kind,"contract":CONTRACT})), kind);
        basis.push(step_ref(&opened, kind));
        if kind == "question" {
            // An answer is what the user said to this question: the Survey's reply, word for word,
            // does not close another Question unless the report says the user said it again.
            let copied = "question: 계획을 이대로 진행할까요\nchoices: 자유 응답\nresponse: data/dates.csv 에  날짜가 두 형식으로 섞여 있어요. 그 파일부터 보세요.\n";
            let shut = refused(r.model("gil_close", json!({"report":copied})), "a Question closed with an earlier answer");
            assert!(everything(&shut).contains("글자 그대로") && everything(&shut).contains("step:C1/S1") && everything(&shut).contains("said_again"), "{shut}");
        }
        if kind == "interpretation" {
            if !everything(&opened).contains("EARLY_PATTERN") { missing.push("interpretation"); }
            // The plan is drawn where the work will be judged: the receipt says so again here, and
            // the Interpretation names what must be running there and what the work measures itself.
            assert!(everything(&opened).contains("needs_running") && everything(&opened).contains("띄우지 않는") && everything(&opened).contains("대역을 또 만들기 전에"), "{opened}");
            let bare = refused(r.model("gil_close", json!({"report":report})), "a first plan without what must be running");
            assert!(everything(&bare).contains("needs_running"), "{bare}");
            let half = refused(r.model("gil_close", json!({"report":format!("{report}needs_running: none\n")})), "a first plan without its own check");
            assert!(everything(&half).contains("checks_itself"), "{half}");
            // Something exists only at run time, so a bare none is not an answer.
            let none = refused(r.model("gil_close", json!({"report":format!("{report}needs_running: none\nchecks_itself: none\n")})), "a bare none where something is met only at run time");
            assert!(everything(&none).contains("only_at_run_time"), "{none}");
            // The line is read again beside every later check: a sentence that means none is written as none.
            let loose = refused(r.model("gil_close", json!({"report":format!("{report}needs_running: 따로 띄울 것은 없다\nchecks_itself: 행 수를 센다\n")})), "a needs_running that neither says none nor lists");
            assert!(everything(&loose).contains("none 으로 시작"), "{loose}");
            ok(r.model("gil_close", json!({"report":format!("{report}edge_cases: |\n  [goal:M1] EDGE_A\n  [goal:M2] OTHER_RISK\nanti_goals: COMMON_BAD abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc abc END_OF_RISK\nhardest: [item:R1] HARD_A\nneeds_running: none\nchecks_itself: 변환하지 못한 행 수를 세어 0 이 아니면 그 행을 알린다\n")})), kind);
            continue;
        }
        ok(r.model("gil_close", json!({"report":report})), kind);
    }
    let opened = ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis");
    if !everything(&opened).contains("EDGE_A") { missing.push("synthesis"); }
    assert!(!everything(&opened).contains("Monitor 버튼") && !everything(&opened).contains("gil_await_user"), "{opened}");
    let hint = everything(&ok(r.model("gil_context", json!({})), "first Synthesis context"));
    assert!(hint.contains("첫 계획") && hint.contains("chain_verdict"), "{hint}");
    let synthesis = step_ref(&opened, "synthesis");
    ok(r.model("gil_plan_propose", json!({"draft":draft(&["R1"], &basis, &[])})), "propose after the world was read");
    let review = ok(r.model("gil_unattended_review", json!({})), "runner review");
    let waits = structured(&review)["pending"].as_array().unwrap().clone();
    assert_eq!(waits.len(), 1, "{waits:?}");
    ok(r.model("gil_unattended_decide", json!({"subject":"plan","digest":waits[0]["digest"],"decision":"approve"})), "runner approves the plan");
    let read = r.read();
    ok(r.model("gil_close", json!({"report":read["close_report"]})), "close synthesis");
    let outcome = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "open outcome");
    let outcome_ref = step_ref(&outcome, "outcome");
    ok(r.model("gil_close", json!({"report":format!("verdict: success\nlesson: 합의한 요구를 기록했다\nsynthesis_ref: {synthesis}\nnext_direction.action: close_cycle\nnext_direction.reason: 승인된 요구를 탐색한다\n")})), "close outcome");
    ok(r.model("gil_close", json!({"report":format!("verdict: success\noutcome_ref: {outcome_ref}\nhandoff_summary: 합성 요구를 승인받았다\nnext_direction.action: open_child\nnext_direction.reason: 다음 단계로 간다\n")})), "close interview cycle");

    // ── Experiments: what the work wrote is read again where it is used.
    let selection = r.context();
    if !selection.contains("END_OF_RISK") || !selection.contains("HARD_A") { missing.push("before selection"); }
    let c4 = r.open_experiment("R1");
    assert_eq!(c4, 4);
    let define = ok(r.model("gil_open", json!({"kind":"define","contract":CONTRACT})), "define");
    // Full history can still quote other items. Only the active handoff is scoped.
    for v in [said(&define).to_owned(), r.context()] {
        let notes = v.lines().filter(|line| line.contains("> step:")).collect::<Vec<_>>().join("\n");
        if !notes.contains("END_OF_RISK") || !notes.contains("EDGE_A") || !notes.contains("COMMON_BAD") || !notes.contains("HARD_A") || notes.contains("OTHER_RISK") {
            missing.push("define risks");
        }
    }
    // Naming every answer in each Define was a form that changed no measurement: it is gone.
    assert!(!everything(&define).contains("by_answer"), "{define}");
    // The same measurements decide a threshold, but cannot distinguish two mechanisms.
    let scores = [0_i32, 0];
    let evidence = format!("A={} B={}\n", scores[0], scores[1]);
    let (question, criterion) = if ask_cause {
        ("허용 날짜 형식을 인식한 원인은 A인가?", "지정한 파일의 관측으로 A만 식별된다")
    } else {
        ("허용 날짜 형식을 벗어난 수가 기준을 넘는가?", "지정한 파일의 관측에서 한 방법 이상 0건 초과")
    };
    let condition = format!("problem: {question}\nsuccess_condition: {criterion}\n");
    ok(r.model("gil_close", json!({"report":condition})), "close define");
    let method = "hypothesis: 합성 자료만으로 판정할 수 있다\nrationale: 자료가 제공됐다\nguardrail: 외부 데이터를 쓰지 않는다\nchange: evidence 파일만 쓴다\n";
    let h = ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "first hypothesis");
    if !everything(&h).contains("허용 날짜 형식을") || !everything(&h).contains("지정한 파일의 관측") { missing.push("hypothesis"); }
    // The first Hypothesis of an item is asked for the ways of another kind, and is shown what
    // the Explore saw happen before the judged part.
    assert!(everything(&h).contains("other_ways") && everything(&h).contains("switch_when") && everything(&h).contains("종류가 다른 길"), "{h}");
    assert!(everything(&h).contains("변환기 객체를 먼저 만든다") && everything(&h).contains("그 자리를 쓰는지"), "{h}");
    let bare = refused(r.model("gil_close", json!({"report":method})), "a first Hypothesis that names no other way");
    assert!(everything(&bare).contains("asks"), "{bare}");
    let none = refused(r.model("gil_close", json!({"report":format!("{method}asks: 형식이 섞여 있어 행마다 판정해야 한다\nother_ways: none\nswitch_when: 없음\n")})), "a bare none for other ways");
    assert!(everything(&none).contains("other_ways"), "{none}");
    // Something is met only at run time: the first Hypothesis says what the work measures on it then.
    assert!(everything(&h).contains("how_much") && everything(&h).contains("무엇에 따라 늘어나는지"), "{h}");
    assert!(everything(&h).contains("on_arrival") && everything(&h).contains("그 밖에 떠 있는 것은 없다") && everything(&h).contains("0 이 아니면 그 행을 알린다"), "{h}");
    let unmet = refused(r.model("gil_close", json!({"report":format!("{method}asks: 형식이 섞여 있어 행마다 판정해야 한다\nother_ways: 날짜 해석기로 해석한다\nswitch_when: 놓치는 형식이 나오면\n")})), "a first Hypothesis without on_arrival");
    assert!(everything(&unmet).contains("on_arrival") && everything(&unmet).contains("평가받는 전체"), "{unmet}");
    let ways = "on_arrival: 모든 행에서 변환하지 못한 행 수를 세어 0 이 아니면 그 행을 알린다. 허용 시간은 거의 쓰지 않는다\nasks: 형식이 섞여 있어 행마다 판정해야 한다\nother_ways: 정규식 대신 날짜 해석기로 행마다 해석한다 — 느리지만 형식을 덜 놓친다\nswitch_when: 정규식이 놓치는 형식이 하나라도 나오면 해석기로 옮긴다\n";
    ok(r.model("gil_close", json!({"report":format!("{method}{ways}")})), "close first hypothesis");
    let verify = |r: &mut Rig, n: u32| {
        let v = ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
        let verify = step_ref(&v, "verify");
        r.write(&format!("evidence/C{n}.md"), "벗어나는 값 1건\n");
        ok(r.c.call("gil_close", verify_args(&r.root, &verify, &format!("execution: 합성 자료를 관측했다\nresult: 관측했다\nplan_document: {PLAN_DOCUMENT}\nevidence_files: evidence/C{n}.md\n"))), "close verify");
    };
    let finish = |r: &mut Rig, n: u32, failed: bool, back: Option<&str>| {
        let o = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
        let outcome_ref = step_ref(&o, "outcome");
        assert!(everything(&o).contains("허용 날짜 형식을"), "Outcome lost Define");
        if !failed {
            refused(r.model("gil_close", json!({"report":format!("{}changed: evidence 파일만 썼다\n", outcome_report(true))})), "failure after true/true");
        }
        let changed = if failed { "changed: evidence 파일만 썼다\n" } else { "" };
        ok(r.model("gil_close", json!({"report":format!("{}{changed}", outcome_report(failed))})), "close outcome");
        ok(r.model("gil_close", json!({"report":cycle_report(n, &outcome_ref, back)})), "close experiment");
        outcome_ref
    };
    // A Verify that changes a file its Hypothesis did not name says so: the Core lists the file.
    {
        let v = ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "verify");
        assert!(said(&v).contains("check_checked") && said(&v).contains("기댓값") && said(&v).contains("spread"), "{v}");
        assert!(everything(&v).contains("changed_unplanned"), "{v}");
        let verify_ref = step_ref(&v, "verify");
        r.write("evidence/C4.md", &evidence);
        r.write("src/convert.txt", "모양 검사를 조였다\n");
        let report = format!("execution: 합성 자료를 관측했다\nresult: 관측했다\nplan_document: {PLAN_DOCUMENT}\nevidence_files: evidence/C4.md\n");
        let silent = refused(r.c.call("gil_close", verify_args(&r.root, &verify_ref, &report)), "a Verify that changed an unnamed file");
        assert!(everything(&silent).contains("바뀐 파일") && everything(&silent).contains("src/convert.txt") && !everything(&silent).contains("evidence/C4.md"), "{silent}");
        ok(r.c.call("gil_close", verify_args(&r.root, &verify_ref, &format!("{report}changed_unplanned: src/convert.txt 의 모양 검사를 조였다. 그 뒤 항목이 든 입력으로 돌린 확인은 없다\n"))), "close verify");
    }
    let opened = ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    if !said(&opened).contains("HARD_A") { missing.push("risk at analysis"); }
    if !everything(&opened).contains("허용 날짜 형식을") || !everything(&opened).contains("지정한 파일의 관측") { missing.push("analysis"); }

    assert!(everything(&opened).contains("항목이 든 입력으로 돌린 확인은 없다") && everything(&opened).contains("on_arrival"), "{opened}");
    #[cfg(feature = "self-model")]
    assert!(everything(&opened).contains("하나라도 나오면 해석기로 옮긴다"), "{opened}");
    // The plan's own line is set beside the check, with the three things a check says of itself.
    assert!(everything(&opened).contains("needs_running") && everything(&opened).contains("started_or_replaced"), "{opened}");
    assert!(everything(&opened).contains("spread") && everything(&opened).contains("check_checked") && everything(&opened).contains("넘나들면"), "{opened}");
    assert!(said(&opened).contains("모두 true를 쓸 수 없습니다") && said(&opened).contains("none 한 단어"), "{opened}");
    assert!(said(&opened).contains("known case") && said(&opened).contains("| none: <original check") && !said(&opened).contains("| not checked"), "{opened}");
    let bare = refused(r.model("gil_close", json!({"report":analysis_report(true)})), "an Analysis that says nothing of its check");
    assert!(everything(&bare).contains("started_or_replaced"), "{bare}");
    // none says the check is the request's own: it names a file the request came with.
    let claimed = refused(r.model("gil_close", json!({"report":format!("{}started_or_replaced: none\nspread: none\ncheck_checked: none: 요청 자신의 확인이다\ncheck_differs: none\n", analysis_report(true))})), "none over a check that names nothing of the request");
    assert!(everything(&claimed).contains("요청과 함께 온"), "{claimed}");
    let own = "spread: none\ncheck_checked: none: data/dates.csv 요청의 자료 그대로다\ncheck_differs: none\n";
    // The check is held against what the Explore read: the receipt shows those lines, and a check
    // that says how it differs is not the item's own observation.
    assert!(everything(&opened).contains("check_differs") && everything(&opened).contains("변환기 객체를 먼저 만든다") && everything(&opened).contains("not said"), "{opened}");
    assert!(everything(&opened).contains(question) && everything(&opened).contains(criterion));
    if ask_cause {
        assert_eq!(scores[0], scores[1]);
        assert!(missing.is_empty(), "{missing:?}");
        let report = format!("hypothesis_fit: unknown\nproblem_solved: unknown\nsuccess_condition_met: unknown\nunverified: 두 원인을 구분하는 입력\nguardrail_triggered: no\ninterpretation: 동률이라 원인을 구별할 수 없다\nagainst_item: 원인 미확인\nstarted_or_replaced: none\n{own}");
        ok(r.model("gil_close", json!({"report":report})), "unknown cause");
        ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
        for verdict in ["success", "failure"] {
            let report = format!("verdict: {verdict}\nchanged: evidence/C4.md\nlesson: 동률\nnext_direction.action: close_cycle\nnext_direction.reason: 후속 실험\n");
            refused(r.model("gil_close", json!({"report":report})), "unsupported verdict");
        }
        ok(r.model("gil_close", json!({"report":"verdict: inconclusive\nlesson: 두 설명의 예측이 갈리는 입력이 필요하다\nnext_direction.action: close_cycle\nnext_direction.reason: 후속 실험\n"})), "inconclusive cause");
        return;
    }
    assert!(!scores.iter().any(|&score| score > 0));
    let unsaid = refused(r.model("gil_close", json!({"report":format!("{}started_or_replaced: none\nspread: none\ncheck_checked: none: data/dates.csv 요청의 자료 그대로다\n", analysis_report(true))})), "an Analysis that does not say how its check differs");
    assert!(everything(&unsaid).contains("check_differs"), "{unsaid}");
    let other = refused(r.model("gil_close", json!({"report":format!("{}started_or_replaced: none\nspread: none\ncheck_checked: none: data/dates.csv 요청의 자료 그대로다\ncheck_differs: 변환기 객체를 만들지 않고 함수만 불렀다\n", analysis_report(true))})), "same over a check that differs");
    assert!(everything(&other).contains("항목 자신의 관측이 아닙니다"), "{other}");
    // The plan said nothing needs to be running: a check that started a server is not `same`.
    let served = refused(r.model("gil_close", json!({"report":format!("{}started_or_replaced: 시험용 서버를 띄웠다\n{own}", analysis_report(true))})), "same over a check that started a server");
    assert!(everything(&served).contains("띄운 것이 떠 있지 않고"), "{served}");
    // A check made here that was not put to a known-right answer judges nothing.
    let blind = refused(r.model("gil_close", json!({"report":format!("{}started_or_replaced: none\nspread: none\ncheck_checked: not checked\ncheck_differs: none\n", analysis_report(true))})), "a check that was not checked");
    assert!(everything(&blind).contains("답을 아는 것"), "{blind}");
    let weaker = analysis_report(true).replace("against_item: same", "against_item: 서버를 띄운 확인이라 더 약하다");
    ok(r.model("gil_close", json!({"report":format!("{weaker}started_or_replaced: 시험용 서버를 띄웠다\n{own}")})), "close analysis as weaker");
    let failed_at = finish(&mut r, c4, true, Some("cycle:C3"));
    let root = r.root.clone();
    ok(revisit(&mut r.c, &root), "the agent's revisit");
    let c5 = r.open_experiment("R1");
    ok(r.model("gil_open", json!({"kind":"define","contract":CONTRACT})), "define again");
    ok(r.model("gil_close", json!({"report":condition})), "close define again");
    let h = ok(r.model("gil_open", json!({"kind":"hypothesis","contract":CONTRACT})), "hypothesis");
    // After a failure the work is shown its own words: the other ways and what would move it.
    assert!(everything(&h).contains(&failed_at) && everything(&h).contains("날짜 해석기로 행마다 해석한다") && everything(&h).contains("하나라도 나오면 해석기로 옮긴다"), "{h}");
    assert!(everything(&h).contains("largest_left") && !everything(&h).contains("종류가 다른 길"), "{h}");
    let aimless = refused(r.model("gil_close", json!({"report":method})), "a Hypothesis after a failure that says nothing of what is left");
    assert!(everything(&aimless).contains("largest_left"), "{aimless}");
    assert!(everything(&h).contains("switch_answer") && everything(&h).contains("모든 행에서 변환하지 못한 행 수"), "{h}");
    let stays = refused(r.model("gil_close", json!({"report":format!("{method}largest_left: none: 실패는 측정이 아니었다\n")})), "a Hypothesis after a failure that does not answer its own switch_when");
    assert!(everything(&stays).contains("switch_answer") && everything(&stays).contains("came"), "{stays}");
    ok(r.model("gil_close", json!({"report":format!("{method}largest_left: none: 실패는 측정이 아니었다\nswitch_answer: not come: 정규식이 놓친 형식은 0건이다\n")})), "close hypothesis");
    verify(&mut r, c5);
    ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "analysis");
    // What was named unverified does not become none over the same Verify.
    let good = format!("{}started_or_replaced: none\n{own}", analysis_report(false).replace("hypothesis_fit: yes", "hypothesis_fit: no").replace("guardrail_triggered: no", "guardrail_triggered: 두 설명이 같은 값을 예측한다"));
    for (question, criterion, gap) in [
        ("yes", "no", "none"), ("no", "yes", "none"),
        ("unknown", "no", "missing"), ("no", "unknown", "missing"),
        ("unknown", "yes", "none"), ("yes", "unknown", "none"),
        ("unknown", "unknown", "none"),
    ] {
        let report = good.replace("problem_solved: yes", &format!("problem_solved: {question}"))
            .replace("success_condition_met: yes", &format!("success_condition_met: {criterion}"));
        refused(r.model("gil_close", json!({"report":format!("{report}unverified: {gap}\n")})), "opposed or unsupported answers");
    }
    let named = refused(r.model("gil_close", json!({"report":format!("{good}unverified: 빈 값 행은 보지 못했다\n")})), "true over something unverified");
    assert!(everything(&named).contains("unverified"), "{named}");
    let dropped = refused(r.model("gil_close", json!({"report":good})), "none over the same Verify after naming something unverified");
    assert!(everything(&dropped).contains("새로 본 것이 없습니다") && everything(&dropped).contains("빈 값 행은 보지 못했다"), "{dropped}");
    ok(r.model("gil_close", json!({"report":good.replace("against_item: same", "against_item: 빈 값 행은 이 Define 이 묻지 않았다")})), "close analysis");
    finish(&mut r, c5, false, None);
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(r.experiments("R1"), vec![("cycle:C4".to_owned(), "failure".to_owned()), ("cycle:C5".to_owned(), "success".to_owned())]);
    #[cfg(feature = "self-model")]
    {
        let before = r.context();
        assert!(before.contains("성공 종료 전 직접 검증 필요") && before.contains("R1"), "{before}");
        assert!(before.contains("최초 승인 r1") && before.contains("항목마다 파일 증거가 남는다"), "{before}");
        assert!(before.contains("원래 요구 R1") && before.contains("항목 R1을 합성 자료로 확인한다"), "{before}");
        assert!(before.contains("cycle:C5 [true/true]"), "{before}");
        assert!(before.contains("과거 검증 공백") && before.contains("against_item=빈 값 행은 이 Define 이 묻지 않았다"), "{before}");
        assert!(before.contains("두 설명이 같은 값을 예측한다") && before.contains("하나라도 나오면 해석기로 옮긴다"), "{before}");
        // Rig::restart normally changes the approval policy to interactive.
        let old = std::mem::replace(&mut r.c, Client::serve_with_env(&r.settings, UNATTENDED));
        let (status, noise) = old.eof();
        assert!(status.success() && noise.is_empty(), "{noise:?}");
        // Reconnection adds a separate closing reminder. Compare the review itself.
        let review = |s: &str| s.lines().filter(|line| line.contains("과거 검증 공백"))
            .map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(review(&r.context()), review(&before));
        assert!(r.context().contains("두 설명이 같은 값을 예측한다"));
    }
    // A later proposal may leave out scope and items: the approved ones are kept, so the call is
    // read as a proposal and refused only for where it stands (no Synthesis is open here).
    let kept = refused(r.model("gil_plan_propose", json!({"draft":{"synthesis":{"statement":"닫는다","basis_refs":"step:C3/S1","exploration_checklist":"R1"}}})), "a proposal outside a Synthesis");
    assert!(everything(&kept).contains("먼저 Synthesis"), "{kept}");
    let full = draft(&["R1"], &basis, &[]);
    for omit in [vec!["items","scope"], vec!["items"], vec!["scope"], vec![]] {
        let mut candidate = full.clone();
        for key in omit { candidate.as_object_mut().unwrap().remove(key); }
        let reply = r.model("gil_plan_propose", json!({"draft":candidate}));
        assert!(everything(&reply).contains("먼저 Synthesis"), "{reply}");
    }
    // A later session still reads what the Survey and the Explore recorded.
    let context = r.context();
    assert!(context.contains("survey") && context.contains("explore"), "{context}");
    assert!(context.contains("이후 모든 단계에서 지킬 것") && context.contains("평균으로 판정하지 않습니다"), "{context}");
}

/// A caller that still names `begin_with: survey` starts the same Survey-first Chain; an Interview
/// start is refused before anything is created, never silently turned into a Survey.
#[test]
fn a_caller_naming_survey_still_starts_and_an_interview_start_creates_nothing() {
    let mut r = rig_with("world-first-named", &[("data/in.txt", "input\n")], Some("survey"));
    let context = r.context();
    assert!(context.contains("cycle:C1") && context.contains("survey"), "{context}");
    let root = scratch("world-first-interview");
    let settings = scratch("world-first-interview-settings");
    let mut c = Client::serve_with_env(&settings, UNATTENDED);
    let mut args = direct_start();
    args["project_root"] = json!(root);
    args["begin_with"] = json!("interview");
    let answer = c.request("tools/call", json!({"name":"gil_start","arguments":args}));
    assert!(answer.to_string().contains("begin_with") && answer.to_string().contains("Survey"), "{answer}");
    assert!(!root.join(".gil").exists(), "a refused start left a record");
}

/// The schema keeps `begin_with` for callers that name it, with survey as its only value and no
/// choice left to make; a value outside it creates nothing.
#[test]
fn the_start_names_survey_only_and_an_unknown_value_creates_nothing() {
    let root = scratch("world-first-unknown");
    let settings = scratch("world-first-unknown-settings");
    let mut c = Client::serve_with_env(&settings, UNATTENDED);
    let list = c.request("tools/list", json!({}));
    let start = list["result"]["tools"].as_array().unwrap().iter().find(|t| t["name"] == "gil_start").unwrap().clone();
    assert_eq!(start["inputSchema"]["properties"]["begin_with"]["enum"], json!(["survey"]), "{start}");
    assert!(start["inputSchema"]["properties"]["begin_with"]["description"].as_str().unwrap().contains("every new project begins with a Survey"), "{start}");
    let mut args = direct_start();
    args["project_root"] = json!(root);
    args["begin_with"] = json!("explore");
    let answer = c.request("tools/call", json!({"name":"gil_start","arguments":args}));
    assert!(answer.to_string().contains("begin_with"), "{answer}");
    assert!(!root.join(".gil").exists(), "a refused start left a record");
}

#[test]
fn refusal_preserves_the_already_open_step() {
    let mut r = rig("v26-refusal", &[("data/in.txt", "input")]);
    ok(r.model("gil_open", json!({"kind":"question","contract":CONTRACT})), "open");
    let err = refused(r.model("gil_open", json!({"kind":"interpretation","contract":CONTRACT})), "already open");
    let text = everything(&err);
    assert!(text.contains("step:C1/S1") && !text.contains("열린 것은 없다"), "{text}");
    assert!(r.context().contains("step:C1/S1"));
}
