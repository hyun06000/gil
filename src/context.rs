//! Context — **새 세션이 지금 자리에서 이어 걷기 위한 것.**
//!
//! [`story`](crate::story) 와 같은 Graph 를 읽지만 독자와 책임이 다르다. story 는 사람이
//! 지금을 이해하기 위한 것이고, 여기는 **아무 대화도 물려받지 않은 Agent 가 다시 시작하기**
//! 위한 것이다(Context Model §8).
//!
//! # 해상도는 거리가 정한다
//!
//! ```text
//! 이전 Chain 들   → Chain Report 까지 (chain-core)
//! 이전 Cycle 들   → Cycle Report 까지
//! 현재 Cycle      → Step Report 까지
//! 서 있는 자리    → 상태 · 다음 행동 · 지금 지켜야 하는 규칙
//! ```
//!
//! Context Model §2 의 Context Resolution Rule 을 따른다. legacy 기록에는 Chain 절을 만들지 않는다.
//!
//! **지나온 Cycle 의 Step 은 여기 펼치지 않는다.** 그것이 이 투영의 존재 이유다 — 같은 Step
//! 기록을 Cycle 마다 다시 실어 나르면 프로젝트가 길어질수록 문맥이 그것만으로 찬다.
//! 다만 압축은 삭제가 아니다(§3). 접힌 Step Graph 는 원본 Graph 에 그대로 보존된다.
//! **어느 명령으로 그것을 펼치는지는 이 자리가 약속하지 않는다** — 전체 Graph 를 훑는
//! 책임은 장차 `gil history` 의 것이고, 아직 없는 명령을 출력에서 안내하지 않는다.
//!
//! # 아무것도 새로 저장하지 않는다
//!
//! 여기에는 상태가 없다. Cycle Report 를 다시 요약해 어딘가에 적어 두지 않고, **Graph 의
//! 참조와 Report 원본에서 그때그때 읽는다** — 요약본을 따로 두면 원본이 자라도 그쪽은
//! 낡은 채로 남는다.


use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::cycle::{Cycle, CycleKind};
use crate::contract::CloseContract;
use crate::cycles::Cycles;
use crate::node::NodeKind;
use crate::project::Project;
use crate::report::Report;
use crate::rules::RuleSet;
use crate::locale::text;
use crate::tr;

mod resume;
#[cfg(feature = "world-cycles")]
pub(crate) mod handoff;

/// 지금 자리에서 이어 걷기 위해 알아야 하는 것 전부.
///
/// 이전 Chain Report · 현재 Chain의 이전 Cycle · 현재 Cycle · 지금 자리. 없는 계층은 만들지 않는다.
pub fn context(project: &Project) -> String {
    let cycles = project.cycles();
    let mut out = String::new();
    write_preamble(&mut out);
    resume::write(&mut out, project);
    out.push_str(&format!("\n{}\n{}\n", text("context.next_call_heading"), next_call(project)));
    #[cfg(feature = "world-cycles")]
    let world = project.world_first();
    #[cfg(not(feature = "world-cycles"))]
    let world = false;
    out.push_str(text(if world { "ctx.world_scope" } else { "ctx.file_scope" }));
    // 형식 10/11 의 보관 대기·보관 중단 — 세 값을 따로 말한다. 그 밖의 상태에서는 아무것도 더하지 않는다.
    #[cfg(feature = "tracking-policy")]
    out.push_str(&project.tracking_note());
    if let Some(plan) = project.approved_plan() {
        let chain = project.current_chain().unwrap();
        out.push_str(text("ctx.plan_profile"));
        if plan.exploration() {
            write_requirements(&mut out, plan, chain);
        } else {
            out.push_str(&tr!("ctx.plan_state", revision = format!("{:?}", plan.active(chain).map(|p| p.revision)), pending = plan.pending(chain).iter().map(|i| i.id.as_str()).collect::<Vec<_>>().join(", "), executed = serde_json::to_string(&plan.executed_cycles).unwrap()));
        }
        let cycle = project.current_cycle();
        if !plan.awaiting_interview(chain).is_empty() {
            out.push_str(&tr!("ctx.plan_reinterview_requests", requests = serde_json::to_string(&plan.awaiting_interview(chain)).unwrap()));
            if cycle.is_closed() {
                out.push_str(text("ctx.plan_reinterview_closed"));
            } else {
                out.push_str(text("ctx.plan_reinterview_open"));
            }
        }
        if let Some(p) = plan.current(project) { out.push_str(&tr!("ctx.plan_proposal", revision = p.revision, receipt = format!("{:?}", p.receipt))); }
        if let Some(item) = project.current_plan_item() {
            let label = if cycle.is_closed() { text("ctx.plan_label_closed") } else { text("ctx.plan_label_current") };
            match project.current_plan_selection().filter(|_| plan.exploration()) {
                // 탐색 계약: 지금 실험이 기여하는 요구와, 열 때 적은 선택 근거를 그대로 보인다.
                Some(why) => out.push_str(&tr!("ctx.explore.current", label = label, cycle = cycle.id().to_ref(), id = item.id, question = item.question, done_when = item.done_when,
                    relevance = why.relevance, readiness = why.readiness, uncertainty = why.uncertainty)),
                None => out.push_str(&tr!("ctx.plan_item", label = label, id = item.id, question = item.question, done_when = item.done_when)),
            }
        }
        let verify_open = cycle.step_now_open().and_then(|id| cycle.steps().node(id))
            .is_some_and(|node| node.kind == NodeKind::Verify);
        if verify_open && project.plan_document().is_some() {
            out.push_str(text("ctx.plan_verify_doc"));
        }
    }
    if let Some(chain) = project.current_chain() {
        out.push_str(&tr!("ctx.chain_current", id = chain.id(), state = if chain.is_closed() { "closed" } else { "open" }, existence = chain.existence(), entry = chain.entry_snapshot(), cycle = chain.current_cycle()));
        if let Some(report) = chain.report() {
            out.push_str(&tr!("ctx.chain_report", verdict = report.get("verdict").unwrap(), exit = chain.exit_snapshot().unwrap(), basis = report.get("closing_synthesis_ref").unwrap(), handoff = report.get("handoff_summary").unwrap()));
            #[cfg(feature = "approved-plan")]
            out.push_str(&crate::command::final_review(project, false));
        } else { out.push_str(text("ctx.chain_open_note")); }
    }
    for previous in project.chains().iter().filter(|chain| Some(chain.id()) != project.current_chain().map(|current| current.id())) {
        let report = previous.report().expect("historical Chains are closed");
        out.push_str(&tr!("ctx.chain_previous", id = previous.id(), verdict = report.get("verdict").unwrap(), basis = report.get("closing_synthesis_ref").unwrap(), handoff = report.get("handoff_summary").unwrap()));
    }
    #[cfg(feature = "self-model")]
    write_self(&mut out, project);
    #[cfg(feature = "world-cycles")]
    handoff::write(&mut out, project, cycles.current().step_now_open().and_then(|id| cycles.current().steps().node(id)).map_or(NodeKind::CycleEntry, |step| step.kind));
    write_previous_cycles(&mut out, cycles);
    write_failed_cycles(&mut out, cycles);
    write_current_cycle(&mut out, project);
    write_here(&mut out, project);
    out
}

/// 탐색 계약의 승인 요구와 거기 연결된 실험을 **기록 그대로** 적는다.
///
/// 요구가 충족됐는지는 말하지 않는다 — 그 판정은 Closing Interview 에서 사용자가 승인한다.
/// 실험의 성공·실패는 각 Cycle Report 의 값이며, 여기서 합산하거나 완료율로 바꾸지 않는다.
fn write_requirements(out: &mut String, plan: &crate::approved_plan::PlanState, chain: &crate::Chain) {
    let Some(active) = plan.active(chain) else {
        out.push_str(text("ctx.explore.no_active"));
        return;
    };
    out.push_str(&tr!("ctx.explore.head", revision = active.revision, digest = active.digest));
    for item in &active.draft.items {
        let experiments: Vec<String> = plan.linked(&item.id).map(|e| {
            let state = chain.cycles().nodes().iter().find(|c| c.id().to_ref().to_string() == e.cycle_ref)
                .map(|c| match c.report().and_then(|r| r.get("verdict")) {
                    Some(verdict) if c.is_closed() => verdict.to_string(),
                    _ => "open".to_string(),
                }).unwrap_or_else(|| "?".into());
            format!("{} {state}", e.cycle_ref)
        }).collect();
        let experiments = if experiments.is_empty() { text("ctx.explore.none").to_string() } else { experiments.join(", ") };
        out.push_str(&tr!("ctx.explore.requirement", id = item.id, question = item.question, done_when = item.done_when, experiments = experiments));
    }
    out.push_str(text("ctx.explore.unresolved"));
    // 연결된 실험의 원문과 저장 증거를 여는 길. 요약을 따로 쌓지 않는다 — 다음 실험의 근거와
    // 종료 인터뷰의 요구별 검토는 원본 관측·분석·반성에서 나온다.
    if plan.executed_cycles.iter().any(|link| active.draft.items.iter().any(|item| item.id == link.item_id)) {
        out.push_str(text("ctx.explore.originals"));
    }
}

/// **지금 바로 할 호출 하나** — 가벼운 모델이 긴 규칙을 추론하지 않아도 되도록.
///
/// 실제 기록된 위치에서 다음 호출(또는 기다림)을 한 줄로 말한다. 판정을 새로 만들지 않고
/// [`Cycles::openable_here`]·[`Cycles::can_close`]·Chain·승인 계획 기록을 그대로 읽는다.
/// 이미 성공한 동작(`gil_start`, 닫힌 Synthesis, 열린 Monitor)을 반복하라고 하지 않는다.
///
/// 승인 계획 프로필은 기록(`approved_plan`)으로만 판단한다 — OS 이름이나 설치 방식으로
/// 기능을 추측하지 않고, 옛 프로젝트에 `gil_plan_*`를 요구하지 않는다.
///
/// 보존된 재인터뷰 요청은 **알림**이다(Wave 1 검토 R4). 그것이 현재 자리의 합법적인 다음 호출을
/// 대신하지 않는다 — Define이 닫혔으면 Hypothesis, Hypothesis가 닫혔으면 Verify다. Cycle close는
/// 실제 `can_close`일 때만 권하고, 요청은 그동안 보존된다고 덧붙인다. 요청을 취소하거나
/// 현재 일을 건너뛰는 호출은 없고, 없는 중단 기능을 있는 것처럼 안내하지 않는다.
pub fn next_call(project: &Project) -> String {
    let line = next_call_here(project);
    let line = match reinterview_notice(project) {
        Some(notice) => format!("{line} {notice}"),
        None => line,
    };
    match unachieved_notice(project) {
        Some(notice) => format!("{line} {notice}"),
        None => line,
    }
}

/// 끝낼 수 없는 작업의 정직한 닫기 — **이 빌드가 미달성 종료를 기록할 수 있는가에 맞춘 문장.**
///
/// 기록할 수 없는 빌드(제품 구성 포함)의 문장은 이전과 같다. 기록할 수 있는 빌드의 문장은
/// 미달성 표시를 말하되 「연결된 도구가 그 입력을 제공하고 프로젝트가 종료 결과를 기록하는
/// 형식일 때」로 조건을 단다 — 형식 4–7 프로젝트에서 쓸 수 있는 것처럼 말하지 않는다.
pub fn interrupt_honest_key() -> &'static str {
    if cfg!(feature = "will-end-history") { "guide.interrupt_honest.end_history" } else { "guide.interrupt_honest" }
}

/// 종료 결과를 사람이 읽는 낱말로 — 상태·문맥·이야기가 같은 낱말을 쓴다.
pub(crate) fn end_result_label(result: crate::EndResult) -> &'static str {
    match result {
        crate::EndResult::Achieved => text("end.achieved"),
        crate::EndResult::Unachieved => text("end.unachieved"),
    }
}

/// 열린 Experiment 에 **미달성 종료가 기록돼 있으면** 그 실험이 이제 어떻게 닫히는지를 한 문장으로.
///
/// 미달성 종료가 없는 실험과 형식 4–7 프로젝트에는 아무것도 덧붙이지 않는다. 남은 단계를
/// 건너뛰는 호출은 없다 — 이 문장은 방금 위에서 말한 합법적인 다음 호출을 대신하지 않는다.
fn unachieved_notice(project: &Project) -> Option<String> {
    let cycle = project.current_cycle();
    if cycle.kind() != CycleKind::Experiment || cycle.is_closed() {
        return None;
    }
    let ended = project.unachieved_in(cycle.id().to_ref())?;
    Some(tr!("guide.unachieved_experiment", will = ended.will().id(), target = ended.will().target()))
}

