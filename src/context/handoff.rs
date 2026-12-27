//! Rebuild agent-only notes from the selected path. No extra state or plan fields.
use super::*;

fn applies(line: &str, item: &crate::approved_plan::Item) -> bool {
    let major = crate::approved_plan::major_of(&item.part_of);
    let Some((tag, _)) = line
        .trim_start()
        .strip_prefix('[')
        .and_then(|s| s.split_once(']'))
    else {
        return true;
    };
    if let Some(ids) = tag.strip_prefix("goal:") {
        return ids.split(',').any(|id| id.trim() == major);
    }
    if let Some(ids) = tag.strip_prefix("item:") {
        return ids.split(',').any(|id| id.trim() == item.id);
    }
    true
}

pub(crate) fn write(out: &mut String, project: &Project, kind: NodeKind) {
    if !project.world_first() {
        return;
    }
    let cycles = project.cycles();
    let current = cycles.current();
    if current.approved_chain_verdict().is_some()
        || project.current_chain().is_some_and(|c| c.is_closed())
    {
        return;
    }
    let selecting = current.is_closed() && project.plan_approved_in_chain();
    let defining = current.kind() == CycleKind::Experiment && !current.is_closed();
    if matches!(kind, NodeKind::Interpretation | NodeKind::Synthesis) {
        out.push_str(text("handoff.origin"));
    }
    if defining
        && matches!(
            kind,
            NodeKind::Hypothesis | NodeKind::Analysis | NodeKind::Outcome
        )
    {
        if let Some(define) = current.define() {
            for field in [PROBLEM, SUCCESS_CONDITION] {
                if let Some(value) = define.get(field) {
                    let _ = writeln!(
                        out,
                        "  > Define.{field} = {}",
                        value.replace('\n', "\n  > ")
                    );
                }
            }
        }
        out.push_str(text("handoff.judge"));
    }
    match (current.kind(), kind) {
        _ if selecting => out.push_str(text("handoff.select")),
        (CycleKind::Survey, NodeKind::Interpretation) => {}
        (CycleKind::Interview, NodeKind::Question) => {}
        (CycleKind::Interview, NodeKind::CycleEntry) if !project.plan_approved_in_chain() => {}
        (CycleKind::Interview, NodeKind::Interpretation | NodeKind::Synthesis) => {
            out.push_str(text("handoff.plan"))
        }
        (
            CycleKind::Explore,
            NodeKind::CycleEntry | NodeKind::Analysis | NodeKind::Verify | NodeKind::Outcome,
        ) => out.push_str(text("handoff.observe")),
        _ if defining && kind == NodeKind::Define => out.push_str(text("handoff.define")),
        _ if defining => {}
        _ => return,
    }
    let item = project.current_plan_item().filter(|_| defining);
    // The open receipt and the context requirement list already include the parent pair.
    let active = project
        .approved_plan()
        .zip(project.current_chain())
        .and_then(|(plan, chain)| plan.active(chain));

    if (selecting || kind == NodeKind::Define)
        && let Some(plan) = active
    {
        let scope = &plan.draft.scope;
        let _ = writeln!(
            out,
            "  > scope.constraints = {:?} / success_criteria = {:?}",
            scope.constraints, scope.success_criteria
        );
    }
    for cycle in cycles.lineage(cycles.current_id()).unwrap_or_default() {
        let fields: &[&str] = match cycle.kind() {
            CycleKind::Survey
                if matches!(current.kind(), CycleKind::Explore | CycleKind::Survey) =>
            {
                &[
                    "question",
                    "response",
                    "told_given",
                    "real_input",
                    "judged_by",
                    "reference",
                    "look_first",
                    "keep_out",
                    "deadline",
                    "user_unknown",
                ]
            }
            CycleKind::Explore if (!defining && !selecting) || kind == NodeKind::Define => &[
                "input_kinds",
                "not_seen",
                "ran",
                "measure",
                "by_answer",
                "told_vs_seen",
                "cannot_be_seen",
                "unanswered",
            ],
            CycleKind::Interview
                if defining
                    || selecting
                    || (cycle.id() == current.id()
                        && matches!(kind, NodeKind::Interpretation | NodeKind::Synthesis)) =>
            {
                &[
                    "question",
                    "response",
                    "anti_goals",
                    "edge_cases",
                    "hardest",
                    "not_observable_here",
                    "checks_itself",
                    "unresolved",
                ]
            }
            _ => continue,
        };
        let Some(here) = cycle.steps().current() else {
            continue;
        };
        for node in cycle.steps().lineage(here).unwrap_or_default() {
            let Some(report) = node.report.as_ref() else {
                continue;
            };
            let source = cycle.step_ref(node.id).to_string();
            if cycle.kind() == CycleKind::Explore {
                if node.kind != NodeKind::Analysis {
                    continue;
                }
            } else {
                if node.kind != NodeKind::Interpretation
                    && !(node.kind == NodeKind::Question && !defining && !selecting)
                {
                    continue;
                }
                if (defining || selecting)
                    && !active
                        .and_then(|p| p.draft.synthesis.get("basis_refs"))
                        .is_some_and(|s| s.split_whitespace().any(|r| r == source))
                {
                    continue;
                }
            }
            let mut seen = BTreeSet::new();
            for field in fields {
                // Per-answer detail belongs with observation and planning, not every Define.
                if defining && *field == "by_answer" {
                    continue;
                }
                let Some(value) = report.get(field) else {
                    continue;
                };
                if node.kind == NodeKind::Question {
                    let _ = writeln!(out, "  > {source} {field} = {value:?}");
                    continue;
                }
                for line in value.lines().map(str::trim).filter(|s| {
                    !s.is_empty() && (*field == "not_seen" || !s.eq_ignore_ascii_case("none"))
                }) {
                    if item.is_some_and(|i| !applies(line.trim_start_matches("- "), i)) {
                        continue;
                    }
                    if !seen.insert((*field, line.to_owned())) {
                        continue;
                    }
                    let _ = writeln!(out, "  > {source} {field} = {line}");
                }
            }
        }
    }
}

