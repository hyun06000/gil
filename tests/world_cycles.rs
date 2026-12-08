//! World-first order over the real `gil mcp --serve` process (`world-cycles` development profile).
//!
//! What this file fixes:
//!
//! - a Chain opens with a Survey; its Interpretation takes what the user said about the world
//!   (told_given · look_first · keep_out · user_unknown) and it closes without any approval;
//! - no Interview opens before an Explore has closed;
//! - an Explore's Verify may change its declared evidence only: another changed file refuses the
//!   close and names the path, and nothing is put back;
//! - an Explore's Analysis takes the six reading fields, and after it closes the Interview opens
//!   and a plan with requirements is approved and an Experiment runs as before.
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
    ok(r.model("gil_start", direct_start()), "start");
    r
}
fn everything(frame: &Value) -> String { frame["result"]["content"].to_string() }
fn close_cycle(r: &mut Rig, kind: &str, n: u32) -> Value {
    let o = ok(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "outcome");
    let outcome_ref = step_ref(&o, "outcome");
    ok(r.model("gil_close", json!({"report":"verdict: success\nlesson: 더 볼 것이 없다\nnext_direction.action: close_cycle\nnext_direction.reason: 다음 Cycle 로 넘긴다\n"})), "close outcome");
    let closed = ok(r.model("gil_close", json!({"report":format!("verdict: success\noutcome_ref: {outcome_ref}\nhandoff_summary: 세계에 대해 알게 된 것을 넘긴다\nnext_direction.action: open_child\nnext_direction.reason: 다음 Cycle 을 연다\n")})), "close cycle");
    assert!(said(&closed).contains(&format!("cycle:C{n} · {kind} · success")), "{closed}");
    closed
}