/// 열린 Experiment에 보존된 재인터뷰 요청이 있으면 그 사실만 한 문장으로. 닫힌 Cycle 뒤의
/// 안내는 [`plan_next_call_after_cycle`]이 이미 Interview를 가리키므로 여기서는 덧붙이지 않는다.
///
/// 끝낼 수 없는 작업의 정직한 중단 규칙(Cycle Model §8 「완료할 수 없는 작업의 중단과 다음 방향」)을 함께
/// 말한다. 새 전이·필드·판정 값을 만들지 않는다 — 기록할 자리와 구분(수행·막힘·미검증)만 안내한다.
fn reinterview_notice(project: &Project) -> Option<String> {
    let plan = project.approved_plan()?;
    let chain = project.current_chain()?;
    let cycle = project.current_cycle();
    if cycle.kind() != CycleKind::Experiment || cycle.is_closed() || plan.awaiting_interview(chain).is_empty() {
        return None;
    }
    Some(format!("{} {}", text("ctx.reinterview_notice"), text(interrupt_honest_key())))
}

fn next_call_here(project: &Project) -> String {
    if let Some(chain) = project.current_chain() {
        if chain.is_closed() {
            // What follows the Chain is what its Report wrote.
            return match chain.declared_action() {
                Some("open_chain") => text("cmd.closed_chain_next.open_chain").trim().into(),
                Some("revisit") if project.world_snapshot() != chain.exit_snapshot().unwrap_or(project.world_snapshot()) => crate::tr!("cmd.closed_chain_next.revisit",
                    target = chain.report().and_then(|r| r.get("next_direction.target_cycle_ref")).unwrap_or("")).trim().into(),
                _ => text("ctx.next.chain_closed").into(),
            };
        }
        if chain.awaiting_report() {
            // The verdict is the one the user approved in the closing Synthesis, never the
            // Closing Interview's own success. The handoff is written once, from the records.
            return match chain.approved_closing() {
                Some((target, verdict)) => format!("{} {}", tr!("ctx.next.chain_report_approved", verdict = verdict, target = target), text("guide.chain_handoff")),
                None => text("ctx.next.chain_report").into(),
            };
        }
    }
    let cycles = project.cycles();
    let cycle = cycles.current();
    let walk = cycle.steps();
    let here = walk.current().and_then(|id| walk.node(id)).filter(|node| !node.is_closed());

    if let Some(node) = here {
        if let Some(said) = plan_next_call(project, node.kind) {
            return said;
        }
        return match (cycle.kind(), node.kind) {
            (CycleKind::Interview, NodeKind::Question) if cycles.has_closed_experiment() =>
                format!("{} {}", text("ctx.next.question"), text("guide.closing_results_first")),
            // Cycle Model §5.1 / §16 / §7.1: deepen, sort, propose short, define the smallest problem.
            (CycleKind::Interview, NodeKind::Question) =>
                format!("{} {}", text("ctx.next.question"), text("guide.interview_deepen")),
            (CycleKind::Interview, NodeKind::Interpretation) =>
                format!("{} {}", text("ctx.next.interpretation"), text("guide.interpretation_sort")),
            // After executed Experiments the proposal may be the one that closes the Chain.
            (CycleKind::Interview, NodeKind::Synthesis) if cycles.has_closed_experiment() =>
                format!("{} {} {}", text("ctx.next.synthesis"), text("guide.propose_brief"), text("guide.closing_proposal")),
            (CycleKind::Interview, NodeKind::Synthesis) =>
                format!("{} {}", text("ctx.next.synthesis"), text("guide.propose_brief")),
            // A Closing Interview's Outcome is `success` because the proposal was approved; the
            // approved Chain verdict belongs to the Chain Report.
            (CycleKind::Interview, NodeKind::Outcome) => match cycle.approved_chain_verdict() {
                Some((_, verdict)) => tr!("ctx.next.closing_outcome", verdict = verdict),
                None => text("ctx.next.interview_outcome").into(),
            },
            // 탐색 계약의 Define 은 승인 요구에 기여하는 작은 명제다. 항목 큐 계약의 안내
            // (항목과 같은 문제·완료 범위)는 그 계약의 Chain 에만 남긴다.
            (CycleKind::Experiment, NodeKind::Define) if project.exploration_contract() =>
                format!("{} {}", text("ctx.next.define"), text("guide.define_exploration")),
            (CycleKind::Experiment, NodeKind::Define) =>
                format!("{} {}", text("ctx.next.define"), text("guide.define_smallest")),
            (CycleKind::Experiment, NodeKind::Hypothesis) => text("ctx.next.hypothesis").into(),
            (CycleKind::Experiment, NodeKind::Verify) => text("ctx.next.verify").into(),
            (CycleKind::Experiment, NodeKind::Analysis) => text("ctx.next.analysis").into(),
            (CycleKind::Experiment, NodeKind::Outcome) => text("ctx.next.experiment_outcome").into(),
            (CycleKind::Survey, NodeKind::Question) => text("ctx.next.survey_question").into(),
            (CycleKind::Survey, NodeKind::Interpretation) => text("ctx.next.survey_noting").into(),
            (CycleKind::Explore, NodeKind::Verify) => text("ctx.next.explore_observe").into(),
            (CycleKind::Explore, NodeKind::Analysis) => text("ctx.next.explore_reading").into(),
            (CycleKind::Survey | CycleKind::Explore, NodeKind::Outcome) => text("ctx.next.world_outcome").into(),
            (_, kind) => tr!("ctx.next.generic_open", kind = kind),
        };
    }

    if !cycle.is_closed() {
        if let Some(said) = plan_next_call_between_steps(project) {
            return said;
        }
        // 종료 이력의 규칙까지 반영한 목록이다 — 미달성 실험에서 Analysis 뒤의 새 가설을 권하지 않는다.
        let openable = project.openable_here();
        if cycle.can_close() {
            return match (cycle.kind(), cycle.approved_chain_verdict()) {
                (CycleKind::Interview, Some((_, verdict))) => tr!("ctx.next.cycle_close_closing", verdict = verdict),
                (CycleKind::Interview, None) => text("ctx.next.cycle_close_interview").into(),
                (CycleKind::Experiment, _) => text("ctx.next.cycle_close_experiment").into(),
                (CycleKind::Survey | CycleKind::Explore, _) => text("ctx.next.cycle_close_world").into(),
            };
        }
        if openable.is_empty() {
            return text("ctx.next.nothing").into();
        }
        let names: Vec<&str> = openable.iter().map(|kind| kind.as_str()).collect();
        return match (cycle.kind(), openable.as_slice()) {
            (CycleKind::Interview, [NodeKind::Outcome]) => match cycle.approved_chain_verdict() {
                Some((_, verdict)) => tr!("ctx.next.closing_synthesis_closed", verdict = verdict),
                None => text("ctx.next.synthesis_closed_outcome").into(),
            },
            // The Opening Interview of a Chain that follows a closed one starts from that Chain's
            // handoff, and needs its own approval.
            (CycleKind::Interview, [NodeKind::Question]) if walk.nodes().is_empty() && project.chains().len() > 1 && cycles.nodes().len() == 1 =>
                text("ctx.next.new_chain_interview").into(),
            (CycleKind::Interview, [NodeKind::Question]) if walk.nodes().is_empty() => text("ctx.next.new_interview").into(),
            (CycleKind::Survey, [NodeKind::Question]) if walk.nodes().is_empty() => text("ctx.next.new_survey").into(),
            (CycleKind::Explore, [NodeKind::Verify]) if walk.nodes().is_empty() => text("ctx.next.new_explore").into(),
            (CycleKind::Experiment, [NodeKind::Define]) => text("ctx.next.new_experiment").into(),
            (CycleKind::Experiment, [NodeKind::Verify]) => text("ctx.next.hypothesis_closed").into(),
            (CycleKind::Experiment, [NodeKind::Analysis]) => text("ctx.next.verify_closed").into(),
            (CycleKind::Experiment, [NodeKind::Hypothesis]) if walk.carried_forward_here() => text("ctx.next.carried_forward").into(),
            (_, [only]) => tr!("ctx.next.open_only", kind = only.as_str()),
            _ => tr!("ctx.next.open_many", names = names.join(", ")),
        };
    }

    // 닫힌 Cycle — 밟을 수 있는 수만 말한다(`next_moves`와 같은 판정).
    // 탐색 계약: 복원 전후의 다음 수에 그 계약의 한 문장을 덧붙인다. 되돌아가기 자체의 안내와
    // 승인·대상 검사는 두 계약이 같다.
    let exploration = project.exploration_contract();
    if let Some(from) = cycles.pending_revisit() {
        let said = if cfg!(feature = "product-safety") {
            tr!("ctx.next.revisited_product", from = from.to_ref())
        } else {
            tr!("ctx.next.revisited_dev", from = from.to_ref())
        };
        return if exploration { format!("{said} {}", text("ctx.explore.after_revisit")) } else { said };
    }
    if cycles.can_revisit() {
        // 되돌아가기는 폴더에서 부분 결과를 치운다(Snapshot·보존 위치에는 남는다). 그 전에 보여 준다 —
        // Cycle Model §8. 부분 결과를 둔 채 이어가는 전이는 아직 없으므로 있는 것처럼 안내하지 않는다.
        let partial = text("guide.interrupt_partial_results");
        let said = if cfg!(feature = "product-safety") {
            format!("{} {partial}", tr!("ctx.next.can_revisit_product", cycle = cycle.id()))
        } else {
            format!("{} {partial}", tr!("ctx.next.can_revisit_dev", cycle = cycle.id()))
        };
        return if exploration { format!("{said} {}", text("ctx.explore.failure_revisit")) } else { said };
    }
    if let Some(said) = plan_next_call_after_cycle(project) {
        return said;
    }
    match cycles.why_not_open_child() {
        None => match cycle.kind() {
            CycleKind::Interview => text("ctx.next.interview_closed").into(),
            // Chain 이 있으면 모든 일이 끝났을 때 Closing Interview 가 따른다 — 그 첫 메시지는 결과물부터다.
            CycleKind::Experiment if project.current_chain().is_some() =>
                format!("{} {}", text("ctx.next.experiment_closed"), text("guide.closing_results_first")),
            CycleKind::Experiment => text("ctx.next.experiment_closed").into(),
            CycleKind::Survey => text("ctx.next.survey_closed").into(),
            CycleKind::Explore => text("ctx.next.explore_closed").into(),
        },
        Some(why) => tr!("ctx.next.blocked", why = why),
    }
}

/// 승인 계획 프로필에서 **열린 Step**의 다음 호출. 프로필이 아니면 `None`.
fn plan_next_call(project: &Project, kind: NodeKind) -> Option<String> {
    let plan = project.approved_plan()?;
    match kind {
        NodeKind::Synthesis => {
            let Some(proposal) = plan.current(project) else {
                // 탐색 계약의 제안은 실행 순서가 아니라 승인받을 요구다. 입력 모양은 같다.
                let brief = if plan.exploration() { text("guide.propose_requirements") } else { text("guide.propose_brief") };
                // After executed Experiments this proposal may be the one that closes the Chain.
                let closing = if plan.exploration() && project.current_chain().is_some_and(|c| plan.active(c).is_none()) {
                    format!(" {}", text("ctx.plan.first_proposal"))
                } else if project.cycles().has_closed_experiment() { format!(" {}", text("guide.closing_proposal")) } else { String::new() };
                return Some(format!("{} {brief}{closing} {}", text("ctx.plan.synthesis_propose"), text("cycle.basis_refs_rules")));
            };
            // The exact proposal the receipt belongs to says whether it closes the Chain. An
            // unknown verdict value is not interpreted: the plain sentence sends the reader to the record.
            let chain_verdict = proposal.draft.synthesis.get("chain_verdict").map(String::as_str)
                .filter(|verdict| matches!(*verdict, "success" | "failure"));
            let decision = match (proposal.receipt.as_ref().map(|r| &r.decision), chain_verdict) {
                (None, _) => tr!("ctx.plan.waiting", revision = proposal.revision),
                (Some(crate::approved_plan::Decision::Approve), Some(verdict))
                    if proposal.receipt.as_ref().is_some_and(|r| r.source == crate::approval_source::UNATTENDED) =>
                        tr!("ctx.plan.runner_approved_closing", revision = proposal.revision, verdict = verdict),
                (Some(crate::approved_plan::Decision::Approve), Some(verdict)) => tr!("ctx.plan.approved_closing", revision = proposal.revision, verdict = verdict),
                (Some(crate::approved_plan::Decision::Approve), None) => tr!("ctx.plan.approved", revision = proposal.revision),
                (Some(crate::approved_plan::Decision::RequestChanges), Some(_)) => tr!("ctx.plan.changes_closing", revision = proposal.revision),
                (Some(crate::approved_plan::Decision::RequestChanges), None) => tr!("ctx.plan.changes", revision = proposal.revision),
            };
            // The persisted receipt determines who decided, even after a mode change.
            Some(match &proposal.receipt {
                Some(receipt) => format!("[{}] {decision}", receipt.source),
                None => decision,
            })
        }
        NodeKind::Verify if project.plan_document().is_some() => Some(text("ctx.plan.verify_doc").into()),
        // 다른 열린 Step의 다음 호출은 프로필과 무관하다. 보존된 재인터뷰 요청은 `next_call`이
        // 알림으로 덧붙이며, 그 Step의 합법적인 close를 가리지 않는다.
        _ => None,
    }
}

