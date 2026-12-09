//! New writes must leave inspectable evidence in the observed world. Old records remain readable.
//! This is the filesystem transaction boundary shared by CLI, ordinary MCP and typed visual MCP.
use super::*;
use std::collections::BTreeSet;

/// What an Analysis step was last refused for naming as unverified while answering true: the
/// Verify it stood on and the words. Kept for this server's life; a new Verify clears the hold.
#[cfg(feature = "world-cycles")]
static NAMED_UNVERIFIED: std::sync::Mutex<std::collections::BTreeMap<String, (String, String)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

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
        // A Verify changes what its Hypothesis said it would. An Experiment that was to run the
        // package commands tightened a shape check in its Verify, wrote "no implementation change
        // was needed", and the one grader check that met the new rule failed (2026-12-09). The
        // Core sees which files changed; files the Hypothesis's change did not name are listed,
        // and the Verify says of each what changed and what ran after it.
        #[cfg(feature = "world-cycles")]
        if self.project.current_cycle().kind() == CycleKind::Experiment && self.project.current_plan_item().is_some() {
            let cycle = self.project.current_cycle();
            let named = cycle.steps().nodes().iter().rev().find(|node| node.kind == NodeKind::Hypothesis && node.is_closed())
                .and_then(|node| node.report.as_ref()?.get("change")).unwrap_or("").to_owned();
            let beside: BTreeSet<&str> = declared_paths.iter().filter_map(|path| path.rsplit_once('/').map(|(dir, _)| dir)).collect();
            // Named by its path or its file name. A folder named in change does not name every
            // file under it: one file of src/ covered all of src/ (2026-12-09).
            let names = |path: &str| named.contains(path) || path.rsplit('/').next().is_some_and(|file| named.contains(file));
            let was_there: BTreeSet<String> = before.paths().map(ToString::to_string).collect();
            let mut unplanned: Vec<String> = found.paths().filter(|path| before.get(path) != found.get(path))
                .chain(before.paths().filter(|path| found.get(path).is_none()))
                .map(ToString::to_string)
                .filter(|path| !declared_paths.contains(path) && plan_path.as_ref().map(ToString::to_string).as_ref() != Some(path))
                // A new file beside declared evidence is the check's own output. A file that was
                // already there is not: sources listed as evidence let every other source in
                // their folder change unnamed (2026-12-10).
                .filter(|path| !(!was_there.contains(path) && path.rsplit_once('/').is_some_and(|(dir, _)| beside.contains(dir))) && !names(path))
                .collect();
            unplanned.sort();
            unplanned.dedup();
            let said = report.get("changed_unplanned").unwrap_or("");
            if !unplanned.is_empty() && (said.trim().is_empty() || crate::approved_plan::said_none(said).is_some()) {
                unplanned.truncate(12);
                return Err(refused(crate::tr!("evidence.changed_unplanned", paths = unplanned.join(", "))));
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
            // The line is read again by every later check: it begins with none, or lists one thing
            // per line. A sentence that meant none ("No backend or other process is part of…")
            // let a check that started a server close as the item's own observation (2026-12-09).
            let running = report.get("needs_running").unwrap_or("");
            if crate::approved_plan::said_none(running).is_none() && running.lines().any(|line| !line.trim().is_empty() && !line.contains(':')) {
                return Err(SessionError::Evidence(crate::locale::text("evidence.needs_running_shape").into()));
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
                // What was named unverified goes away by being seen. Seven such refusals were
                // passed within seconds by writing none over the same Verify (2026-12-09): the
                // Core remembers what this step was refused for, and none with `same` over the
                // same Verify is refused again.
                #[cfg(feature = "world-cycles")]
                let seen_at = (format!("{}|{}", self.root().map(|root| root.display().to_string()).unwrap_or_default(), cycle.step_ref(here)),
                    cycle.steps().nodes().iter().rev().find(|node| node.kind == NodeKind::Verify && node.is_closed()).map(|node| cycle.step_ref(node.id).to_string()).unwrap_or_default());
                if !nothing_left && ANSWERS.iter().any(|field| plain(report.get(field)) == Some("true")) {
                    #[cfg(feature = "world-cycles")]
                    if let Ok(mut named) = NAMED_UNVERIFIED.lock() { named.insert(seen_at.0.clone(), (seen_at.1.clone(), unverified.to_owned())); }
                    return Err(refused(crate::locale::text("evidence.unverified_but_true")));
                }
                #[cfg(feature = "world-cycles")]
                if nothing_left && ANSWERS.iter().any(|field| plain(report.get(field)) == Some("true")) && report.get("against_item").is_some_and(crate::approved_plan::says_same)
                    && let Some((_, was)) = NAMED_UNVERIFIED.lock().ok().and_then(|named| named.get(&seen_at.0).filter(|(verify, _)| *verify == seen_at.1).cloned()) {
                    return Err(refused(crate::tr!("evidence.unverified_dropped", was = was)));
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
                // What the plan said of where the work is judged is held against each check. A
                // plan said nothing needs to be running, a server path was added seventeen minutes
                // later and every check started its own server (2026-12-09). The Analysis says
                // what the check started or replaced; with a plan that says none, such a check is
                // not the item's own observation. A measure against a line is written with the
                // values of the same check run again: one run of four crossed 5000 and closed the
                // item. A check made here is put to a known-right answer before it judges: one
                // whose forcing was wrong failed every method for 56 minutes.
                #[cfg(feature = "world-cycles")]
                if self.project.current_plan_item().is_some() {
                    let planned = self.project.planned("needs_running");
                    let empty = |field: &str| report.get(field).is_none_or(|value| value.trim().is_empty());
                    for field in ["started_or_replaced", "spread", "check_checked"] {
                        if (field != "started_or_replaced" || planned.is_some()) && empty(field) {
                            return Err(refused(crate::tr!("evidence.analysis_world_field", field = field)));
                        }
                    }
                    // A check is the item's own observation only when it meets the work the way
                    // the work is met where it is judged. A speed check handed the reference's
                    // objects to a function the judge calls with objects built through the work,
                    // said same, and the Chain closed with an hour left (2026-12-09). The
                    // Analysis says how its check differs from what the Explore read; with a
                    // difference written, it is not same.
                    if empty("check_differs") {
                        return Err(refused(crate::tr!("evidence.analysis_world_field", field = "check_differs")));
                    }
                    if crate::approved_plan::said_none(report.get("check_differs").unwrap_or("")).is_none() && report.get("against_item").is_some_and(crate::approved_plan::says_same) {
                        return Err(refused(crate::locale::text("evidence.differs_not_same")));
                    }
                    // The measure is written apart for each answer the Explore recorded. A speed
                    // gate took its mean over the pairs that answer False, the judge timed only
                    // pairs that answer True, and the True ratio stood in the shell output unread
                    // (2026-12-10). An answer not measured is not same.
                    // Asked only where the request has a measure of its own: on a form's
                    // accepted / rejected it was answered in prose and cost nine refusals.
                    let measure = self.project.explored_measure();
                    let answers = if measure { self.project.explored_answers() } else { Vec::new() };
                    // The judged call is handed what was built through the delivered work. A
                    // fast path was prepared at the end of one way of building a graph, every
                    // check built its graphs that way, and the judge built them another
                    // (2026-12-10). Each way the work offers is measured or said not to be.
                    if measure && self.project.explored("before_judged").is_some_and(|said| crate::approved_plan::said_none(&said).is_none()) {
                        if empty("built_through") {
                            return Err(refused(crate::tr!("evidence.analysis_world_field", field = "built_through")));
                        }
                        let built = report.get("built_through").unwrap_or("").to_lowercase();
                        if crate::approved_plan::said_none(&built).is_none() && built.contains("not measured") && report.get("against_item").is_some_and(crate::approved_plan::says_same) {
                            return Err(refused(crate::locale::text("evidence.unbuilt_not_same")));
                        }
                    }
                    // What the first Hypothesis said the work measures at run time is in the
                    // delivered files or it is not: a promised residual check was never built
                    // while twenty Cycles closed as successes (2026-12-10).
                    if self.project.current_plan_item().and_then(|item| self.project.first_way(&item.id, "on_arrival")).is_some_and(|said| crate::approved_plan::said_none(&said).is_none()) {
                        if empty("arrival_built") {
                            return Err(refused(crate::tr!("evidence.analysis_world_field", field = "arrival_built")));
                        }
                        if report.get("arrival_built").is_some_and(|said| said.trim().to_lowercase().starts_with("not built")) && report.get("against_item").is_some_and(crate::approved_plan::says_same) {
                            return Err(refused(crate::locale::text("evidence.arrival_not_built")));
                        }
                    }
                    if !answers.is_empty() {
                        let measured = report.get("measured_by_answer").unwrap_or("").to_lowercase();
                        if measured.trim().is_empty() {
                            return Err(refused(crate::tr!("evidence.analysis_world_field", field = "measured_by_answer")));
                        }
                        if crate::approved_plan::said_none(&measured).is_none() {
                            let missing: Vec<&str> = answers.iter().map(String::as_str).filter(|answer| !measured.contains(&answer.to_lowercase())).collect();
                            if !missing.is_empty() {
                                return Err(refused(crate::tr!("evidence.measured_by_answer", missing = missing.join(", "))));
                            }
                            if measured.contains("not measured") && report.get("against_item").is_some_and(crate::approved_plan::says_same) {
                                return Err(refused(crate::locale::text("evidence.unmeasured_not_same")));
                            }
                        }
                    }
                    // A check the work was already changed against does not judge the change. A
                    // solver failed on a field it had written, took that field's own form into
                    // itself, and passed the same field at rounding error (2026-12-10).
                    if self.project.current_plan_item().is_some_and(|item| !self.project.unsolved_checks(&item.id).is_empty()) {
                        if empty("seen_before_change") {
                            return Err(refused(crate::tr!("evidence.analysis_world_field", field = "seen_before_change")));
                        }
                        if crate::approved_plan::said_none(report.get("seen_before_change").unwrap_or("")).is_none() && report.get("against_item").is_some_and(crate::approved_plan::says_same) {
                            return Err(refused(crate::locale::text("evidence.seen_before_not_same")));
                        }
                    }
                    if let Some(planned) = planned.filter(|said| crate::approved_plan::said_none(said).is_some()) {
                        let started = report.get("started_or_replaced").unwrap_or("");
                        if crate::approved_plan::said_none(started).is_none() && report.get("against_item").is_some_and(crate::approved_plan::says_same) {
                            return Err(refused(crate::tr!("evidence.started_not_same", planned = planned.trim())));
                        }
                    }
                    if report.get("check_checked").is_some_and(|said| said.trim().to_lowercase().starts_with("not checked")) {
                        return Err(refused(crate::locale::text("evidence.check_unchecked")));
                    }
                    // none says the check is the request's own: then it names a file the request
                    // came with (one in the world before any work) or the item's own command. Five
                    // Analyses wrote none over tests the work itself had written (2026-12-09).
                    if let Some(why) = report.get("check_checked").and_then(crate::approved_plan::said_none) {
                        let item = self.project.current_plan_item().expect("checked above");
                        let by_command = !item.command.trim().is_empty() && why.contains(item.command.trim());
                        let came_with = self.project.current_chain().and_then(|chain| self.project.world_manifest(chain.entry_snapshot()))
                            .and_then(|address| self.store().ok()?.read_manifest(address).ok());
                        if let Some(came_with) = came_with.filter(|_| !by_command) {
                            let named = why.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '`' | '"' | '\''))
                                .map(|word| word.trim_start_matches("./").trim_end_matches(['.', ':']))
                                .any(|word| !word.is_empty() && came_with.paths().any(|path| path.to_string() == word));
                            if !named { return Err(refused(crate::locale::text("evidence.check_not_requests"))); }
                        }
                    }
                }
            }
            // A Hypothesis names the change it will make: an Experiment brings a state about, it does
            // not only check whether the state already holds.
            if node.kind == NodeKind::Hypothesis && report.get("change").is_none_or(|change| change.trim().is_empty()) {
                return Err(refused(crate::locale::text("evidence.hypothesis_change")));
            }
            // The kind of method was fixed within nine minutes in five trials with no other way
            // written, and never left (2026-12-09). The first Hypothesis of an item says what the
            // problem itself asks of a method, the ways of another kind, and what result would
            // move the work to one of them; after a failure the next one says where what is left
            // lies. The Core reads that they are written.
            #[cfg(feature = "world-cycles")]
            if node.kind == NodeKind::Hypothesis {
                if let Some(item) = self.project.current_plan_item() {
                    let empty = |field: &str| report.get(field).is_none_or(|value| value.trim().is_empty());
                    if self.project.first_way(&item.id, "other_ways").is_none() {
                        let bare = crate::approved_plan::said_none(report.get("other_ways").unwrap_or("")).is_some_and(str::is_empty);
                        if let Some(field) = ["asks", "other_ways", "switch_when"].into_iter().find(|field| empty(field) || (*field == "other_ways" && bare)) {
                            return Err(refused(crate::tr!("evidence.hypothesis_ways", field = field)));
                        }
                        // What is first met when the delivered work runs is measured by the work
                        // itself, over the whole of what is judged. A solver measured its real
                        // input only where it began, used 14 of 180 seconds, and every input made
                        // here passed while the real one failed (2026-12-09).
                        let at_run_time = self.project.explored("only_at_run_time").unwrap_or_default();
                        if !at_run_time.trim().is_empty() && crate::approved_plan::said_none(&at_run_time).is_none()
                            && (empty("on_arrival") || crate::approved_plan::said_none(report.get("on_arrival").unwrap_or("")).is_some_and(str::is_empty)) {
                            return Err(refused(crate::locale::text("evidence.hypothesis_arrival")));
                        }
                    } else if !self.project.failures_seen(&item.id).is_empty() {
                        if empty("largest_left") { return Err(refused(crate::locale::text("evidence.hypothesis_largest_left"))); }
                        // The result that would move the work came five times and the work stayed,
                        // by a clause it had left itself (2026-12-09): the answer begins with came
                        // or not come, beside the measure.
                        let answer = report.get("switch_answer").unwrap_or("").trim().to_lowercase();
                        if !(answer.starts_with("came") || answer.starts_with("not come")) {
                            return Err(refused(crate::locale::text("evidence.hypothesis_switch_answer")));
                        }
                    }
                }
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