#[test]
fn scope_is_exact_shared_or_common() {
    let mut item = crate::approved_plan::Item {
        id: "R1".into(),
        part_of: "M1 > samples".into(),
        question: String::new(),
        done_when: String::new(),
        source: String::new(),
        command: String::new(),
    };
    for note in ["[goal:M1] x", "[item:R1,R2] y", "common", "[sample] z"] {
        assert!(applies(note, &item));
    }
    assert!(!applies("[item:R10] x", &item));
    item.id = "R2".into();
    item.part_of = "M2".into();
    assert!(!applies("[goal:M1] x", &item));
    assert!(applies("[item:R1,R2] y", &item));
}

// Presentation only. Never alter the evidence contract based on a phrase.
pub(crate) fn static_output(runtime: &str, running: &str) -> bool {
    let runtime = runtime.trim().to_ascii_lowercase();
    crate::approved_plan::said_none(running).is_some()
        && (crate::approved_plan::said_none(&runtime).is_some()
            || [
                "static files",
                "static results",
                "static outputs",
                "정적 파일",
                "静的ファイル",
                "静态文件",
                "靜態檔案",
            ]
            .iter()
            .any(|term| runtime.contains(term))
                && ![
                    "not ",
                    "process",
                    "server",
                    "service",
                    "프로세스",
                    "아니",
                    "아닌",
                    "非",
                ]
                .iter()
                .any(|term| runtime.contains(term)))
}

#[test]
fn runtime_advice_requires_a_process() {
    assert!(static_output("none", "none"));
    assert!(static_output(
        "External evaluator reads static results and compares against hidden labels and stresses.",
        "none"
    ));
    assert!(!static_output("Python process calls the solution", "none"));
    assert!(!static_output("none", "service: browser"));
    assert!(!static_output("not static results", "none"));
}