/// 승인 계획 프로필에서 **Step 사이**(열린 Step 없음, Cycle 열림)의 다음 호출.
fn plan_next_call_between_steps(project: &Project) -> Option<String> {
    let plan = project.approved_plan()?;
    let chain = project.current_chain()?;
    let cycle = project.current_cycle();
    if cycle.kind() == CycleKind::Interview && cycle.openable_here().as_slice() == [NodeKind::Outcome] {
        // Grammar only reaches this position through a closed `approved: yes` Synthesis, and in
        // this profile that close required the recorded Monitor receipt.
        return Some(match cycle.approved_chain_verdict() {
            Some((_, verdict)) => tr!("ctx.next.closing_synthesis_closed", verdict = verdict),
            None => text("ctx.plan.synthesis_closed").into(),
        });
    }
    // Experiment의 Step 사이에서는 실제 openable/can_close가 다음 호출을 정한다. 보존된
    // 재인터뷰 요청이 있어도 Cycle close를 앞당겨 권하지 않는다(R4).
    let _ = chain;
    None
}

/// 승인 계획 프로필에서 **닫힌 Cycle** 뒤의 다음 호출.
fn plan_next_call_after_cycle(project: &Project) -> Option<String> {
    let plan = project.approved_plan()?;
    let chain = project.current_chain()?;
    if !plan.awaiting_interview(chain).is_empty() {
        return Some(text("ctx.plan.reinterview_pending").into());
    }
    if plan.exploration() {
        // 탐색 계약: 목록 순서도 소비도 없다. 닫힌 자리가 Interview 인지 Experiment 인지에 따라
        // 다음 수가 다르고, 실험 하나의 성공을 요구의 완료로 말하지 않는다.
        let Some(active) = plan.active(chain) else { return Some(text("ctx.plan.no_active").into()); };
        let ids = active.draft.items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>().join(", ");
        let skeleton = crate::approved_plan::ExperimentLink::skeleton(Some(active)).replace('\n', " · ");
        return Some(match project.current_cycle().kind() {
            CycleKind::Interview => tr!("ctx.explore.after_interview", revision = active.revision, ids = ids, skeleton = skeleton),
            CycleKind::Experiment => format!("{} {}", tr!("ctx.explore.after_success", revision = active.revision, ids = ids, skeleton = skeleton), text("guide.closing_results_first")),
            // A world-reading Cycle entered again under an approved plan hands what it read to an Interview.
            CycleKind::Survey => text("ctx.next.survey_closed").into(),
            CycleKind::Explore => text("ctx.next.explore_closed").into(),
        });
    }
    match plan.active(chain) {
        None => Some(text("ctx.plan.no_active").into()),
        Some(active) => {
            let pending = plan.pending(chain);
            match pending.first() {
                Some(item) => Some(tr!("ctx.plan.next_item", revision = active.revision, item = item.id, question = item.question, done_when = item.done_when)),
                None => Some(format!("{} {}", text("ctx.plan.all_done"), text("guide.closing_results_first"))),
            }
        }
    }
}

fn write_preamble(out: &mut String) {
    out.push_str(text("ctx.preamble"));
}

// ── ① 이전 Cycle — Cycle Report 해상도 ─────────────────────────────────────

/// 이 자리로 이어진 **조상** Cycle 들. 조상마다 **투영 하나**씩.
///
/// 대상은 `parent` 사슬이 지나온 Cycle 뿐이다([`Cycles::lineage`]) — 만든 순서도, 형제
/// 가지도 아니다. 이어받을 것이 있는 Cycle 은 계보 위에 있는 것들이다.
///
/// # "Cycle 해상도" 는 저장된 칸만 뜻하지 않는다
///
/// Cycle Report 는 `problem`·`success_condition`·`lesson` 을 **일부러 갖지 않는다**
/// (Cycle Model §11 — 두 자리에 같은 것을 적으면 한쪽이 낡는다). 그래서 저장된 칸만 실으면
/// 새 세션은 그 Cycle 이 무엇을 실험했는지조차 모른 채 판정만 받는다.
///
/// Context Model §7 이 정한 것은 그래서 **선택적 투영**이다: Cycle 을 대표하는 정보를
/// 원본 Graph 의 구조적 참조에서 읽되, 안의 Step Graph 를 다시 펼치지 않는다.
///
/// ```text
/// 실험 목적·성공 기준 ← 그 Cycle 의 유일하고 immutable 한 Define
/// 판정의 교훈         ← Cycle Report 의 outcome_ref 가 가리킨 Outcome
/// 판정·인수인계·다음 방향 ← Cycle Report
/// ```
///
/// **펼치는 것과 대표를 읽는 것은 다르다.** Step 의 이름도, Hypothesis·Verify·Analysis 도,
/// 되돌아가 버린 갈래의 판정도, 시간순 전개도 여기 오지 않는다. 시작점과 끝점만 읽는다.
///
/// 조상은 언제나 성공한 Cycle 이다(실패한 Cycle 은 자식을 두지 못한다). 되돌아오며 버린
/// 실패 Cycle 은 계보 위에 없으므로 이 절에 오지 않고, 바로 다음 절이 따로 싣는다 —
/// **같은 실패를 되풀이하지 않으려면 그 Report 가 반드시 전해져야 한다**(Cycle Model §10).
fn write_previous_cycles(out: &mut String, cycles: &Cycles) {
    let lineage = cycles
        .lineage(cycles.current_id())
        .expect("current 는 언제나 실재하는 Cycle 을 가리킨다");
    let ancestors = &lineage[..lineage.len() - 1];
    if ancestors.is_empty() {
        // 첫 Cycle 이면 이 절이 없다(§7). 빈 제목만 남기면 읽는 쪽은 무언가 빠졌다고 읽는다.
        return;
    }

    out.push_str(&tr!("ctx.previous_head", n = ancestors.len()));

    let fold = fold_before(cycles);
    if let Some((_, interview)) = fold { out.push_str(&tr!("ctx.previous_folded", interview = interview.to_ref())); }
    for cycle in ancestors {
        // What a Survey and an Explore read about the world is never folded: every later Define
        // and every later plan reads it, and no Interview re-reads the world in their place.
        if fold.is_some_and(|(at, _)| position(cycles, cycle) < at) && !cycle.kind().reads_world() { write_folded_cycle(out, cycle); } else { write_one_previous_cycle(out, cycle); }
    }
}

/// Where the fold lies: the last closed Interview on the path to here that is not the path's first
/// Cycle, as (its place in creation order, its id). Cycles made before it are folded to one line.
///
/// That Interview's Interpretation read what came before it and set the direction since, so what
/// precedes it is carried by one line per Cycle and by the Interview itself; the originals stay
/// readable with gil_report_read. No count decides this. In one trial gil_context grew from 20 000
/// to 93 000 characters over 66 closed Cycles and was more than half of all the session received
/// (2026-12-06).
fn fold_before(cycles: &Cycles) -> Option<(usize, crate::CycleId)> {
    let lineage = cycles.lineage(cycles.current_id()).ok()?;
    let ancestors = &lineage[..lineage.len() - 1];
    // The path's first Interview drew the plan and re-read nothing, so it is no fold line; with the
    // world-reading kinds it is not the path's first Cycle, so it is found by kind.
    let first = ancestors.iter().position(|cycle| cycle.kind() == crate::CycleKind::Interview).unwrap_or(0);
    let interview = ancestors.iter().skip(first + 1).rev().find(|cycle| cycle.kind() == crate::CycleKind::Interview && cycle.is_closed())?;
    Some((position(cycles, interview), interview.id()))
}

/// A Cycle's place in creation order.
fn position(cycles: &Cycles, cycle: &Cycle) -> usize {
    cycles.nodes().iter().position(|other| other.id() == cycle.id()).unwrap_or(usize::MAX)
}

