//! New writes must leave inspectable evidence in the observed world. Old records remain readable.
//! This is the filesystem transaction boundary shared by CLI, ordinary MCP and typed visual MCP.
use super::*;
use std::collections::BTreeSet;

fn refused(reason: impl Into<String>) -> SessionError {
    SessionError::Evidence(reason.into())
}

impl ProjectSession {
    pub(super) fn require_verify_evidence(
        &self, report: &Report, world: &artifact::ManifestAddress,
    ) -> Result<(), SessionError> {
        for field in ["execution", "result"] {
            if report.get(field).is_none_or(|s| s.trim().is_empty()) {
                return Err(refused(crate::tr!("evidence.field_required", field = field)));
            }
        }
        // Exploration contract: a Verify says what it ran and what that showed. The Core cannot check
        // that either is true; it makes the Analysis answer against a stated observation.
        #[cfg(feature = "approved-plan")]
        if self.project.exploration_contract() {
            for field in ["command", "observed"] {
                if report.get(field).is_none_or(|s| s.trim().is_empty()) {
                    return Err(refused(crate::tr!("evidence.verify_ran", field = field)));
                }
            }
        }
        let declared = report.get("evidence_files").unwrap_or("");
        let mut paths = BTreeSet::new();
        // A markdown list of paths names the paths: "- evidence/a.md" was read as a file named
        // "- evidence/a.md", and the refusal told the agent to write output over that name (2026-12-01).
        for line in crate::visual_report::evidence_paths(declared) {
            let path = crate::visual_report::file::relative(line)
                .map_err(|_| refused(crate::locale::text("evidence.paths_shape")))?;
            if !paths.insert(path) || paths.len() > 32 {
                return Err(refused(crate::locale::text("evidence.paths_count")));
            }
        }
        if paths.is_empty() {
            return Err(refused(crate::locale::text("evidence.files_required")));
        }
        let objects = self.store()?;
        let found = objects.read_manifest(world)
            .map_err(|e| SessionError::Object { said: e.to_string() })?;
        let baseline = self.project.world_snapshot();
        let address = self.project.world_manifest(baseline)
            .ok_or(SessionError::UnknownWorld { world: baseline })?;
        let before = objects.read_manifest(address)
            .map_err(|e| SessionError::Manifest { world: baseline, said: e.to_string() })?;
        let empty = artifact::digest_of(std::io::empty()).expect("empty reader");
        let plan_path = if let Some(document) = self.project.plan_document() {
            let path = crate::visual_report::file::relative(report.get("plan_document").unwrap_or(""))
                .map_err(|_| refused(crate::locale::text("evidence.plan_path")))?;
            let expected = artifact::digest_of(std::io::Cursor::new(document.as_bytes())).expect("document bytes");
            if found.get(&path) != Some(&expected) { return Err(refused(crate::locale::text("evidence.plan_mismatch"))); }
            Some(path)
        } else { None };
        let declared_paths: BTreeSet<String> = paths.iter().map(ToString::to_string).collect();
        let mut fresh = false;
        for path in paths {
            let digest = found.get(&path)
                .ok_or_else(|| refused(crate::tr!("evidence.not_in_snapshot", path = path)))?;
            if digest == &empty { return Err(refused(crate::tr!("evidence.empty_file", path = path))); }
            fresh |= plan_path.as_ref() != Some(&path) && before.get(&path) != Some(digest);
        }
        if !fresh {
            return Err(refused(crate::locale::text("evidence.not_fresh")));
        }
        // An Explore reads the world and leaves it as it was: what this Verify changed is its
        // declared evidence and nothing else. Nothing is put back; the model moves or removes
        // what it wrote and closes again.
        if self.project.current_cycle().kind() == CycleKind::Explore {
            let mut changed: Vec<String> = found.paths().filter(|path| before.get(path) != found.get(path))
                .chain(before.paths().filter(|path| found.get(path).is_none()))
                .map(ToString::to_string)
                .filter(|path| !declared_paths.contains(path) && plan_path.as_ref().map(ToString::to_string).as_ref() != Some(path))
                .collect();
            changed.sort();
            changed.dedup();
            if !changed.is_empty() {
                changed.truncate(12);
                return Err(refused(crate::tr!("evidence.explore_changed_world", paths = changed.join(", "))));
            }
        }
        Ok(())
    }