#[test]
fn a_chain_reads_the_world_before_it_defines_the_problem() {
    let mut r = rig("world-first", &[("data/dates.csv", "id,date\n1,2026-01-02\n2,02/01/2026\n")]);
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

    // ── No Interview and no Experiment before an Explore has closed.
    let early = refused(r.model("gil_open", json!({"kind":"interview"})), "an Interview before any Explore");
    assert!(everything(&early).contains("explore"), "{early}");

    // ── Explore: verify → analysis → outcome.
    let opened = ok(r.model("gil_open", json!({"kind":"explore"})), "open explore");
    assert_eq!(cycle_number(&opened), 2);
    let v = ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "explore verify");
    let verify = step_ref(&v, "verify");
    assert!(everything(&v).contains("evidence"), "{v}");
    // Only evidence changes: a changed project file refuses the close and names the path.
    r.write("evidence/C2-look.md", "두 형식: ISO 1건, 일/월/년 1건\n");
    r.write("data/dates.csv", "id,date\n1,2026-01-02\n");
    let report = "execution: data/dates.csv 를 읽고 형식을 셌다\nresult: 두 형식이 섞여 있다\ncommand: cat data/dates.csv\nobserved: 2026-01-02 와 02/01/2026\nevidence_files: evidence/C2-look.md\n";
    let touched = refused(r.c.call("gil_close", verify_args(&r.root, &verify, report)), "an Explore that changed the world");
    assert!(everything(&touched).contains("data/dates.csv"), "{touched}");
    assert_eq!(fs::read_to_string(r.root.join("data/dates.csv")).unwrap(), "id,date\n1,2026-01-02\n", "nothing is put back");
    r.write("data/dates.csv", "id,date\n1,2026-01-02\n2,02/01/2026\n");
    ok(r.c.call("gil_close", verify_args(&r.root, &verify, report)), "close explore verify");
    let reading = ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "explore analysis");
    assert!(everything(&reading).contains("input_kinds") && everything(&reading).contains("told_vs_seen"), "{reading}");
    // The Experiment's answers are not asked of an Explore.
    assert!(!everything(&reading).contains("problem_solved"), "{reading}");
    let bare = refused(r.c.request("tools/call", json!({"name":"gil_close","arguments":{"project_root":r.root,"report":{"given":"data/dates.csv"}}})), "a reading without its fields");
    assert!(everything(&bare).contains("input_kinds"), "{bare}");
    assert!(everything(&bare).contains("not_seen") && everything(&bare).contains("measure") && everything(&bare).contains("cannot_be_seen"), "{bare}");
    let read_with = |not_seen: &str, by_answer: &str, empty: &str| format!("given: data/dates.csv 한 파일\nran: cat 으로 두 행을 읽었다 (evidence/C2-look.md)\nreference: none named\nonly_at_run_time: none\ninput_kinds: ISO 형식 — seen in evidence/C2-look.md; 일/월/년 형식 — seen in evidence/C2-look.md; 빈 값 — {empty}\nby_answer: {by_answer}\nmeasure: none\nnot_seen: {not_seen}\ncannot_be_seen: none\ntold_vs_seen: 두 형식이 섞여 있다는 말은 확인됐다\nunanswered: 어느 형식으로 맞출지\n");
    let read = |not_seen: &str| read_with(not_seen, "none: 값을 돌려준다", "seen in evidence/C2-look.md");
    ok(r.model("gil_close", json!({"report":read("빈 값 — 다음 Verify 에서 빈 값 행을 만들어 읽는다")})), "close explore analysis with a kind left");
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
    ok(r.model("gil_close", json!({"report":read_with("none", "변환됨 — seen in evidence/C2-look.md; 변환 안 됨 — not seen", "seen in evidence/C2-empty.md")})), "close explore analysis with an answer left");
    let shut = refused(r.model("gil_open", json!({"kind":"outcome","contract":CONTRACT})), "an Explore's Outcome with an answer left unseen");
    assert!(everything(&shut).contains("변환 안 됨"), "{shut}");
    let v = ok(r.model("gil_open", json!({"kind":"verify","contract":CONTRACT})), "third explore verify");
    let verify = step_ref(&v, "verify");
    r.write("evidence/C2-answers.md", "변환 안 되는 값도 만들어 읽었다\n");
    ok(r.c.call("gil_close", verify_args(&r.root, &verify, "execution: 변환 안 되는 값을 만들어 읽었다\nresult: 형식 없음으로 남는다\ncommand: printf\nobserved: 1건\nevidence_files: evidence/C2-answers.md\n")), "close third explore verify");
    ok(r.model("gil_open", json!({"kind":"analysis","contract":CONTRACT})), "third explore analysis");
    ok(r.model("gil_close", json!({"report":read_with("none", "변환됨 — seen in evidence/C2-look.md; 변환 안 됨 — seen in evidence/C2-answers.md", "seen in evidence/C2-empty.md")})), "close explore analysis with nothing left");
    let closed = close_cycle(&mut r, "explore", 2);
    assert!(everything(&closed).contains("interview"), "the receipt names the Interview as next: {closed}");
    // The closing receipt says the three things the plan must keep: answers judged apart, the
    // work judged where it is called, and a one-answer question being a confirmation.
    assert!(everything(&closed).contains("따로 판정") && everything(&closed).contains("띄우지 않는") && everything(&closed).contains("확인"), "{closed}");

    // ── The Interview now opens, a plan with requirements is approved, and an Experiment runs.
    let opened = ok(r.model("gil_open", json!({"kind":"interview"})), "open interview");
    assert_eq!(cycle_number(&opened), 3);
    let context = r.context();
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
        ok(r.model("gil_close", json!({"report":report})), kind);
    }
    let opened = ok(r.model("gil_open", json!({"kind":"synthesis","contract":CONTRACT})), "synthesis");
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

    let c4 = r.open_experiment("R1");
    assert_eq!(c4, 4);
    r.run(c4, &Run { requirement: "R1", problem: "허용 날짜 형식을 벗어나는 값이 존재하는가?",
        files: &[("evidence/C4.md", "벗어나는 값 1건\n")], evidence: "evidence/C4.md", fails_back_to: None });
    assert_eq!(r.experiments("R1")[0], ("cycle:C4".to_owned(), "success".to_owned()));
    // A later session still reads what the Survey and the Explore recorded.
    let context = r.context();
    assert!(context.contains("survey") && context.contains("explore"), "{context}");
    assert!(context.contains("이후 모든 단계에서 지킬 것") && context.contains("평균으로 판정하지 않습니다"), "{context}");
}