/// One folded Cycle: its id, kind, verdict and handoff on one line.
fn write_folded_cycle(out: &mut String, cycle: &Cycle) {
    let report = cycle.report();
    let verdict = report.and_then(|r| r.get(VERDICT)).unwrap_or("—");
    let handoff = report.and_then(|r| r.get(HANDOFF_SUMMARY)).map(|said| said.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
    let _ = writeln!(out, "\n{} · {} · {verdict} — {handoff}", cycle.id(), cycle.kind());
}

/// **되돌아오며 버린 실패 Cycle** — 계보 위에는 없지만 반드시 전해야 하는 것.
///
/// 실패 Cycle Report 는 늘 전달한다. 같은 실패를 되풀이할 수 있기 때문이다(Cycle Model §10).
/// 그러나 그 Cycle 은 **계보의 조상이 아니다** — 여기 실린다고 해서 `parent` 사슬에 낀 것이
/// 아니고, 그 사실을 절 이름과 한 줄로 함께 말한다.
///
/// Current와 pending 출처에서 parent/revisit_from을 따라 필요한 실패를 모두 읽는다.
/// parent는 구조적 계보이고 revisit_from은 경험의 출처다. 이 투영 때문에 둘을 같은
/// 계보로 바꾸지 않는다. 성공한 자식으로 진행하거나 더 먼 조상으로 돌아가도 경험은 남는다.
///
/// 조상과 **같은 해상도**로 싣는다 — 안의 Step Graph 는 펼치지 않는다.
fn write_failed_cycles(out: &mut String, cycles: &Cycles) {
    let failures = failure_context(cycles);
    if failures.is_empty() { return; }

    out.push_str(&tr!("ctx.failed_head", n = failures.len()));
    let fold = fold_before(cycles);
    for cycle in failures {
        // A failure made before the last Interview was read there too: one line, like its ancestors.
        if fold.is_some_and(|(at, _)| position(cycles, cycle) < at) { write_folded_cycle(out, cycle); continue; }
        write_one_previous_cycle(out, cycle);
        out.push_str(&tr!("ctx.failed_source", cycle = cycle.id().to_ref()));
    }
}

/// Read-only causal closure, not a scan of every failure in storage. Dependencies precede
/// their consumers; neither ID magnitude nor serialized array order defines experience.
/// Iterative traversal avoids stack growth and repeated expansion of shared ancestors.
fn failure_context(cycles: &Cycles) -> Vec<&Cycle> {
    let nodes: BTreeMap<_, _> = cycles.nodes().iter().map(|c| (c.id(), c)).collect();
    let mut seen = BTreeSet::new();
    let mut stack = Vec::new();
    if let Some(from) = cycles.pending_revisit() { stack.push((from, false)); }
    stack.push((cycles.current_id(), false));
    let mut failures = Vec::new();
    while let Some((id, expanded)) = stack.pop() {
        let cycle = nodes[&id]; // restored Project already validates all structural references
        if expanded {
            // Current's full Report is already in the current-Cycle section.
            if id != cycles.current_id() && cycle.is_closed()
                && cycle.report().and_then(|r| r.get(VERDICT)) == Some("failure") {
                failures.push(cycle);
            }
        } else if seen.insert(id) {
            stack.push((id, true));
            if let Some(from) = cycle.revisit_from() { stack.push((from, false)); }
            if let Some(parent) = cycle.parent() { stack.push((parent, false)); }
        }
    }
    failures
}

/// 조상 하나의 투영 — **명세가 고른 자리만.**
///
/// 여기는 화이트리스트다. Cycle Report 에 칸이 늘어도 이 절은 자동으로 넓어지지 않는다 —
/// 새 칸이 story·context·history 중 어디에 필요한지는 명세가 정하고, 정해진 뒤에 이 자리에
/// 명시적으로 온다. 자동 노출은 편해 보이지만, 그러면 "새 세션이 무엇을 받는가" 를 정하는
/// 자리가 명세가 아니라 Report 를 적는 사람이 된다.
fn write_one_previous_cycle(out: &mut String, cycle: &Cycle) {
    let _ = write!(out, "\n{} · {}", cycle.id(), cycle.kind());
    let Some(report) = cycle.report() else {
        // 닫힌 Cycle 은 Report 를 지닌다(그것이 닫힘의 조건이다). 그래도 파일이 두 번째
        // 통로라 여기 닿을 수 있다 — 그때는 없다고 말한다. 조용히 건너뛰면 이어받을
        // 것이 하나 사라진 줄 모른다.
        out.push_str(text("ctx.no_cycle_report"));
        return;
    };
    match report.get(VERDICT) {
        Some(verdict) => {
            let _ = writeln!(out, " · {verdict}");
        }
        None => {
            let _ = writeln!(out);
        }
    }

    let mut projected: Vec<(&str, String)> = Vec::new();
    // An Interview has its own frame. It has no Define; what it holds is what the user answered,
    // how the agent read it, what stayed open and what was set to try. Shown in the Experiment's
    // frame it carried only a lesson and a handoff, so the reading that set the direction never
    // reached a later session (2026-12-07). These are the Interview's own recorded fields, read
    // from its Questions and its last Interpretation; nothing here is summarised anew.
    if cycle.kind() == crate::CycleKind::Interview {
        let nodes = cycle.steps().nodes();
        let answers: Vec<String> = nodes.iter().filter(|node| node.kind == NodeKind::Question).filter_map(|node| {
            let report = node.report.as_ref()?;
            let one = |field: &str| report.get(field).map(|said| said.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
            (!one("response").is_empty()).then(|| format!("{} → {}", one("question"), one("response")))
        }).collect();
        if !answers.is_empty() { projected.push((text("ctx.label.answers"), answers.join("\n"))); }
        if let Some(reading) = nodes.iter().rev().find(|node| node.kind == NodeKind::Interpretation).and_then(|node| node.report.as_ref()) {
            if let Some(said) = reading.get("interpretation") { projected.push((text("ctx.label.reading"), said.to_string())); }
            if let Some(said) = reading.get("unresolved") { projected.push((text("ctx.label.open"), said.to_string())); }
            // The fields the exploration contract adds, under their own names: the agent writes
            // the next Interpretation with the same names.
            for field in ["major_problems", "anti_goals", "edge_cases", "hardest", "not_observable_here", "untried", "why_nothing_more", "whole_check"] {
                if let Some(said) = reading.get(field) { projected.push((field, said.to_string())); }
            }
        }
    }
    // The two world-reading kinds, in their own frames: what the user told about the world, and
    // what was seen in it. The plan and every later Define read these; shown in the Experiment's
    // frame they would carry a handoff line only. The recorded fields, under their own names.
    if cycle.kind() == crate::CycleKind::Survey {
        let nodes = cycle.steps().nodes();
        let answers: Vec<String> = nodes.iter().filter(|node| node.kind == NodeKind::Question).filter_map(|node| {
            let report = node.report.as_ref()?;
            let one = |field: &str| report.get(field).map(|said| said.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
            (!one("response").is_empty()).then(|| format!("{} → {}", one("question"), one("response")))
        }).collect();
        if !answers.is_empty() { projected.push((text("ctx.label.answers"), answers.join("\n"))); }
        if let Some(noted) = nodes.iter().rev().find(|node| node.kind == NodeKind::Interpretation).and_then(|node| node.report.as_ref()) {
            for field in ["told_given", "real_input", "judged_by", "reference", "look_first", "keep_out", "deadline", "user_unknown"] {
                if let Some(said) = noted.get(field) { projected.push((field, said.to_string())); }
            }
        }
    }
    if cycle.kind() == crate::CycleKind::Explore {
        let mut found = false;
        if let Some(here) = cycle.steps().current() {
            for node in cycle.steps().lineage(here).unwrap_or_default() {
                if node.kind != NodeKind::Analysis { continue; }
                let Some(read) = node.report.as_ref() else { continue };
                found = true;
                let source = cycle.step_ref(node.id);
                for field in ["given", "ran", "reference", "only_at_run_time", "before_judged", "how_much", "input_kinds", "by_answer", "measure", "not_seen", "cannot_be_seen", "told_vs_seen", "unanswered"] {
                    if let Some(said) = read.get(field) {
                        projected.push((field, format!("{source} {field} = {said}")));
                    }
                }
            }
        }
        if found {
            // What the Explore's closing receipt said once, kept where every later Define and
            // Analysis reads it: answers are judged apart, and the work is judged where it is called.
            projected.push((text("ctx.label.held"), text("ctx.world.held").to_string()));
        }
    }
    if let Some(define) = cycle.define() {
        if let Some(problem) = define.get(PROBLEM) {
            projected.push((text("ctx.label.purpose"), problem.to_string()));
        }
        if let Some(condition) = define.get(SUCCESS_CONDITION) {
            projected.push((text("ctx.label.success"), condition.to_string()));
        }
    }
    if let Some(lesson) = cycle.judged_lesson() {
        projected.push((text("ctx.label.lesson"), lesson.to_string()));
    }
    if let Some(summary) = report.get(HANDOFF_SUMMARY) {
        projected.push((text("ctx.label.handoff"), summary.to_string()));
    }
    if let Some(direction) = next_direction_of(report) {
        projected.push((text("ctx.label.direction"), direction));
    }
    write_block(out, &projected);
}

/// 다음 방향 한 덩이 — 적힌 동작 그대로, 그 아래에 까닭.
///
/// 동작을 사람의 말로 옮기지 않는다. 이 글의 독자는 그 낱말 그대로 다음 Cycle Report 를
/// 적어야 하는 Agent 다(사람의 말로 옮기는 것은 `gil story` 의 몫이다).
fn next_direction_of(report: &Report) -> Option<String> {
    let action = report.get(NEXT_ACTION)?;
    Some(match report.get(NEXT_REASON) {
        Some(reason) if !reason.is_empty() => format!("{action}\n{reason}"),
        _ => action.to_string(),
    })
}

/// 이름표 붙은 값들 — 빈 줄로 갈리고, 값은 한 단 더 들여쓴다.
fn write_block(out: &mut String, fields: &[(&str, String)]) {
    for (label, value) in fields {
        let _ = writeln!(out, "\n  {label}");
        for line in value.lines() {
            let _ = writeln!(out, "    {line}");
        }
    }
}

// ── ② 현재 Cycle — Step Report 해상도 ──────────────────────────────────────

/// 지금 Cycle 안에서 지금까지 난 Step 들. **닫힌 것은 Report 째로, 열린 것은 상태로.**
fn write_current_cycle(out: &mut String, project: &Project) {
    let cycles = project.cycles();
    let cycle = cycles.current();
    out.push_str(&tr!("ctx.current_head", id = cycle.id(), kind = cycle.kind(),
        state = if cycle.is_closed() { text("ctx.closed") } else { text("ctx.open") }));
    match cycle.parent() {
        Some(parent) => {
            out.push_str(&tr!("ctx.parent", parent = parent));
            // 이어받은 것을 여기 다시 적지 않는다 — 원본은 바로 위 절에 이미 있다.
            match cycles.inherited_report(cycle.id()).is_some() {
                true => out.push_str(&tr!("ctx.inherited", parent = parent)),
                false => out.push_str(&tr!("ctx.inherited_none", parent = parent)),
            };
        }
        None => {
            out.push_str(text("ctx.root"));
        }
    }

    let walk = cycle.steps();
    if walk.nodes().is_empty() {
        out.push_str(text("ctx.no_steps"));
        return;
    }

    for node in walk.nodes() {
        let _ = write!(out, "\n{} {} · {}", node.id, node.kind, node.status);
        if let Some(from) = node.revisit_from {
            out.push_str(&tr!("ctx.branched_from", from = from));
        }
        // 형식 8/9 에서만: 이 자리의 약속이 어떻게 끝났는가. 이유는 아래 Report 원문에 있다.
        if let Some(result) = project.recorded_end_result(cycle.step_ref(node.id)) {
            out.push_str(&tr!("ctx.will_end", result = end_result_label(result)));
        }
        let _ = writeln!(out);
        match &node.report {
            Some(report) => {
                let declared = step_close_requires(cycle.rules(), cycle.kind(), node.kind);
                write_report_fields(out, &declared, report, "  ");
            }
            None => {
                out.push_str(text("ctx.no_report_yet"));
            }
        }
    }

    if let Some(report) = cycle.report() {
        out.push_str(text("ctx.cycle_report_head"));
        let declared = cycle_close_requires(cycle);
        write_report_fields(out, &declared, report, "  ");
    }
}

// ── ③ 지금 자리 — 상태 · 다음 행동 · 규칙 ──────────────────────────────────

fn write_here(out: &mut String, project: &Project) {
    let cycles = project.cycles();
    let cycle = cycles.current();
    let walk = cycle.steps();

    out.push_str(&tr!("ctx.here_head", id = cycle.id(), kind = cycle.kind(),
        state = if cycle.is_closed() { text("ctx.closed") } else { text("ctx.open") }));
    match walk.current().and_then(|id| walk.node(id)) {
        Some(node) => {
            out.push_str(&tr!("ctx.position", id = node.id, kind = node.kind, status = node.status));
        }
        None => {
            out.push_str(text("ctx.position_none"));
        }
    }
    out.push_str(&tr!("ctx.walked", cycles = cycles.nodes().len(), steps = walk.nodes().len(), closed = walk.history().count()));

    write_current_will(out, project);

    out.push_str(text("ctx.next_moves_head"));
    // The Cycle grammar alone cannot distinguish a wait from a saved plan decision.
    // Keep status's generic grammar projection, but do not contradict this context's next call.
    let waiting_step = walk.current().and_then(|id| walk.node(id))
        .is_some_and(|n| !n.is_closed() && matches!(n.kind, NodeKind::Question | NodeKind::Synthesis));
    match project.current_chain() {
        Some(chain) if chain.is_closed() => out.push_str(text("ctx.chain_closed_moves")),
        Some(chain) if chain.awaiting_report() => out.push_str(&chain.close_hint()),
        _ if project.approved_plan().is_some() || waiting_step => out.push_str(text("ctx.resume.follow")),
        _ => out.push_str(&next_moves_of(project)),
    }

    write_rules_here(out, project);
    write_report_principles(out);
}

/// **지금 무엇을 하려는가.**
///
/// 이 절이 없어서 값을 치렀다(Roadmap M2C): 상태와 가설은 정확히 복원했는데 열린 Verify 에서
/// 무엇을 먼저 해야 하는지 몰라, 검증하기도 전에 `gil close` 를 부른 Agent 가 있었다.
///
/// 지나온 행동들을 여기서 펼치지 않는다 — 이어 걷는 데 필요한 것은 **지금 걸린 하나**다.
/// 없으면 없다고 말한다. GIL 은 다음 행동을 추측하지 않는다(Will Model §10).
fn write_current_will(out: &mut String, project: &Project) {
    let existence = project.current_existence();
    out.push_str(&tr!("ctx.will_head", existence = existence.id(), journey = existence.current_journey()));
    let Some(will) = project.active_will() else {
        out.push_str(text("ctx.will_none"));
        write_last_ended(out, project);
        return;
    };
    out.push_str(&tr!("ctx.will", will = will.id(), target = will.target(),
        objective = indent_more(will.objective()), action = indent_more(will.next_action()), done = indent_more(will.done_when())));
    // 형식 8/9 의 Experiment 에서만: 이 약속을 수행할 수 없을 때 미달성으로 끝내는 법.
    // Interview 의 응답 대기는 종료가 아니므로 거기서는 말하지 않는다.
    if project.records_end_results() && project.current_cycle().kind() == CycleKind::Experiment {
        out.push_str(&tr!("ctx.will_unachieved_how", will = will.id()));
    }
    write_last_ended(out, project);
}

/// One pool item as the context and the close receipt list it: qualified id, form, source, text.
#[cfg(feature = "self-model")]
fn self_line(record: &crate::self_model::SelfRecord, id: crate::self_model::ItemId) -> String {
    use crate::self_model::Source;
    let item = record.item(id).expect("the pool names recorded items");
    // The qualified id already says knowledge; a memory adds its form (claim, rule, when).
    let kind = item.form.map_or(String::new(), |form| format!(" {}", form.as_str()));
    let source = match &item.source {
        Source::Relation { relation, said_in } => {
            let with = record.relation(*relation).map_or(String::new(), |r| format!(" {}", r.with));
            format!("{relation}{with} @ {said_in}")
        }
        other => other.to_string(),
    };
    // A long-term item says whether a result confirmed it (decided 2026-12-15): promoted one Cycle
    // later without naming what bore it out is not the same as confirmed.
    let confirmed = match record.confirmation(id) {
        Some(Some(step)) => tr!("ctx.self_confirmed", step = step),
        Some(None) => text("ctx.self_unconfirmed").to_owned(),
        None => String::new(),
    };
    let when = item.when.as_deref().map_or(String::new(), |when| format!("when {} → ", indent_more(when)));
    format!("  {}{kind} ({source}{confirmed}) {when}{}\n", item.id, indent_more(&item.text))
}

/// Compare scalar claims without losing numbers in subject identifiers. Keep units,
/// population and qualifiers. Ambiguous comparisons are prompts, never verdicts.
#[cfg(feature = "self-model")]
fn scalar_frame(claim: &str) -> Option<(String, &str)> {
    static NUMBER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(||
        regex::Regex::new(r"(?:^|[\s=:<>])([-+]?(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)(?:[eE][-+]?[0-9]+)?)").unwrap());
    let mut numbers = NUMBER.captures_iter(claim);
    let value = numbers.next()?.get(1)?;
    if numbers.next().is_some() { return None; }
    let prefix = claim[..value.start()].trim_end_matches([' ', ':', '=']);
    if !prefix.chars().any(char::is_alphabetic) { return None; }
    let suffix = claim[value.end()..].trim().trim_end_matches('.');
    Some((format!("{prefix} = # {suffix}"), value.as_str()))
}

#[cfg(feature = "self-model")]
pub(crate) fn closing_review(project: &Project) -> Option<String> {
    project.current_existence().journey().self_record()?;
    let chain = project.current_chain().filter(|c| !c.is_closed() && !c.awaiting_report())?;
    let state = project.approved_plan().filter(|s| s.exploration())?;
    state.active(chain)?;
    // Use the exact success predicate used when accepting a closing proposal.
    let missing = project.unsolved_items().into_iter().map(|(item, _)| item.id).collect::<Vec<_>>();
    Some(if missing.is_empty() {
        text("ctx.review_covered").to_owned()
    } else {
        tr!("ctx.review_needed", ids = missing.join(", "))
    })
}

// Prose may capitalize the kind at the start of a sentence. The wire format stays strict.
#[cfg(feature = "self-model")]
fn knowledge_mentions(value: &str) -> impl Iterator<Item = crate::self_model::ItemId> + '_ {
    static REF: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(||
        regex::Regex::new(r"\b(?i:knowledge):(K[0-9]+)\b").unwrap());
    REF.captures_iter(value).filter_map(|hit| crate::self_model::ItemId::parse(&hit[1]))
}

// Short labels are ambiguous. Only use them to suggest a review, never to certify use.
#[cfg(feature = "self-model")]
fn review_candidates(value: &str) -> impl Iterator<Item = crate::self_model::ItemId> + '_ {
    static SHORT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(||
        regex::Regex::new(r"(?:^|[^:\w])(K[0-9]+)\b").unwrap());
    knowledge_mentions(value).chain(SHORT.captures_iter(value).filter_map(|hit|
        crate::self_model::ItemId::parse(&format!("knowledge:{}", &hit[1]))))
}

#[cfg(all(test, feature = "self-model"))]
#[test]
fn decision_citations_preserve_the_id_in_sentence_case() {
    let ids: Vec<_> = knowledge_mentions("Knowledge:K2 and knowledge:K6. K1 xknowledge:K3 knowledge:K4x memory:M2")
        .map(|id| id.to_string()).collect();
    assert_eq!(ids, ["knowledge:K2", "knowledge:K6"]);
}

// Follow explicit citations across cycles and local decision parents. A mention
// or a graph edge suggests a review, never a verdict about the dependent claim.
#[cfg(feature = "self-model")]
#[derive(Default)]
struct ReviewGraph {
    children: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
}

#[cfg(feature = "self-model")]
fn review_claims(value: &str) -> String {
    value.lines().filter(|line| {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("Mention ")
            && let Some((id, reason)) = rest.split_once('|')
            && id.trim().strip_prefix("knowledge:K").or_else(|| id.trim().strip_prefix("Knowledge:K")).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            && !reason.trim().is_empty() {
            return false;
        }
        if let Some(rest) = line.strip_prefix("Lead ")
            && let Some((key, prior)) = rest.split_once('|')
            && !key.trim().is_empty() && !prior.trim().is_empty() {
            return false;
        }
        !["Recheck knowledge:", "Retest knowledge:", "Update knowledge:", "Contrast knowledge:"]
            .iter().any(|prefix| line.starts_with(prefix))
    }).collect::<Vec<_>>().join("\n")
}

#[cfg(all(test, feature = "self-model"))]
#[test]
fn review_distinguishes_mentions_from_support() {
    let value = "Mention knowledge:K1 | excluded\nUses knowledge:K2\nRetest knowledge:K3 step:C2/S1 | e";
    assert_eq!(review_claims(value), "Uses knowledge:K2");
    assert_eq!(review_claims("Mention knowledge:K2 | "), "Mention knowledge:K2 | ");
    assert!(review_claims("Mention knowledge:K2 | excluded\nknowledge:K2").contains("knowledge:K2"));
}

#[cfg(feature = "self-model")]
impl ReviewGraph {
    fn sources(&mut self, step: &str, parent: Option<String>, value: &str) {
        static STEP: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(||
            regex::Regex::new(r"\bstep:C[0-9]+/S[0-9]+\b").unwrap());
        for source in parent.into_iter().chain(STEP.find_iter(value).map(|m| m.as_str().to_owned())) {
            self.children.entry(source).or_default().insert(step.to_owned());
        }
    }

    fn downstream(&self, roots: &std::collections::BTreeSet<String>) -> std::collections::BTreeSet<String> {
        let mut seen = roots.clone();
        let mut todo: Vec<_> = roots.iter().collect();
        while let Some(step) = todo.pop() {
            for child in self.children.get(step).into_iter().flatten() {
                if seen.insert(child.clone()) { todo.push(child); }
            }
        }
        seen.retain(|s| !roots.contains(s));
        seen
    }
}

#[cfg(all(test, feature = "self-model"))]
#[test]
fn review_reaches_upper_decisions_once_across_a_cycle() {
    let mut graph = ReviewGraph::default();
    graph.sources("step:C1/S2", Some("step:C1/S1".into()), "");
    graph.sources("step:C2/S1", None, "based on step:C1/S2 and step:C1/S2");
    graph.sources("step:C1/S2", None, "step:C2/S1");
    graph.sources("step:C3/S1", None, "xstep:C1/S1 step:C1/S1x");
    let result = graph.downstream(&["step:C1/S1".to_owned()].into());
    assert_eq!(result, ["step:C1/S2".to_owned(), "step:C2/S1".to_owned()].into());
}

// Rebuild from the active Chain on every read. Keep the latest recorded gap even if a
// later local check succeeds. Only a person can settle the requirement at Closing.
#[cfg(feature = "self-model")]
fn write_review(out: &mut String, project: &Project, kind: Option<NodeKind>) {
    use crate::self_model::Source;
    let Some(record) = project.current_existence().journey().self_record() else { return };
    if project.current_cycle().approved_chain_verdict().is_some() {
        out.push_str(text("ctx.closing_review_only"));
        #[cfg(feature = "approved-plan")]
        out.push_str(&crate::command::closing_statement(project, None));
        return;
    }
    if kind == Some(NodeKind::Hypothesis) {
        out.push_str(text("ctx.review_first_test"));
    }
    let pool = record.pool();
    let world = project.world_snapshot();
    let mut knowledge = Vec::new();
    let mut numeric = Vec::new();
    let mut scalars = std::collections::BTreeMap::new();
    let mut cross = std::collections::BTreeSet::new();
    // Narrow candidate detector. Matching sentence frames and file coordinates can
    // surface a changed count, but cannot establish equivalence of the two inputs.
    let mut observations = std::collections::BTreeMap::new();
    let mut compare = std::collections::BTreeSet::new();
    let mut confirmations = std::collections::BTreeMap::new();
    for (_, change) in record.changes() {
        for id in change.demote.iter().chain(&change.promote) {
            confirmations.remove(id);
        }
        for by in &change.by {
            if !change.demote.contains(&by.id) { confirmations.insert(by.id, by.step); }
        }
    }
    let mut results = Vec::new();
    for (&id, tier) in &pool {
        if !tier.is_held() { continue }
        let Some(item) = record.item(id) else { continue };
        if let Source::World { snapshot, path, at } = &item.source {
            if item.text.bytes().any(|b| b.is_ascii_digit()) {
                // One observation is enough to warrant a check. A second matching
                // observation, promotion or a new Snapshot cannot certify it.
                numeric.push(format!("{id} @ {}", item.source));
                for claim in item.text.split([';', '\n']) {
                    if let Some((frame, value)) = scalar_frame(claim.trim())
                        && let Some((other, previous, source)) = scalars.insert(frame, (id, value, &item.source))
                        && other != id && source != &item.source && previous != value {
                        cross.extend([other, id]);
                    }
                }
                let frame = item.text.trim().split(|c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.'))
                    .filter(|part| !part.is_empty()).collect::<Vec<_>>();
                let key = (path, at.as_ref().map(|r| (r.first, r.last)), frame);
                if let Some((prior, value)) = observations.insert(key, (id, item.text.trim()))
                    && value != item.text.trim() {
                    compare.extend([prior, id]);
                }
            }
            let tag = if *snapshot == world { "" } else { "*" };
            knowledge.push(format!("{id}{tag}"));
        }
        if matches!(item.source, Source::Reflection { .. }) && *tier == crate::self_model::Tier::Long
            && let Some(step) = confirmations.get(&id) {
            results.push(format!("{id} ← {step}"));
        }
    }
    if !pool.iter().any(|(id, tier)| id.is_knowledge() && tier.is_held())
        && matches!(kind, Some(NodeKind::Analysis | NodeKind::Outcome))
        && project.current_cycle().steps().nodes().iter().any(|node| node.kind == NodeKind::Verify
            && node.report.as_ref().and_then(|r| r.get("result")).is_some_and(|s| s.chars().any(|c| c.is_ascii_digit()))) {
        out.push_str(text("ctx.review_capture"));
    }
    if !knowledge.is_empty() && !matches!(kind, Some(NodeKind::Question | NodeKind::Interpretation)) {
        out.push_str(&tr!("ctx.review_sources", ids = knowledge.join(", ")));
    }
    if !numeric.is_empty() && matches!(kind, None | Some(NodeKind::Define | NodeKind::Hypothesis
        | NodeKind::Verify | NodeKind::Synthesis)) {
        out.push_str(&tr!("ctx.review_numeric", ids = numeric.join(", ")));
    }
    if !cross.is_empty() {
        out.push_str(&tr!("ctx.review_cross", ids = cross.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")));
    }
    if !compare.is_empty() {
        out.push_str(&tr!("ctx.review_compare", ids = compare.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")));
    }
    if !results.is_empty() {
        out.push_str(&tr!("ctx.review_results", ids = results.join(", ")));
    }
    // Reconstruct citation candidates, never infer a causal link from a mention.
    // Do not bring back the text of a released item.
    if let Some(chain) = project.current_chain() {
        use std::collections::{BTreeMap, BTreeSet};
        let mut graph = ReviewGraph::default();
        let mut steps = BTreeSet::new();
        let mut roots = BTreeMap::<_, BTreeSet<String>>::new();
        let mut affected = BTreeSet::new();
        let mut decisions = BTreeSet::new();
        for cycle in chain.cycles().nodes() {
            for node in cycle.steps().nodes() {
                let Some(report) = &node.report else { continue };
                let step = cycle.step_ref(node.id).to_string();
                steps.insert(step.clone());
                // A Verify connects a prediction to its interpretation. Its output
                // may quote arbitrary data, so carry the edge without parsing it.
                if node.kind == NodeKind::Verify {
                    graph.sources(&step, node.parent.map(|n| cycle.step_ref(n).to_string()), "");
                    continue;
                }
                if !matches!(node.kind, NodeKind::Interpretation | NodeKind::Analysis |
                    NodeKind::Define | NodeKind::Hypothesis | NodeKind::Outcome | NodeKind::Synthesis) { continue; }
                decisions.insert(step.clone());
                graph.sources(&step, node.parent.map(|n| cycle.step_ref(n).to_string()), "");
                for field in report.field_names() {
                    let Some(value) = report.get(field) else { continue };
                    if field.ends_with("_ref") || field.ends_with("_refs") { continue; }
                    let claims = review_claims(value);
                    graph.sources(&step, None, &claims);
                    for id in review_candidates(&claims) {
                        roots.entry(id).or_default().insert(step.clone());
                    }
                }
            }
        }
        write_successors(out, record, |old| roots.contains_key(&old));
        for item in record.items().iter().filter(|i| pool.get(&i.id).is_some_and(|t| t.is_held())) {
            let id = item.id;
            let cites = roots.get(&id).map(|s| s.iter().cloned().collect::<Vec<_>>()).unwrap_or_default();
            if !cites.is_empty() || item.replaces.is_some() {
                let _ = writeln!(out, "  {id} @ {} ({}) · refs? [{}]", item.formed_at, item.source, cites.join(", "));
            }
            if !id.is_knowledge() && matches!(kind, Some(NodeKind::Analysis | NodeKind::Hypothesis))
                && let Some(form @ (crate::self_model::MemoryForm::Rule | crate::self_model::MemoryForm::When)) = item.form {
                let _ = writeln!(out, "  {id} · {} @ {} ({}) · when={:?} · {:?}",
                    form.as_str(), item.formed_at, item.source, item.when.as_deref().map(review_excerpt), review_excerpt(&item.text));
            }
        }
        // Show held evidence at the point of use. Prefer cited items and
        // successors, then the most recent observations. Never quote released text.
        if matches!(kind, Some(NodeKind::Define | NodeKind::Hypothesis | NodeKind::Analysis)) {
            let mut reuse: Vec<_> = record.items().iter().rev().filter(|item| {
                item.id.is_knowledge() && pool.get(&item.id).is_some_and(|t| t.is_held())
                    && (kind == Some(NodeKind::Analysis) || pool[&item.id] == crate::self_model::Tier::Short)
            }).collect();
            reuse.sort_by_key(|item| (item.replaces.is_none(), !roots.contains_key(&item.id)));
            for item in reuse.into_iter().take(6) {
                let _ = writeln!(out, "  > {} @ {} ({}) {:?}", item.id, item.formed_at, item.source, review_excerpt(&item.text));
            }
        }
        for item in record.items() {
            let id = item.id;
            if !matches!(id, crate::self_model::ItemId::Knowledge(_)) { continue; }
            let Some(tier) = pool.get(&id) else { continue };
            if *tier == crate::self_model::Tier::Forgotten { continue; }
            if tier.is_held() && !cross.contains(&id) && !compare.contains(&id) { continue; }
            let mut direct = roots.remove(&id).unwrap_or_default();
            for step in &direct { affected.insert(format!("{id} → {step}")); }
            let formed = item.formed_at.to_string();
            if tier.is_held() && steps.contains(&formed) { direct.insert(formed.clone()); }
            for step in graph.downstream(&direct) {
                if decisions.contains(&step) { affected.insert(format!("{id} @ {formed} ⇢ {step}")); }
            }
        }
        if !affected.is_empty() {
            out.push_str(&tr!("ctx.review_dependencies", refs = affected.into_iter().collect::<Vec<_>>().join(", ")));
        }
    }
    let Some(plan) = project.approved_plan().filter(|p| p.exploration()) else { return };
    let Some(chain) = project.current_chain() else { return };
    let Some(active) = plan.active(chain) else { return };
    if let Some(first) = plan.initial_plan(chain) {
        let scope = &first.draft.scope;
        out.push_str(&tr!("ctx.review_original", revision = first.revision,
            goal = indent_more(&scope.goal), criteria = indent_more(&scope.success_criteria)));
        for item in &first.draft.items {
            let request = if item.source.trim().is_empty() { &item.question } else { &item.source };
            out.push_str(&tr!("ctx.review_request", id = item.id, request = indent_more(request)));
        }
        if first.draft.scope != active.draft.scope {
            out.push_str(&tr!("ctx.review_current", revision = active.revision,
                goal = indent_more(&active.draft.scope.goal),
                criteria = indent_more(&active.draft.scope.success_criteria)));
        }
    }
    if let Some(review) = closing_review(project) { out.push_str(&review); }
    out.push_str(text("ctx.review_goals"));
    // Use the same world identity and closed-Experiment rule as Interpretation.
    // A matching world alone never certifies the scope of the check or approval.
    if kind.is_none() || kind == Some(NodeKind::Outcome) {
        let now = project.world_manifest(project.world_snapshot());
        let mut worked = false;
        let mut matching = Vec::new();
        for cycle in chain.cycles().nodes() {
            if cycle.kind() != CycleKind::Experiment || !cycle.is_closed() { continue; }
            worked = true;
            if now.is_some() && now == project.world_manifest(cycle.world_snapshot()) {
                matching.push(cycle.id().to_ref().to_string());
            }
        }
        if worked {
            out.push_str(text("ctx.review_before_interview"));
            out.push_str(&format!("  whole_check · [{}]\n", matching.join(", ")));
        }
    }
    let cycles = chain.cycles().nodes().iter()
        .map(|c| (c.id().to_ref().to_string(), c)).collect::<std::collections::BTreeMap<_, _>>();
    for item in &active.draft.items {
        let mut latest = None;
        let mut gap = None;
        let mut concern = None;
        let mut alternative = None;
        let mut recent = None;
        let mut open = OpenQuestions::default();
        let mut original = None;
        let focused = project.current_plan_item().is_some_and(|current| current.id == item.id);
        for link in plan.linked(&item.id) {
            let Some(cycle) = cycles.get(&link.cycle_ref) else { continue };
            for node in cycle.steps().nodes() {
                let Some(report) = node.report.as_ref() else { continue };
                if node.kind == NodeKind::Hypothesis && original.is_none()
                    && let Some(claim) = report.get("hypothesis") {
                    original = Some((cycle.step_ref(node.id), indent_more(claim),
                        indent_more(report.get("guardrail").unwrap_or("—"))));
                }
                if node.kind == NodeKind::Hypothesis
                    && let Some(trigger) = report.get("switch_when") {
                    let other = report.get("other_ways").or_else(|| report.get("rationale")).unwrap_or("—");
                    let proposal = (cycle.step_ref(node.id), indent_more(other), indent_more(trigger));
                    if alternative.is_none() { alternative = Some(proposal); }
                    else { recent = Some(proposal); }
                }
                if node.kind != NodeKind::Analysis { continue; }
                if let Some(value) = report.get("interpretation") {
                    open.observe(&cycle.step_ref(node.id).to_string(), value);
                }
                // A successful local check can still describe an unresolved interpretation.
                // Surface the author's words as history, without changing the closing predicate.
                if let Some(note) = report.get("guardrail_triggered")
                    && !matches!(note.trim().to_ascii_lowercase().as_str(), "" | "no" | "false" | "none" | "없음") {
                    concern = Some((cycle.step_ref(node.id), indent_more(note)));
                }
                let solved = report.get("problem_solved").unwrap_or("?");
                let met = report.get("success_condition_met").unwrap_or("?");
                let label = format!("r{} {} [{solved}/{met}]", link.revision, link.cycle_ref);
                let missing = report.get("unverified").unwrap_or("?");
                let scope = report.get("against_item").unwrap_or("?");
                if solved != "true" || met != "true" || crate::approved_plan::said_none(missing).is_none()
                    || !crate::approved_plan::says_same(scope) {
                    gap = Some(format!("{label} unverified={} · against_item={}",
                        indent_more(missing), indent_more(scope)));
                }
                latest = Some(label);
            }
        }
        out.push_str(&tr!("ctx.review_item", id = item.id, target = format!("{} → {}", indent_more(&item.question), indent_more(&item.done_when)),
            latest = latest.as_deref().unwrap_or("—"), gap = gap.as_deref().unwrap_or("—")));
        let deciding = focused && matches!(kind, Some(NodeKind::Define | NodeKind::Hypothesis | NodeKind::Verify | NodeKind::Analysis));
        if matches!(kind, Some(NodeKind::Hypothesis | NodeKind::Analysis))
            && let Some((first, claim, guard)) = original {
            out.push_str(&format!("  {first} · hypothesis={claim} · guardrail={guard}\n"));
            if focused { out.push_str(text("ctx.review_combinations")); }
        }
        if !open.0.is_empty() {
            out.push_str(text("ctx.review_next_test"));
            for (key, (step, cue)) in open.0.iter().filter(|(k, _)| k.starts_with("decision/"))
                .chain(open.0.iter().filter(|(k, _)| !k.starts_with("decision/"))) {
                out.push_str(&format!("  {step} · {key} · {cue}\n"));
            }
        }
        if let Some((step, note)) = &concern
            && (deciding || matches!(kind, None | Some(NodeKind::Outcome | NodeKind::Interpretation | NodeKind::Synthesis))) {
            out.push_str(&tr!("ctx.review_concern", step = step, note = note));
        }
        if (deciding || (kind.is_none() && (gap.is_some() || concern.is_some())))
            && let Some((step, other, trigger)) = alternative {
            out.push_str(&format!("  {step} · other_ways={other} · switch_when={trigger}\n"));
            if let Some((new_step, new_other, new_trigger)) = recent
                && new_step != step {
                out.push_str(&format!("  {new_step} · other_ways/rationale={new_other} · switch_when={new_trigger}\n"));
            }
            out.push_str(text("ctx.review_rival"));
        }
    }
}

// Optional decision lines in accepted Analysis prose. They guide exploration only.
// Rebuild per active item so a resolution cannot clear another item's question.
#[cfg(feature = "self-model")]
#[derive(Default)]
struct OpenQuestions(std::collections::BTreeMap<String, (String, String)>);

#[cfg(feature = "self-model")]
impl OpenQuestions {
    fn remember(&mut self, key: String, step: &str, mut cue: String) {
        if let Some((prior, earlier)) = self.0.get(&key) {
            // Preserve the initial scope and the latest reason without growing on every retry.
            let original = earlier.split_once("\n    ↳ ").map(|(_, first)| first.to_owned())
                .unwrap_or_else(|| format!("{prior} · {}", review_excerpt(earlier)));
            cue.push_str(&format!("\n    ↳ {original}"));
        }
        self.0.insert(key, (step.to_owned(), cue));
    }

    fn observe(&mut self, step: &str, interpretation: &str) {
        for line in interpretation.lines() {
            let line = line.trim();
            let conflict = line.starts_with("Conflict ");
            let disposition = line.starts_with("Disposition ");
            let Some(rest) = line.strip_prefix("Resolve ").or_else(|| line.strip_prefix("Conflict "))
                .or_else(|| line.strip_prefix("Disposition ")) else { continue };
            let fields: Vec<_> = rest.split('|').map(str::trim).collect();
            let [key, state, claim, why, impact] = fields.as_slice() else { continue };
            if fields.iter().any(|v| v.is_empty()) || key.len() > 48
                || !key.starts_with(|c: char| c.is_ascii_alphabetic())
                || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b)) {
                continue;
            }
            // Plain Resolve describes a comparison, not the separate output decision.
            let decision = format!("decision/{key}");
            if conflict {
                let cue = [state, claim, why, impact].map(|v| indent_more(v)).join(" · ");
                self.remember(decision, step, cue);
                continue;
            }
            if disposition {
                if *state == "open" {
                    self.remember(decision, step, [claim, why, impact].map(|v| indent_more(v)).join(" · "));
                } else if matches!(*state, "retain" | "revise") {
                    self.0.remove(&decision);
                }
                continue;
            }
            match *state {
                "open" => {
                    let cue = format!("{} · {} · {}", indent_more(claim), indent_more(why), indent_more(impact));
                    self.remember(key.to_string(), step, cue);
                }
                "retain" | "revise" => { self.0.remove(*key); }
                _ => {}
            }
        }
    }
}

#[cfg(all(test, feature = "self-model"))]
#[test]
fn open_questions_survive_other_analyses_until_explicitly_resolved() {
    let mut open = OpenQuestions::default();
    open.observe("s1", "Resolve h | open | first | tie | file\nResolve g | open | second | missing | choice");
    open.observe("s2", "local success\nResolve h | retain | incomplete\nResolve h | other | X | X | X");
    assert_eq!(open.0.len(), 2);
    open.observe("s3", "Resolve g | revise | updated | evidence | choice");
    assert_eq!(open.0["h"].0, "s1");
    assert_eq!(open.0.len(), 1);
    open.observe("s3a", "Conflict h | threshold | opposite ranking | new split | labels");
    open.observe("s3b", "Resolve h | retain | stable | evidence | file");
    assert!(open.0.contains_key("decision/h"));
    open.observe("s3c", "Disposition h | open | no test | gap | file");
    assert_eq!(open.0.len(), 1);
    open.observe("s3d", "Disposition h | revise | independent check | new conclusion | file");
    open.observe("s4", "Resolve h | retain | first | direct test | file");
    assert!(open.0.is_empty());
}

#[cfg(feature = "self-model")]
fn review_excerpt(value: &str) -> String {
    let mut chars = value.chars();
    let mut excerpt: String = chars.by_ref().take(240).collect();
    if chars.next().is_some() { excerpt.push('…'); }
    indent_more(&excerpt)
}

/// The self part of an open receipt (decided 2026-12-15). A Define or Hypothesis decides what to check
/// or change, so it shows every long-term item as recorded — which bear on it is the model's call, no
/// score picks them. An Outcome asks which rules its result bore out or went against.
#[cfg(feature = "self-model")]
pub(crate) fn self_open(project: &Project, kind: crate::NodeKind) -> Option<String> {
    use crate::self_model::{MemoryForm, Tier};
    let record = project.current_existence().journey().self_record()?;
    let pool = record.pool();
    let mut receipt = match kind {
        crate::NodeKind::Define | crate::NodeKind::Hypothesis => {
            let long: Vec<_> = pool.iter().filter(|(_, tier)| **tier == Tier::Long).map(|(id, _)| *id).collect();
            let short = pool.iter().filter(|(_, tier)| **tier == Tier::Short)
                .map(|(id, _)| id.to_string()).collect::<Vec<_>>();
            let mut out = String::new();
            if !long.is_empty() {
                out.push_str(&tr!("receipt.self_long_open", kind = kind));
                for id in long { out.push_str(&self_line(record, id)); }
            }
            if !short.is_empty() {
                out.push_str(&tr!("receipt.self_pending", ids = short.join(", ")));
            }
            (!out.is_empty()).then_some(out)
        }
        crate::NodeKind::Verify => Some(text("receipt.self_verify").to_owned()),
        crate::NodeKind::Analysis if pool.values().any(|tier| tier.is_held()) =>
            Some(text("receipt.self_analysis").to_owned()),
        crate::NodeKind::Outcome => {
            let rules = pool.iter().any(|(id, tier)| tier.is_held()
                && record.item(*id).and_then(|item| item.form).is_some_and(|form| matches!(form, MemoryForm::Rule | MemoryForm::When)));
            rules.then(|| text("receipt.self_outcome_ask").to_owned())
        }
        _ => None,
    }.unwrap_or_default();
    if matches!(kind, crate::NodeKind::Define | crate::NodeKind::Hypothesis | crate::NodeKind::Analysis
        | crate::NodeKind::Outcome | crate::NodeKind::Interpretation | crate::NodeKind::Question
        | crate::NodeKind::Verify | crate::NodeKind::Synthesis) {
        write_review(&mut receipt, project, Some(kind));
    }
    (!receipt.is_empty()).then_some(receipt)
}

#[cfg(feature = "self-model")]
fn write_successors(out: &mut String, record: &crate::self_model::SelfRecord, include: impl Fn(crate::self_model::ItemId) -> bool) {
    let pool = record.pool();
    for item in record.items() {
        if !item.id.is_knowledge() || !pool.get(&item.id).is_some_and(|t| t.is_held()) { continue; }
        let mut prior = item.replaces;
        while let Some(old) = prior {
            if include(old) {
                let _ = writeln!(out, "  > {old} → {} @ {}", item.id, item.formed_at);
                let _ = writeln!(out, "    {} · {:?}", item.source, review_excerpt(&item.text));
            }
            prior = record.item(old).and_then(|previous| previous.replaces);
        }
    }
}

/// The self part of a Step close receipt: short-term items held until a decision, or,
/// with none, one line on what is worth recording. `None` where the project keeps no self pool.
#[cfg(feature = "self-model")]
pub(crate) fn self_receipt(project: &Project, failed_outcome: bool) -> Option<String> {
    use crate::self_model::Tier;
    let record = project.current_existence().journey().self_record()?;
    // A failed Outcome rarely left a rule (1 of 39 in run 49326581963): its receipt asks once.
    let mut out = match failed_outcome {
        true => text("receipt.self_failed_outcome").to_owned(),
        false => String::new(),
    };
    write_successors(&mut out, record, |old| record.items().iter().any(|item| item.replaces == Some(old)
        && project.current_cycle().steps().current().is_some_and(|step| item.formed_at == project.current_cycle().step_ref(step))));
    let short: Vec<_> = record.pool().into_iter().filter(|(_, tier)| *tier == Tier::Short).map(|(id, _)| id).collect();
    if short.is_empty() {
        out.push_str(text("receipt.self_empty"));
        return Some(out);
    }
    out.push_str(&tr!("receipt.self_short", ids = short.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")));
    for id in short { out.push_str(&self_line(record, id)); }
    Some(out)
}

/// The self axis (format 12–15): long-term and short-term items with their sources, and the relations.
///
/// Forgotten and replaced items are not listed — only counted. The projection judges nothing: items
/// whose sources disagree are both shown as recorded.
#[cfg(feature = "self-model")]
fn write_self(out: &mut String, project: &Project) {
    use crate::self_model::Tier;
    let existence = project.current_existence();
    let Some(record) = existence.journey().self_record() else { return };
    out.push_str(&tr!("ctx.self_head", existence = existence.id(), journey = existence.current_journey()));
    let pool = record.pool();
    let line = |id: crate::self_model::ItemId| self_line(record, id);
    let of = |tier: Tier| pool.iter().filter(move |(_, t)| **t == tier).map(|(id, _)| *id);
    out.push_str(text("ctx.self_long"));
    let long: Vec<_> = of(Tier::Long).collect();
    if long.is_empty() { out.push_str(text("ctx.self_none")); }
    for id in long { out.push_str(&line(id)); }
    let short: Vec<_> = of(Tier::Short).collect();
    out.push_str(text("ctx.self_short"));
    if short.is_empty() { out.push_str(text("ctx.self_none")); }
    for id in &short { out.push_str(&line(*id)); }
    if !record.relations().is_empty() {
        out.push_str(text("ctx.self_relations"));
        for relation in record.relations() {
            out.push_str(&format!("  {} {} — {}\n", relation.id, relation.with, indent_more(&relation.description)));
        }
    }
    let released = pool.values().filter(|tier| !tier.is_held()).count();
    if released > 0 {
        out.push_str(&tr!("ctx.self_released", count = released));
    }
    let answer = short.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
    if !project.current_chain().is_some_and(|c| c.is_closed()) { write_review(out, project, None); }
    out.push_str(&tr!("ctx.self_how", short = if answer.is_empty() { "-".to_owned() } else { answer }));
}

/// 마지막으로 끝난 약속과 그 결과 — 종료 결과를 기록하는 형식에서만 적는다.
///
/// 응답을 잃은 닫기 요청을 다시 보내기 전에 **저장된 이력으로** 확정 여부를 판단하는 자리다.
/// 지나온 약속을 전부 펼치지 않는다 — 마지막 하나면 방금 요청이 확정됐는지 알 수 있다.
fn write_last_ended(out: &mut String, project: &Project) {
    if !project.records_end_results() {
        return;
    }
    if let Some(ended) = project.current_existence().journey().last_ended_will() {
        out.push_str(&tr!("ctx.last_ended", will = ended.will().id(), target = ended.will().target(),
            result = end_result_label(ended.result())));
    }
}

/// 여러 줄로 적힌 값이 다음 항목처럼 보이지 않게.
fn indent_more(value: &str) -> String {
    value.replace('\n', "\n    ")
}

/// 지금 할 수 있는 것들 — **판정을 여기서 새로 쓰지 않는다.**
///
/// 실행하는 그 자리에게 묻는다([`Cycles::openable_here`]·[`Cycles::can_close`]·
/// [`Cycles::why_not_open_child`]). 안내와 실행이 갈리면 안내를 믿은 Agent 가 한 번
/// 실패하고서야 옳은 수를 알게 된다(실사용 보고 #123).
///
/// `gil status` 와 `gil context` 가 **같은 이 함수**를 읽는다. 두 자리에 적으면 한쪽이 낡는다.
pub fn next_moves(cycles: &Cycles) -> String {
    moves(cycles, cycles.current().openable_here())
}

/// [`next_moves`] 와 같은 안내를 **종료 이력의 규칙까지 반영해서** 적는다.
///
/// Cycle 의 문법만으로는 미달성 실험의 「새 가설 금지」를 알 수 없다. 프로젝트를 쥔 자리
/// (`gil status`·`gil context`)는 이 문을 쓴다.
pub fn next_moves_of(project: &Project) -> String {
    let cycle = project.cycles().current();
    let open = cycle.step_now_open().and_then(|at| cycle.steps().node(at));
    if open.is_some_and(|node| node.kind == NodeKind::Synthesis)
        && let Some(action) = plan_next_call(project, NodeKind::Synthesis)
    {
        return format!("{}: {action}\n", text("moves.next"));
    }
    moves(project.cycles(), project.openable_here())
}

fn moves(cycles: &Cycles, openable: Vec<NodeKind>) -> String {
    let cycle = cycles.current();

    if !cycle.is_closed() {
        let here = cycle.steps().current().and_then(|id| cycle.steps().node(id));
        if here.is_some_and(|node| !node.is_closed()) {
            return text("moves.close_here").to_string();
        }

        let mut out = String::new();
        let names: Vec<&str> = openable.iter().map(|kind| kind.as_str()).collect();
        if !names.is_empty() {
            out.push_str(&tr!("moves.openable", names = names.join(", ")));
        }
        if cycle.can_close() {
            let lead = match names.is_empty() {
                true => text("moves.next"),
                false => text("moves.or"),
            };
            out.push_str(&tr!("moves.close_cycle", lead = lead));
        }
        if out.is_empty() {
            out.push_str(text("moves.nothing"));
        }
        return out;
    }

    // **되돌아온 자리** — 여기서 할 일은 하나뿐이다.
    if let Some(from) = cycles.pending_revisit() {
        return tr!("moves.revisited", from = from.to_ref());
    }

    // 닫힌 Cycle 이 되돌아가겠다고 적었는가 — **밟아 보고 답한다.**
    if cycles.can_revisit() {
        if cfg!(feature = "product-safety") {
            return text("moves.revisit_product").into();
        }
        return tr!("moves.revisit_dev", cycle = cycle.id());
    }

    // 닫힌 Cycle — 적어 둔 방향을 밟을 수 있는가.
    match cycles.why_not_open_child() {
        None => tr!("moves.open_next", cycle = cycle.id()),
        Some(why) => tr!("moves.blocked", why = why),
    }
}

/// 지금 무언가를 닫으려면 무엇이 있어야 하는가 — **명세에서 그대로 읽는다.**
///
/// 칸의 목록도, 값의 제약도 여기 옮겨 적지 않는다. `gil-spec.yaml` 이 자라면 이 절도 함께
/// 자란다 — 옮겨 적으면 명세가 바뀐 날부터 새 세션이 낡은 규칙을 받는다.
fn write_rules_here(out: &mut String, project: &Project) {
    let cycles = project.cycles();
    let cycle = cycles.current();
    if cycle.is_closed() {
        // 닫힌 Cycle 에서는 아무 Report 도 쓰지 않는다. 다음 수는 Cycle 을 여는 것이고,
        // 그것은 바로 위 절이 이미 말했다.
        return;
    }

    let walk = cycle.steps();
    let here = walk.current().and_then(|id| walk.node(id));

    // 계약을 읽는 자리는 하나다([`CloseContract`]) — Receipt·help·거절과 같은 것을 본다.
    let mut blocks: Vec<CloseContract> = Vec::new();
    match here.filter(|node| !node.is_closed()) {
        // 열려 있는 자리가 있으면 지금 필요한 규칙은 그 자리를 닫는 규칙 하나뿐이다.
        Some(node) => blocks.extend(cycle.step_contract(node.id, node.kind)),
        None => {
            for kind in project.openable_here() {
                blocks.extend(cycle.contract_of_kind(kind));
            }
            if cycle.can_close() {
                blocks.extend(cycle.close_contract());
            }
        }
    }

    if blocks.is_empty() {
        return;
    }
    out.push_str(text("ctx.rules_head"));
    for (index, contract) in blocks.into_iter().enumerate() {
        // 블록은 빈 줄로 갈린다 — 색에 기대지 않고 눈으로 갈려야 한다.
        if index > 0 {
            out.push('\n');
        }
        let _ = writeln!(out, "{}", contract.subject());
        out.push_str(&contract.constraints("  "));
        if let Some(node) = here.filter(|node| !node.is_closed()) {
            crate::command::write_extra_fields(out, &contract, node.kind, project);
        }
    }
}

/// Report 를 쓰는 원칙.
///
/// 문법이 판정하지 못하는 **의미의 불변식**이라 `gil-spec.yaml` 에 없다
/// (GIL Specification v0.1 「Report 작성 불변식」이 원본이고, 여기는 그 요약이다).
/// 새 세션에는 이것이 필요하다 — 없이 걸은 실제 dogfood 가 정의되지 않은 내부 단계명
/// `S1` 을 Report 에 남겼고, 그 Cycle 에 없던 사람은 그 Report 를 읽지 못했다.
fn write_report_principles(out: &mut String) {
    out.push_str(text("ctx.report_principles"));
}

// ── 명세에서 읽어 오는 것들 ────────────────────────────────────────────────

/// 이전 Cycle 절이 원본에서 읽어 오는 칸의 이름 — `gil-spec.yaml` 이 부르는 그대로.
use crate::report::field::{
    HANDOFF_SUMMARY, NEXT_ACTION, NEXT_REASON, PROBLEM, SUCCESS_CONDITION, VERDICT,
};

fn step_close_requires(rules: &RuleSet, cycle: CycleKind, kind: NodeKind) -> Vec<String> {
    rules
        .rules(cycle, kind)
        .map(|rules| rules.close_requires.clone())
        .unwrap_or_default()
}

fn cycle_close_requires(cycle: &Cycle) -> Vec<String> {
    cycle
        .rules()
        .cycle_rules(cycle.kind())
        .map(|rules| rules.close_requires.clone())
        .unwrap_or_default()
}

// ── Report 를 적는 꼴 ──────────────────────────────────────────────────────

/// Report 의 칸들을 **명세가 정한 순서**로, 그 뒤에 명세가 모르는 칸을 이어서.
///
/// 이름을 사람의 말로 옮기지 않는다 — 이 글의 독자는 이 칸 이름 그대로 다음 Report 를
/// 적어야 하는 Agent 다(사람의 말로 읽는 것은 `gil story` 의 몫이다).
fn write_report_fields(out: &mut String, declared: &[String], report: &Report, indent: &str) {
    let extra: Vec<&str> = report
        .field_names()
        .filter(|name| !declared.iter().any(|field| field == name))
        .collect();

    for field in declared.iter().map(String::as_str).chain(extra) {
        let Some(value) = report.get(field) else {
            continue;
        };
        match value.contains('\n') {
            // 여러 줄은 이름만 두고 아래로 들여쓴다 — 어디까지가 한 칸의 값인지 눈으로 갈린다.
            true => {
                let _ = writeln!(out, "{indent}{field}:");
                for line in value.lines() {
                    let _ = writeln!(out, "{indent}  {line}");
                }
            }
            false => {
                let _ = writeln!(out, "{indent}{field}: {value}");
            }
        }
    }
}

// ── 승인 계획 프로필의 다음 호출 — Core 의 합성 fixture 로 잰다 ──────────────
//
// Monitor 버튼 응답은 `decide_plan` 의 합성 입력이며 실제 사람의 승인 증거가 아니다.
#[cfg(all(test, feature = "approved-plan"))]
mod plan_guidance_tests {
    use super::*;
    use crate::approved_plan::{Decision, tests::synthesis};
    use crate::plan_test_helpers as h;

    fn first_line(project: &Project) -> String {
        let told = context(project);
        let (_, rest) = told.split_once("[지금 바로 할 호출]\n").expect("첫 블록이 없다");
        rest.lines().next().unwrap().to_string()
    }
    fn says(project: &Project, must: &[&str], must_not: &[&str]) {
        let line = first_line(project);
        for m in must { assert!(line.contains(m), "{m:?} 가 없다: {line}"); }
        for n in must_not { assert!(!line.contains(n), "{n:?} 를 제안했다: {line}"); }
    }
    fn close_interview_after_approval(p: &mut Project, approved: crate::approved_plan::Proposal) {
        let target = approved.synthesis_ref.clone();
        p.close_action_step(approved.report().unwrap()).unwrap();
        says(p, &["gil_open(kind: outcome)", "gil_plan_propose를 반복하지 않는다"], &["gil_plan_propose로", "gil_close"]);
        let outcome = h::opened(p, NodeKind::Outcome);
        p.close_action_step(h::full_report(p.current_cycle().rules(), CycleKind::Interview, NodeKind::Outcome).with("synthesis_ref", target)).unwrap();
        says(p, &["Interview Cycle은 아직 열려 있다", "gil_close"], &["gil_open(kind: experiment)"]);
        p.close_cycle(h::cycle_report(p.current_cycle(), "success", h::step_id(p, outcome)).with("next_direction.action", "open_child")).unwrap();
    }

    #[test]
    fn synthesis_waits_for_the_monitor_button_and_follows_the_recorded_decision() {
        let mut p = crate::approved_plan::tests::project();
        let draft = synthesis(&mut p, &["A", "B"]);
        says(&p, &["gil_plan_propose({project_root, draft:{scope, items, synthesis}})", "scope 5칸", "draft.synthesis.exploration_checklist", "draft.synthesis.chain_verdict", "approved · plan_revision · plan_digest는 적지 않는다"], &["approved: yes", "gil_close"]);
        let first = p.propose_plan(draft.clone()).unwrap();
        says(&p, &["제안 판 1", "Monitor 버튼 응답을 기다린다", "턴을 끝내고"], &["gil_close", "gil_plan_propose", "조사를 시작"]);
        // 승인 후 제안을 고치면 새 판이다 — 이전 승인은 재사용되지 않는다.
        p.decide_plan(first.revision, &first.digest, Decision::Approve).unwrap();
        says(&p, &["제안 판 1이(가) 승인됐다", "close_report를 그대로 gil_close", "다시 묻지 않는다"], &["gil_plan_propose"]);
        let mut edited = draft.clone();
        edited.scope.goal = "Edited".into();
        let second = p.propose_plan(edited).unwrap();
        says(&p, &["제안 판 2", "Monitor 버튼 응답을 기다린다"], &["승인됐다", "close_report"]);
        p.decide_plan(second.revision, &second.digest, Decision::RequestChanges).unwrap();
        says(&p, &["수정 요청", "approved: no", "다음 Question", "이전 승인은 재사용하지 않는다"], &["gil_open(kind: outcome)"]);
    }

    #[test]
    fn approved_interview_binds_the_first_pending_item_and_verify_separates_plan_from_evidence() {
        let mut p = crate::approved_plan::tests::project();
        let draft = synthesis(&mut p, &["A", "B"]);
        let proposal = p.propose_plan(draft).unwrap();
        let approved = p.decide_plan(proposal.revision, &proposal.digest, Decision::Approve).unwrap();
        close_interview_after_approval(&mut p, approved);
        says(&p, &["승인 판 1", "다음 항목 A", "gil_open(kind: experiment)", "Question A"], &["gil_start", "gil_plan_propose"]);
        p.open_child_cycle(CycleKind::Experiment).unwrap();
        says(&p, &["gil_open(kind: define)"], &["plan_document"]);
        h::up_to_verify(&mut p);
        says(&p, &["bytes 그대로", "plan_document", "evidence_files", "계획 문서만으로는 닫히지 않는다"], &["gil_open"]);
        let told = context(&p);
        assert!(told.contains("승인 계획 프로필") && told.contains("이번 Experiment: A"), "{told}");
    }

    /// R4 — a preserved re-interview request is announced, but the first line still names the
    /// call Core will actually accept at each position (Hypothesis, Verify, …, Cycle Report).
    #[test]
    fn a_reinterview_request_is_preserved_without_hiding_the_legal_next_call() {
        let mut p = crate::approved_plan::tests::project();
        let draft = synthesis(&mut p, &["A", "B"]);
        let proposal = p.propose_plan(draft).unwrap();
        let approved = p.decide_plan(proposal.revision, &proposal.digest, Decision::Approve).unwrap();
        close_interview_after_approval(&mut p, approved);
        p.open_child_cycle(CycleKind::Experiment).unwrap();
        h::opened(&mut p, NodeKind::Define);
        p.request_plan_interview("scope changed".into()).unwrap();
        // Open Define: its own close is the call; the request is a notice, not a replacement.
        says(&p, &["열린 Define", "gil_close", "재인터뷰 요청이 보존"], &["gil_open(kind: interview)", "gil_open(kind: experiment)", "Cycle을 사실대로 닫는다"]);
        p.close_action_step(h::full_report(p.current_cycle().rules(), CycleKind::Experiment, NodeKind::Define)).unwrap();
        assert!(!p.current_cycle().can_close());
        assert_eq!(p.current_cycle().openable_here(), vec![NodeKind::Hypothesis]);
        says(&p, &["gil_open(kind: hypothesis)", "재인터뷰 요청이 보존"], &["gil_open(kind: interview)", "Cycle Report", "Cycle을 사실대로 닫는다"]);
        h::walked(&mut p, NodeKind::Hypothesis);
        says(&p, &["gil_open(kind: verify)", "재인터뷰 요청이 보존"], &["gil_open(kind: interview)", "Cycle Report"]);
        h::opened(&mut p, NodeKind::Verify);
        says(&p, &["열린 Verify", "plan_document", "evidence_files", "재인터뷰 요청이 보존"], &["gil_open"]);
        p.close_verify_step(h::full_report(p.current_cycle().rules(), CycleKind::Experiment, NodeKind::Verify), h::first_world()).unwrap();
        says(&p, &["gil_open(kind: analysis)", "재인터뷰 요청이 보존"], &["Cycle Report", "gil_open(kind: interview)"]);
        h::walked(&mut p, NodeKind::Analysis);
        h::walked(&mut p, NodeKind::Outcome);
        // Only now can the Cycle close — and only now is that the advice.
        assert!(p.current_cycle().can_close());
        says(&p, &["Experiment Cycle은 아직 열려 있다", "gil_close로 Cycle Report", "재인터뷰 요청이 보존"], &["gil_open"]);
        let last = p.current_cycle().steps().current().unwrap();
        p.close_cycle(h::cycle_report(p.current_cycle(), "success", last).with("next_direction.action", "open_child")).unwrap();
        says(&p, &["gil_open(kind: interview)", "다시 승인받는다"], &["gil_open(kind: experiment)"]);
        let told = context(&p);
        assert!(told.contains("보존된 재인터뷰 요청"), "{told}");
        assert!(!told.contains("현재 Cycle을 사실대로 닫은 후"), "the body still tells the model to close the Cycle first:\n{told}");
    }

    /// After the last approved item, the Chain still needs a Closing Interview and a Chain Report —
    /// chat alone is never the completion.
    #[test]
    fn all_items_executed_leads_to_a_closing_interview_not_a_chat_report() {
        let mut p = crate::approved_plan::tests::project();
        let draft = synthesis(&mut p, &["A"]);
        let proposal = p.propose_plan(draft).unwrap();
        let approved = p.decide_plan(proposal.revision, &proposal.digest, Decision::Approve).unwrap();
        close_interview_after_approval(&mut p, approved);
        p.open_child_cycle(CycleKind::Experiment).unwrap();
        for kind in [NodeKind::Define, NodeKind::Hypothesis] { h::walked(&mut p, kind); }
        h::opened(&mut p, NodeKind::Verify);
        p.close_verify_step(h::full_report(p.current_cycle().rules(), CycleKind::Experiment, NodeKind::Verify), h::first_world()).unwrap();
        for kind in [NodeKind::Analysis, NodeKind::Outcome] { h::walked(&mut p, kind); }
        let last = p.current_cycle().steps().current().unwrap();
        p.close_cycle(h::cycle_report(p.current_cycle(), "success", last).with("next_direction.action", "open_child")).unwrap();
        assert!(p.approved_plan().unwrap().pending(p.current_chain().unwrap()).is_empty());
        says(&p, &["모두 실행했다", "gil_open(kind: interview)", "Closing Interview", "Chain Report", "채팅 보고만으로", "결과물을 먼저 보여 준다", "종료 여부를 묻는다"], &["gil_open(kind: experiment)", "완료 보고는 사용자에게 한다"]);
        // The Closing Interview's own Question keeps saying it, so a new session that opens it still shows the result first.
        p.open_child_cycle(CycleKind::Interview).unwrap();
        h::opened(&mut p, NodeKind::Question);
        says(&p, &["열린 Question", "결과물을 먼저 보여 준다"], &["gil_open(kind: experiment)"]);
    }

    #[test]
    fn a_plan_project_without_an_active_plan_is_sent_to_interview_not_experiment() {
        let mut p = crate::approved_plan::tests::project();
        // Synthesis 를 승인 없이 닫을 수 없으므로 Interview 는 열린 채 Question 으로 돌아간다.
        let draft = synthesis(&mut p, &["A"]);
        let proposal = p.propose_plan(draft).unwrap();
        p.decide_plan(proposal.revision, &proposal.digest, Decision::RequestChanges).unwrap();
        p.close_action_step(proposal.report().unwrap_or_else(|_| p.approved_plan().unwrap().current(&p).unwrap().report().unwrap())).unwrap();
        let line = first_line(&p);
        assert!(line.contains("gil_open") && line.contains("question"), "{line}");
        assert!(!line.contains("experiment"), "{line}");
    }
}

#[cfg(all(test, feature = "self-model"))]
#[test]
fn correction_history_is_not_new_support() {
    let claims = review_claims("Lead signal | knowledge:K2 step:C1/S1\nRecheck knowledge:K2 | evidence/check.json | disagree\nMention Knowledge:K2 | old scope\nActual support knowledge:K8");
    assert_eq!(claims, "Actual support knowledge:K8");
    assert!(review_claims("Lead knowledge:K2").contains("knowledge:K2"));
}

#[cfg(all(test, feature = "self-model"))]
#[test]
fn correction_reaches_analysis_through_measurement() {
    let mut graph = ReviewGraph::default();
    graph.sources("step:C1/S3", Some("step:C1/S2".into()), "");
    graph.sources("step:C1/S4", Some("step:C1/S3".into()), "");
    graph.sources("step:C2/S2", None, "based on step:C1/S4");
    let roots = ["step:C1/S2".to_owned()].into();
    assert!(graph.downstream(&roots).contains("step:C2/S2"));
}

#[cfg(all(test, feature = "self-model"))]
#[test]
fn v28_reopening_retains_prior_switch_and_scope() {
    let mut open = OpenQuestions::default();
    open.observe("step:C5/S4", "Resolve mix | open | both | opposite signs | labels");
    open.observe("step:C6/S4", "Resolve mix | open | subset | boundary | unchanged");
    let history = &open.0["mix"].1;
    assert!(history.contains("opposite signs") && history.contains("step:C5/S4"));
    assert!(history.contains("boundary"));
}

#[cfg(all(test, feature = "self-model"))]
#[test]
fn v28_bare_citation_is_a_review_candidate_only() {
    assert_eq!(review_candidates("K2, K3. xK4 K5x memory:M2").count(), 2);
    assert_eq!(knowledge_mentions(&review_claims("Mention knowledge:K2 | historical")).count(), 0);
}