    /// These references are structural facts, not invented learning or retrospective reports.
    pub(super) fn link_learning(&self, mut report: Report) -> Result<Report, SessionError> {
        let cycle = self.project.current_cycle();
        let Some(here) = cycle.step_now_open() else { return Ok(report); };
        let node = cycle.steps().node(here).expect("open step");
        // Check new writes here so older Reports remain readable. The grammar reports absent fields.
        let required_text: &[&str] = match node.kind {
            NodeKind::Question => &["response"],
            NodeKind::Synthesis => &["statement"],
            NodeKind::Define => &["problem", "success_condition"],
            NodeKind::Hypothesis => &["hypothesis"],
            _ => &[],
        };
        for &field in required_text {
            if report.get(field).is_some_and(|value| value.trim().is_empty()) {
                return Err(SessionError::Action(ActionError::Cycle(crate::CycleError::Grammar(
                    crate::GrammarError::EmptyReportField { subject: crate::Subject::Step(node.kind), field: field.into() },
                ))));
            }
        }
        // Exploration contract: the Interview that draws the first plan lays the work out from the
        // top before anything is listed. Its Interpretation names the major problems (each with
        // what judges it), what would make the work a failure although it runs, the inputs and
        // conditions the request implies without spelling out, the part most likely to fail, and
        // what cannot be observed here together with how the means to observe it will be made.
        // A plan drawn straight from the request listed what was easy to check and left out what
        // the work is judged by (2026-11-27).
        // An answer is what the user said to this question. Closing Questions were closed with the
        // words of an earlier reply, once before the reply came and once with nothing sent at all
        // (2026-12-08). The same words are refused until the report says the user said them again.
        #[cfg(feature = "world-cycles")]
        if node.kind == NodeKind::Question && report.get("said_again").is_none_or(|said| said.trim().is_empty()) {
            let words = |said: &str| said.split_whitespace().collect::<Vec<_>>().join(" ");
            let now = report.get("response").map(words).unwrap_or_default();
            if !now.is_empty() {
                for earlier in self.project.cycles().nodes() {
                    for step in earlier.steps().nodes() {
                        if step.kind != NodeKind::Question { continue; }
                        let Some(before) = step.report.as_ref().and_then(|report| report.get("response")) else { continue; };
                        if words(before) == now {
                            return Err(SessionError::Evidence(crate::tr!("evidence.answer_repeats", step = earlier.step_ref(step.id))));
                        }
                    }
                }
            }
        }
        // A Survey defines nothing: the fields that lay the work out belong to the Interview, after
        // the world was looked at. All three first Surveys carried them, written from the request
        // alone before anything was run (2026-12-07).
        if node.kind == NodeKind::Interpretation && cycle.kind() == CycleKind::Survey {
            for field in ["major_problems", "anti_goals", "edge_cases", "hardest", "not_observable_here"] {
                if report.get(field).is_some() {
                    return Err(SessionError::Evidence(crate::tr!("evidence.survey_defines_nothing", field = field)));
                }
            }
        }
        #[cfg(feature = "approved-plan")]
        if node.kind == NodeKind::Interpretation && cycle.kind() == CycleKind::Interview && self.project.exploration_contract() && !self.project.plan_approved_in_chain() {
            for field in ["major_problems", "anti_goals", "edge_cases", "hardest", "not_observable_here"] {
                if report.get(field).is_none_or(|value| value.trim().is_empty()) {
                    return Err(SessionError::Evidence(crate::tr!("evidence.interpretation_field", field = field)));
                }
            }
            if crate::approved_plan::major_problems(report.get("major_problems").unwrap_or("")).is_empty() {
                return Err(SessionError::Evidence(crate::locale::text("evidence.major_problems_shape").into()));
            }
        }
        // World-first plan: drawn where the work will be judged. A form was built to post to a
        // server the judge never starts, with "nothing running there" already written in the
        // Explore and shown four calls earlier; a solver was fitted to inputs made here and never
        // measured anything on the real one it is handed when it runs (2026-12-08). The first
        // plan's Interpretation names what must be running where the work is called, and what the
        // work measures on its real input. The Core reads that both are written.
        #[cfg(feature = "world-cycles")]
        if node.kind == NodeKind::Interpretation && cycle.kind() == CycleKind::Interview && !self.project.plan_approved_in_chain()
            && self.project.explored("input_kinds").is_some() {
            for field in ["needs_running", "checks_itself"] {
                if report.get(field).is_none_or(|value| value.trim().is_empty()) {
                    return Err(SessionError::Evidence(crate::tr!("evidence.world_plan_field", field = field)));
                }
            }
            let at_run_time = self.project.explored("only_at_run_time").unwrap_or_default();
            let met_then = !at_run_time.trim().is_empty() && crate::approved_plan::said_none(&at_run_time).is_none();
            if met_then && crate::approved_plan::said_none(report.get("checks_itself").unwrap_or("")).is_some_and(str::is_empty) {
                return Err(SessionError::Evidence(crate::locale::text("evidence.checks_itself_reason").into()));
            }
        }
        // A later Interview of a Chain whose plan still has unsolved problems answers, before
        // anything is proposed, what has not been tried for them; or, when nothing is left to try,
        // why. Closing a Chain as a failure had become the way out while time was left (2026-11-29).
        #[cfg(feature = "approved-plan")]
        if node.kind == NodeKind::Interpretation && cycle.kind() == CycleKind::Interview && self.project.exploration_contract() && self.project.plan_approved_in_chain()
            && !self.project.unsolved_items().is_empty() {
            let untried = report.get("untried").map(str::trim).unwrap_or("");
            if untried.is_empty() {
                return Err(SessionError::Evidence(crate::locale::text("evidence.untried_required").into()));
            }
            // `none — why` carries its own reason; a bare none needs why_nothing_more.
            // A failure the work showed on an item is answered by another way to meet it, never by
            // none: the work saw it unmet, so the grader being out of reach is not what is missing.
            // KS trials closed so over their own failing stand-ins with four hours left (2026-12-01, B5).
            if crate::approved_plan::said_none(untried).is_some() {
                let seen: Vec<String> = self.project.unsolved_items().iter().filter_map(|(item, _)| {
                    // Only a failure on the item's own observation: one seen on an input the work
                    // made is the model's to judge (does the request ask for that input?).
                    let failed = self.project.failures_on_item(&item.id);
                    (!failed.is_empty()).then(|| format!("{} ({})", item.id, failed.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")))
                }).collect();
                if !seen.is_empty() {
                    return Err(SessionError::Evidence(crate::tr!("evidence.none_after_failure", items = seen.join("; "))));
                }
            }
            if crate::approved_plan::said_none(untried).is_some_and(str::is_empty) && report.get("why_nothing_more").is_none_or(|why| why.trim().is_empty()) {
                return Err(SessionError::Evidence(crate::locale::text("evidence.why_nothing_more_required").into()));
            }
        }
        // Every later Interview looks at the work as a whole before the Chain goes on or closes:
        // one check of the whole deliverable on the files as they are, and a word on each path the
        // folder holds outside the record. The Core reads that they are written, not whether the
        // check was good: that is the model's judgment.
        #[cfg(feature = "approved-plan")]
        if node.kind == NodeKind::Interpretation && cycle.kind() == CycleKind::Interview && self.project.exploration_contract() && self.project.plan_approved_in_chain() {
            // When this Interview may close the Chain (nothing unsolved, or nothing more to try), the
            // whole deliverable has been checked on the files as they are: whole_check names the
            // Experiment that did it, and that Experiment's world is the current one. Written as a
            // citation of earlier runs, it caught nothing in nine trials (2026-11-30); a Cycle whose
            // files are the delivered files is something the Core can read.
            // With nothing unsolved, an Interview may still go on: what it names in untried (a whole
            // check to run again, say) becomes a new item. Without that way a whole check that went out
            // of date left no move at all: no close, and no Experiment while the Interview is open
            // (2026-11-30).
            let untried = report.get("untried").map(str::trim).unwrap_or("");
            let closing = crate::approved_plan::said_none(untried).is_some() || (self.project.unsolved_items().is_empty() && untried.is_empty());
            // Before any Experiment closed, no Verify changed the files: there is no whole to check yet.
            let worked = self.project.current_chain().is_some_and(|chain| chain.cycles().nodes().iter()
                .any(|cycle| cycle.kind() == CycleKind::Experiment && cycle.is_closed()));
            if closing && worked {
                let named = report.get("whole_check").unwrap_or("");
                let now = self.project.world_manifest(self.project.world_snapshot()).cloned();
                let refs = crate::approved_plan::cycle_refs(named);
                let cited: Vec<_> = self.project.current_chain().into_iter().flat_map(|chain| chain.cycles().nodes().iter())
                    .filter(|cycle| cycle.kind() == CycleKind::Experiment && cycle.is_closed())
                    .filter(|cycle| refs.contains(&cycle.id().to_ref().to_string()))
                    .collect();
                // Naming no closed Experiment is said as that, not as files that changed since.
                if cited.is_empty() {
                    return Err(SessionError::Evidence(crate::locale::text("evidence.whole_check_unnamed").into()));
                }
                if !cited.iter().any(|cycle| now.is_some() && self.project.world_manifest(cycle.world_snapshot()).cloned() == now) {
                    return Err(SessionError::Evidence(crate::locale::text("evidence.whole_check_required").into()));
                }
            }
            let outside = self.outside_record();
            if !outside.is_empty() && report.get("outside_record").is_none_or(|value| value.trim().is_empty()) {
                return Err(SessionError::Evidence(crate::tr!("evidence.outside_record_required", paths = outside.join(", "))));
            }
        }
        if cycle.kind() != CycleKind::Experiment { return Ok(report); }
        // Each answer the Explore recorded is judged by itself, so a Define that sets a measure
        // names every answer with the input made to give it. A speed check ran twelve pairs that
        // answer no and one copy that answers yes; the judge timed only pairs that answer yes
        // (2026-12-08). The Core reads that every answer has a line, or that none carries a reason.
        #[cfg(feature = "world-cycles")]
        if node.kind == NodeKind::Define {
            let answers = self.project.explored_answers();
            if !answers.is_empty() {
                let said = report.get("by_answer").map(str::trim).unwrap_or("");
                let reasoned_none = crate::approved_plan::said_none(said).is_some_and(|why| !why.is_empty());
                if !reasoned_none {
                    let lines: Vec<String> = said.split(['\n', ';']).map(|line| line.trim().to_lowercase()).collect();
                    let missing: Vec<&str> = answers.iter().map(String::as_str)
                        .filter(|answer| !lines.iter().any(|line| line.starts_with(&answer.to_lowercase()))).collect();
                    if !missing.is_empty() {
                        return Err(refused(crate::tr!("evidence.define_by_answer", missing = missing.join("; "))));
                    }
                }
            }
        }
        // Exploration contract: the Analysis answers the Define's one observation with a boolean,
        // true or false, and an Outcome is a success only when neither answer was false. The Core
        // reads the two declared values; whether they are honest is not something it can check.
        #[cfg(feature = "approved-plan")]
        if self.project.exploration_contract() {
            const ANSWERS: [&str; 2] = ["problem_solved", "success_condition_met"];
            fn plain(value: Option<&str>) -> Option<&str> { value.map(str::trim).filter(|answer| matches!(*answer, "true" | "false" | "unknown")) }
            if node.kind == NodeKind::Analysis {
                for field in ANSWERS {
                    if plain(report.get(field)).is_none() {
                        return Err(refused(crate::tr!("evidence.analysis_yes_no", field = field)));
                    }
                }
                // What the Define's condition asked for and was not seen. Saying that something is
                // unverified and answering true is a contradiction the Core can read.
                let unverified = report.get("unverified").map(str::trim).unwrap_or("");
                if unverified.is_empty() {
                    return Err(refused(crate::locale::text("evidence.unverified_required")));
                }
                // Exactly none. A none qualified by words after it ("none for this Define's fixed
                // benchmark") let a speed check that had dropped the graded pairs close as true
                // (2026-11-30); what the item asks and this Define left out is said in against_item.
                let nothing_left = unverified.eq_ignore_ascii_case("none");
                if !nothing_left && ANSWERS.iter().any(|field| plain(report.get(field)) == Some("true")) {
                    return Err(refused(crate::locale::text("evidence.unverified_but_true")));
                }
                // unknown says the deciding observation was not made; then what was not seen is named.
                if nothing_left && ANSWERS.iter().any(|field| plain(report.get(field)) == Some("unknown")) {
                    return Err(refused(crate::locale::text("evidence.unknown_needs_unverified")));
                }
                // How what was seen compares with the approved item's own observation. A Define may
                // decide a smaller part of an item; then this says what of the item it left out, and
                // the closing Interview's ledger shows it beside the verdict. Self-made checks drifted
                // from what the item (and the grader) asked, and every step still read as success
                // (2026-11-30). The Core reads that it is written, not whether it is right.
                #[cfg(feature = "approved-plan")]
                if self.project.exploration_contract() && self.project.current_plan_item().is_some()
                    && report.get("against_item").is_none_or(|value| value.trim().is_empty()) {
                    return Err(refused(crate::locale::text("evidence.against_item_required")));
                }
                // A check this work made and failed is not dropped by going on to another. A
                // stand-in failed in eleven variants over 35 minutes, was written off as something
                // the request does not mention, and the method was delivered on the checks it
                // passed (2026-12-08). Every earlier failure of the item is answered by reference;
                // one that still fails cannot stand beside problem_solved: true.
                #[cfg(feature = "world-cycles")]
                if let Some(item) = self.project.current_plan_item() {
                    let failures: Vec<String> = self.project.failures_seen(&item.id).iter().map(ToString::to_string).collect();
                    let said = report.get("earlier_failures").unwrap_or("");
                    let left: Vec<&str> = failures.iter().map(String::as_str).filter(|at| !said.contains(*at)).collect();
                    if !left.is_empty() {
                        return Err(refused(crate::tr!("evidence.earlier_failures", refs = left.join(", "))));
                    }
                    if said.to_lowercase().contains("still fails") && plain(report.get("problem_solved")) == Some("true") {
                        return Err(refused(crate::locale::text("evidence.earlier_still_fails")));
                    }
                }
            }
            // A Hypothesis names the change it will make: an Experiment brings a state about, it does
            // not only check whether the state already holds.
            if node.kind == NodeKind::Hypothesis && report.get("change").is_none_or(|change| change.trim().is_empty()) {
                return Err(refused(crate::locale::text("evidence.hypothesis_change")));
            }
            // Going back returns the files. What this Experiment changed is kept in words, so the
            // next Hypothesis can build on it instead of finding it again.
            if node.kind == NodeKind::Outcome && report.get("verdict") == Some("failure")
                && report.get("changed").is_none_or(|changed| changed.trim().is_empty()) {
                return Err(refused(crate::locale::text("evidence.outcome_changed")));
            }
            // The verdict follows what the Analysis answered. A success needs both answers true. A
            // failure needs something that was seen not to hold: a result nobody could judge is
            // not a failed method, and going back would throw away work nothing has shown to be
            // wrong. That case is inconclusive, and what follows it is a further Cycle that makes
            // the missing observation.
            if node.kind == NodeKind::Outcome {
                let analysis = cycle.steps().lineage(here).map_err(|e| refused(e.to_string()))?
                    .into_iter().rev().find(|n| n.kind == NodeKind::Analysis && n.is_closed()).and_then(|n| n.report.as_ref());
                if let Some(analysis) = analysis {
                    let any = |answer: &str| ANSWERS.iter().any(|field| plain(analysis.get(field)) == Some(answer));
                    match report.get("verdict") {
                        Some("success") if any("false") || any("unknown") => return Err(refused(crate::locale::text("evidence.success_needs_yes"))),
                        Some("failure") if !any("false") && any("unknown") => return Err(refused(crate::locale::text("evidence.failure_needs_false"))),
                        Some(crate::rules::INCONCLUSIVE) if any("false") || !any("unknown") => return Err(refused(crate::locale::text("evidence.inconclusive_needs_unknown"))),
                        _ => {}
                    }
                }
            }
        }
        let (text, field, source_kind) = match node.kind {
            NodeKind::Analysis => ("interpretation", "evidence.verify_ref", NodeKind::Verify),
            NodeKind::Outcome => ("lesson", "learning.analysis_ref", NodeKind::Analysis),
            _ => return Ok(report),
        };
        if report.get(text).is_none_or(|s| s.trim().is_empty()) {
            return Err(refused(crate::tr!("evidence.lesson_required", text = text)));
        }
        let lineage = cycle.steps().lineage(here).map_err(|e| refused(e.to_string()))?;
        let source = lineage.iter().rev().find(|n| n.kind == source_kind && n.is_closed())
            .ok_or_else(|| refused(crate::locale::text("evidence.no_basis_step")))?;
        let expected = cycle.step_ref(source.id).to_string();
        if report.get(field).is_some_and(|given| given != expected) {
            return Err(refused(crate::tr!("evidence.basis_ref", field = field, expected = expected)));
        }
        report.insert(field, expected);
        Ok(report)
    }
}
