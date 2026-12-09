//! M6-D opt-in approval ledger. No filesystem writes or identity-authentication claims.
//!
//! # Two execution contracts, one per Chain
//!
//! A ledger without `contract` is the original **item queue**: opening an Experiment binds the
//! first unexecuted item, a success consumes it and a failure re-binds the same item from its
//! revisit lineage. Nothing in that contract changed.
//!
//! A ledger with `contract: exploration` (Chains opened by an `exploration-flow` build) keeps
//! the approved items as stable **requirements**. Every Experiment names the requirement it
//! contributes to and says why this small question is next; several Experiments may serve one
//! requirement, none of them consumes it, and after a failure's explicit revisit a different
//! small question may follow. The Core checks the reference, never the meaning of that prose.
use crate::{Chain, CycleKind, NodeKind, Project, Report, StepRef};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub goal: String,
    pub in_scope: String,
    pub out_of_scope: String,
    pub constraints: String,
    pub success_criteria: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub question: String,
    /// The one observation that decides the question. On the MCP wire it is named `observation`.
    pub done_when: String,
    /// The sentence of the user's request this problem comes from, quoted. Absent in plans written
    /// before the field existed; an empty source is not stored, so their digests are unchanged.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    /// The command that makes the observation in this environment. Absent in older plans.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub command: String,
    /// Where this problem hangs in the tree the Interview drew: the major problem it belongs to and
    /// any branches under it, written as a path (`M2 > timestamps > rollover`). Absent in older plans.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub part_of: String,
}

/// Whether an answer says none: exactly `none`, or `none` followed by its reason after a mark that
/// is not a letter ("none — the grader is hidden"). A trial that wrote the reason beside its none was
/// told it had named something still to try (2026-11-30). Returns the reason, possibly empty.
///
/// untried is written for each unsolved item, so the answer may also be one `<item>: none` per line
/// or `;` ("SPEED: none"). Each entry is a none by the same rule; a reason beside any of them is the
/// reason, and none of them having one returns an empty reason.
pub fn said_none(answer: &str) -> Option<&str> {
    if let Some(why) = said_none_alone(answer) { return Some(why); }
    let entries: Vec<&str> = answer.split(['\n', ';']).map(str::trim).filter(|entry| !entry.is_empty()).collect();
    if entries.is_empty() { return None; }
    let mut why = "";
    for entry in entries {
        let entry = point(entry);
        if let Some(reason) = said_none_alone(entry) { if why.is_empty() { why = reason; } continue; }
        let (label, said) = entry.split_once(':')?;
        if label.trim().is_empty() { return None; }
        let reason = said_none_alone(said)?;
        if why.is_empty() { why = reason; }
    }
    Some(if why.is_empty() { "" } else { answer.trim() })
}

/// A line without the point mark a list value is stored with (`- `).
fn point(line: &str) -> &str {
    line.trim().strip_prefix("- ").or_else(|| line.trim().strip_prefix("* ")).unwrap_or(line.trim())
}

/// Whether an against_item answer says same: its first word, also when it is the first point of a list.
pub fn says_same(said: &str) -> bool {
    point(said.trim().lines().next().unwrap_or_default()).split(|c: char| !c.is_alphanumeric()).next().is_some_and(|word| word.eq_ignore_ascii_case("same"))
}

fn said_none_alone(answer: &str) -> Option<&str> {
    let answer = answer.trim();
    let head = answer.get(..4).filter(|head| head.eq_ignore_ascii_case("none"))?;
    let rest = &answer[head.len()..];
    match rest.chars().next() {
        None => Some(""),
        Some(c) if !c.is_alphanumeric() => Some(rest.trim_start_matches(|c: char| !c.is_alphanumeric()).trim()),
        Some(_) => None,
    }
}

/// The `cycle:C<n>` references a text names, however they are followed (`cycle:C15:`, `cycle:C15 —`).
/// Matching whole words left a trailing colon on the reference and refused two current whole
/// checks as out of date (2026-11-30).
pub fn cycle_refs(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("cycle:C") {
        let digits: String = rest[at + 7..].chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() { found.push(format!("cycle:C{digits}")); }
        rest = &rest[at + 7..];
    }
    found
}

/// The names of the major problems an Interpretation listed, one per line as `M<number>: …`.
pub fn major_problems(listed: &str) -> Vec<String> {
    listed.lines().filter_map(|line| {
        let name = line.trim_start_matches(|c: char| c == '-' || c == '*' || c.is_whitespace()).split(':').next()?.trim();
        (name.len() > 1 && name.starts_with('M') && name[1..].chars().all(|c| c.is_ascii_digit())).then(|| name.to_owned())
    }).collect()
}
/// The major problem a path names: its first part.
pub fn major_of(part_of: &str) -> &str {
    part_of.split(['>', '/']).next().unwrap_or("").trim()
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub scope: Scope,
    pub items: Vec<Item>,
    pub synthesis: BTreeMap<String, String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Approve,
    RequestChanges,
}
impl Decision {
    fn approved(&self) -> &'static str {
        match self {
            Self::Approve => "yes",
            Self::RequestChanges => "no",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub decision: Decision,
    pub source: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    pub revision: u32,
    pub base_revision: Option<u32>,
    pub synthesis_ref: String,
    pub draft: Draft,
    pub digest: String,
    pub receipt: Option<Receipt>,
}
/// The stored marker of a Chain's execution contract. Absent means the original item queue;
/// `exploration` is the only value a record may carry, so an explicit legacy spelling cannot
/// appear and be silently rewritten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contract {
    Exploration,
}
/// Why this small question is the next one, in the Agent's words. The Core requires the three
/// statements to exist and stores them verbatim; it does not judge whether they are true.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub relevance: String,
    pub readiness: String,
    pub uncertainty: String,
}
impl Selection {
    fn validate(&self) -> Result<(), String> {
        if [&self.relevance, &self.readiness, &self.uncertainty]
            .iter()
            .any(|s| s.trim().is_empty() || s.len() > 4096)
        {
            return Err(link_bad(crate::locale::text("plan.err.selection_fields")));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Execution {
    pub cycle_ref: String,
    pub revision: u32,
    pub item_id: String,
    /// Exploration contract only: present on every link, absent in every item-queue binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selection: Option<Selection>,
}
/// The explicit link an Experiment carries when it opens in an exploration Chain: the exact
/// approved revision (number and digest, as `gil_plan_read.active_plan` shows them), one of its
/// requirement ids, and the selection statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperimentLink {
    pub revision: u32,
    pub digest: String,
    pub requirement_id: String,
    pub selection: Selection,
}
impl ExperimentLink {
    pub const FIELDS: [&'static str; 6] =
        ["plan_revision", "plan_digest", "requirement_id", "relevance", "readiness", "uncertainty"];
    /// Reads the link from the same field grammar an action contract uses. Every field is
    /// required and nothing else is accepted, so a misspelled name is never dropped silently.
    pub fn from_report(report: &Report) -> Result<Self, String> {
        let unknown: Vec<&str> = report.field_names().filter(|k| !Self::FIELDS.contains(k)).collect();
        let missing: Vec<&str> = Self::FIELDS.iter().copied()
            .filter(|k| report.get(k).is_none_or(|v| v.trim().is_empty())).collect();
        if !unknown.is_empty() || !missing.is_empty() {
            return Err(link_bad(&crate::tr!("plan.err.link_fields",
                missing = if missing.is_empty() { "-".to_string() } else { missing.join(", ") },
                unknown = if unknown.is_empty() { "-".to_string() } else { unknown.join(", ") })));
        }
        let field = |k: &str| report.get(k).unwrap().trim().to_string();
        let link = Self {
            revision: field("plan_revision").parse().map_err(|_| link_bad(crate::locale::text("plan.err.link_revision")))?,
            digest: field("plan_digest"),
            requirement_id: field("requirement_id"),
            selection: Selection {
                relevance: field("relevance"),
                readiness: field("readiness"),
                uncertainty: field("uncertainty"),
            },
        };
        link.selection.validate()?;
        Ok(link)
    }
    /// The body an Agent sends with `gil open experiment`, with this Project's real values where
    /// they are known. Shown in refusals and in `gil_plan_read`, never stored.
    pub fn skeleton(active: Option<&Proposal>) -> String {
        let (revision, digest, ids) = match active {
            Some(p) => (p.revision.to_string(), p.digest.clone(),
                p.draft.items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>().join(" | ")),
            None => ("…".into(), "…".into(), "…".into()),
        };
        format!("plan_revision: {revision}\nplan_digest: {digest}\nrequirement_id: {ids}\nrelevance: …\nreadiness: …\nuncertainty: …")
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReinterviewRequest {
    pub cycle_ref: String,
    pub reason: String,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanState {
    /// Absent: the original item queue, read and written exactly as before. An older writer
    /// meets an unknown field here and refuses the whole record instead of applying queue rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<Contract>,
    pub proposals: Vec<Proposal>,
    pub executed_cycles: Vec<Execution>,
    pub reinterview_requests: Vec<ReinterviewRequest>,
}

fn bad(message: &str) -> String {
    crate::tr!("plan.err.prefix", message = message)
}
/// A refused requirement link is an input the Agent can correct from `gil_plan_read`, unlike an
/// approval-state refusal. It carries its own marker so receipts and guidance tell them apart.
fn link_bad(message: &str) -> String {
    crate::tr!("plan.err.link_prefix", message = message)
}
/// A refusal about the link itself (absent, unreadable), marked like every other link refusal.
pub fn link_refusal(message: &str) -> String {
    link_bad(message)
}
/// Whether a refusal text is a requirement-link refusal, in the current locale.
pub fn is_link_refusal(problem: &str) -> bool {
    let prefix = crate::locale::text("plan.err.link_prefix");
    let marker = prefix.split("{message}").next().unwrap_or(prefix).trim_end();
    !marker.is_empty() && problem.contains(marker)
}
// Diagnostics are bounded and escaped; full, exact text is available in active_plan.
// Validation remains atomic and compares definitions, not just IDs or executed status.
fn retained_items(previous: &[Item], proposed: &[Item]) -> Result<(), String> {
    fn preview(value: &str) -> String {
        let text: String = value.chars().take(120).collect();
        format!("{}{}", serde_json::to_string(&text).unwrap(), if text.len() < value.len() { crate::locale::text("plan.err.omitted") } else { "" })
    }
    let mut differences = Vec::new();
    for old in previous {
        let Some(new) = proposed.iter().find(|i| i.id == old.id) else {
            differences.push(crate::tr!("plan.err.item_missing", id = preview(&old.id)));
            continue;
        };
        // Fields go by their names on the wire (`done_when` is `observation` there), and each excerpt
        // starts a little before the first character that differs, so the difference is in sight.
        for (field, stored, received) in [("question", &old.question, &new.question), ("observation", &old.done_when, &new.done_when), ("source", &old.source, &new.source), ("command", &old.command, &new.command)] {
            if stored != received {
                let (stored, received) = around_difference(stored, received);
                differences.push(crate::tr!("plan.err.item_mismatch", id = preview(&old.id), field = field, stored = stored, received = received));
            }
        }
    }
    if differences.is_empty() { return Ok(()); }
    let count = differences.len();
    differences.truncate(8);
    // Cancel/replace/redefine stay an M6-E decision; the refusal says so instead of only "missing".
    Err(bad(&format!("{}\n{}", crate::tr!("plan.err.retained", differences = differences.join("\n"),
        more = if count > 8 { crate::tr!("plan.err.more_differences", n = count - 8) } else { String::new() }),
        crate::locale::text("plan.err.no_cancel"))))
}
/// Two excerpts of `stored` and `received` that start shortly before their first differing character,
/// each JSON-escaped and marked where text was left out on either side.
fn around_difference(stored: &str, received: &str) -> (String, String) {
    let at = stored.chars().zip(received.chars()).take_while(|(a, b)| a == b).count();
    let from = at.saturating_sub(40);
    let excerpt = |value: &str| {
        let text: String = value.chars().skip(from).take(120).collect();
        let cut_end = from + text.chars().count() < value.chars().count();
        format!("{}{}{}", if from > 0 { "…" } else { "" }, serde_json::to_string(&text).unwrap(), if cut_end { crate::locale::text("plan.err.omitted") } else { "" })
    };
    (excerpt(stored), excerpt(received))
}
fn failed_execution(chain: &Chain, e: &Execution) -> bool {
    chain.cycles().nodes().iter().find(|c| c.id().to_ref().to_string() == e.cycle_ref)
        .is_some_and(|c| c.is_closed() && c.report().is_some_and(|r| r.get("verdict") == Some("failure")))
}
impl Proposal {
    fn hash(&self) -> String {
        let bytes = serde_json::to_vec(&(
            self.revision,
            self.base_revision,
            &self.synthesis_ref,
            &self.draft,
        ))
        .expect("serializable proposal");
        format!("{:x}", Sha256::digest(bytes))
    }
    pub fn report(&self) -> Result<Report, String> {
        let receipt = self
            .receipt
            .as_ref()
            .ok_or_else(|| bad(crate::locale::text("plan.err.decide_in_monitor")))?;
        let mut report: Report = self.draft.synthesis.clone().into_iter().collect();
        report.insert("approved", receipt.decision.approved());
        report.insert("plan_revision", self.revision.to_string());
        report.insert("plan_digest", &self.digest);
        Ok(report)
    }
    pub fn document(&self) -> String {
        // JSON fences make arbitrary user prose unambiguous; this same complete content is reviewed in UI.
        format!(
            "# GIL approved plan\n\nRevision: {}\n\nSynthesis: {}\n\nSHA-256: {}\n\n```json\n{}\n```\n",
            self.revision,
            self.synthesis_ref,
            self.digest,
            serde_json::to_string_pretty(&self.draft).unwrap()
        )
    }
}
impl PlanState {
    /// The ledger a Chain opened by this build starts with. Only an `exploration-flow` build
    /// marks the new contract; every other build keeps creating the original item queue.
    pub(crate) fn for_new_chain() -> Self {
        Self {
            contract: cfg!(feature = "exploration-flow").then_some(Contract::Exploration),
            ..Self::default()
        }
    }
    /// Whether this Chain links Experiments to requirements instead of consuming an item queue.
    pub fn exploration(&self) -> bool {
        self.contract == Some(Contract::Exploration)
    }
    /// The Experiments linked to one requirement, in the order they were opened.
    pub fn linked<'a>(&'a self, requirement_id: &'a str) -> impl Iterator<Item = &'a Execution> + 'a {
        self.executed_cycles.iter().filter(move |e| e.item_id == requirement_id)
    }
    pub fn active<'a>(&'a self, chain: &Chain) -> Option<&'a Proposal> {
        self.proposals
            .iter()
            .rev()
            .find(|p| self.activated(chain, p))
    }
    fn activated(&self, chain: &Chain, p: &Proposal) -> bool {
        let Ok(target) = p.synthesis_ref.parse::<StepRef>() else {
            return false;
        };
        chain
            .cycles()
            .nodes()
            .iter()
            .find(|c| c.id().to_ref() == target.cycle())
            .is_some_and(|c| {
                c.is_closed()
                    && c.steps().nodes().iter().any(|n| {
                        c.step_ref(n.id) == target
                            && n.is_closed()
                            && p.report().ok().as_ref() == n.report.as_ref()
                    })
                    && c.report()
                        .is_some_and(|r| r.get("verdict") == Some("success"))
                    && c.steps().nodes().iter().any(|n| {
                        n.kind == NodeKind::Outcome
                            && n.is_closed()
                            && c.report().is_some_and(|r| {
                                r.get("outcome_ref") == Some(c.step_ref(n.id).to_string().as_str())
                            })
                            && n.report.as_ref().is_some_and(|r| {
                                r.get("synthesis_ref") == Some(p.synthesis_ref.as_str())
                            })
                    })
                    && p.receipt
                        .as_ref()
                        .is_some_and(|r| r.decision == Decision::Approve)
            })
    }
    /// Item queue: the items still to execute, a failed one included (its retry). Exploration:
    /// the requirements no Experiment has been linked to yet. A linked requirement is not
    /// thereby answered, and a successful Experiment consumes nothing.
    pub fn pending<'a>(&'a self, chain: &Chain) -> Vec<&'a Item> {
        if self.exploration() {
            return self.active(chain)
                .map(|p| p.draft.items.iter().filter(|i| self.linked(&i.id).next().is_none()).collect())
                .unwrap_or_default();
        }
        self.active(chain)
            .map(|p| {
                p.draft
                    .items
                    .iter()
                    .filter(|i| self.executed_cycles.iter().rev().find(|e| e.item_id == i.id)
                        .is_none_or(|e| failed_execution(chain, e)))
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn current<'a>(&'a self, project: &Project) -> Option<&'a Proposal> {
        let c = project.current_cycle();
        let target = c.step_ref(c.step_now_open()?).to_string();
        self.proposals.last().filter(|p| p.synthesis_ref == target)
    }
    pub fn awaiting_interview(&self, chain: &Chain) -> Vec<&ReinterviewRequest> {
        let active_cycle = self
            .active(chain)
            .and_then(|p| p.synthesis_ref.parse::<StepRef>().ok())
            .map(|r| r.cycle().number())
            .unwrap_or(0);
        self.reinterview_requests
            .iter()
            .filter(|r| {
                r.cycle_ref
                    .parse::<crate::CycleRef>()
                    .is_ok_and(|c| c.number() >= active_cycle)
            })
            .collect()
    }
    pub(crate) fn validate(&self, chain: &Chain) -> Result<(), String> {
        if !cfg!(feature = "approved-plan") {
            return Err(bad(crate::locale::text("plan.err.core_required")));
        }
        // A build that cannot honour requirement links must not read them as queue bindings.
        if self.exploration() && !cfg!(feature = "exploration-flow") {
            return Err(bad(crate::locale::text("plan.err.exploration_core_required")));
        }
        let exploration = self.exploration();
        for request in &self.reinterview_requests {
            if request.reason.trim().is_empty()
                || request.reason.len() > 4096
                || !chain.cycles().nodes().iter().any(|c| {
                    c.kind() == CycleKind::Experiment
                        && c.id().to_ref().to_string() == request.cycle_ref
                })
            {
                return Err(bad(crate::locale::text("plan.err.bad_reinterview")));
            }
        }
        let mut definitions = BTreeMap::<String, Item>::new();
        let mut prior_step = (0, 0);
        for (idx, p) in self.proposals.iter().enumerate() {
            if p.revision as usize != idx + 1 || p.digest != p.hash() {
                return Err(bad(crate::locale::text("plan.err.revision_or_digest")));
            }
            p.draft.validate()?;
            if let Some(base) = p.base_revision {
                let prev = self
                    .proposals
                    .get(
                        base.checked_sub(1)
                            .ok_or_else(|| bad(crate::locale::text("plan.err.base_from_one")))?
                            as usize,
                    )
                    .filter(|b| b.revision < p.revision && self.activated(chain, b))
                    .ok_or_else(|| bad(crate::locale::text("plan.err.base_missing")))?;
                retained_items(&prev.draft.items, &p.draft.items)?;
            }
            let target: StepRef = p
                .synthesis_ref
                .parse()
                .map_err(|_| bad(crate::locale::text("plan.err.synthesis_address")))?;
            if target.to_string() != p.synthesis_ref {
                return Err(bad(crate::locale::text("plan.err.synthesis_canonical")));
            }
            let order = (target.cycle().number(), target.step());
            if order < prior_step {
                return Err(bad(crate::locale::text("plan.err.synthesis_order")));
            }
            prior_step = order;
            let cycle = chain
                .cycles()
                .nodes()
                .iter()
                .find(|c| c.id().to_ref() == target.cycle())
                .ok_or_else(|| bad(crate::locale::text("plan.err.synthesis_cycle_missing")))?;
            let node = cycle
                .steps()
                .nodes()
                .iter()
                .find(|n| cycle.step_ref(n.id) == target)
                .ok_or_else(|| bad(crate::locale::text("plan.err.synthesis_missing")))?;
            if cycle.kind() != CycleKind::Interview || node.kind != NodeKind::Synthesis {
                return Err(bad(crate::locale::text("plan.err.interview_only")));
            }
            let expected_base = self.proposals[..idx]
                .iter()
                .rev()
                .find(|old| {
                    self.activated(chain, old)
                        && old
                            .synthesis_ref
                            .parse::<StepRef>()
                            .is_ok_and(|r| r.cycle().number() < target.cycle().number())
                })
                .map(|old| old.revision);
            if p.base_revision != expected_base {
                return Err(bad(crate::locale::text("plan.err.base_not_latest")));
            }
            if p.receipt
                .as_ref()
                .is_some_and(|r| !crate::approval_source::known(&r.source))
            {
                return Err(bad(crate::locale::text("plan.err.input_path")));
            }
            // Superseded decisions stay in history; only the latest proposal may close the Step.
            let last = !self.proposals[idx + 1..]
                .iter()
                .any(|new| new.synthesis_ref == p.synthesis_ref);
            if last && node.is_closed() && node.report.as_ref() != Some(&p.report()?) {
                return Err(bad(crate::locale::text("plan.err.report_mismatch")));
            }
            if self.activated(chain, p) {
                for item in &p.draft.items {
                    if definitions.get(&item.id).is_some_and(|old| old != item) {
                        return Err(bad(crate::locale::text("plan.err.item_changed")));
                    }
                    definitions.insert(item.id.clone(), item.clone());
                }
            }
        }
        for c in chain.cycles().nodes() {
            for n in c
                .steps()
                .nodes()
                .iter()
                .filter(|n| n.kind == NodeKind::Synthesis && n.is_closed())
            {
                if !self
                    .proposals
                    .iter()
                    .any(|p| p.synthesis_ref == c.step_ref(n.id).to_string())
                {
                    return Err(bad(crate::locale::text("plan.err.synthesis_without_proposal")));
                }
            }
        }
        let mut seen: BTreeMap<&str, &Execution> = BTreeMap::new();
        let mut prior_cycle = 0;
        for e in &self.executed_cycles {
            let p = self
                .proposals
                .iter()
                .find(|p| p.revision == e.revision && self.activated(chain, p))
                .ok_or_else(|| bad(crate::locale::text("plan.err.execution_revision_missing")))?;
            if exploration {
                // A link names an approved requirement of its own revision and says why. Order
                // of the list, earlier links and their verdicts place no constraint on it.
                if !p.draft.items.iter().any(|i| i.id == e.item_id) {
                    return Err(bad(crate::locale::text("plan.err.link_record_unapproved")));
                }
                e.selection.as_ref()
                    .ok_or_else(|| bad(crate::locale::text("plan.err.link_record_selection")))?
                    .validate()
                    .map_err(|_| bad(crate::locale::text("plan.err.link_record_selection")))?;
            } else {
                if e.selection.is_some() {
                    return Err(bad(crate::locale::text("plan.err.selection_outside_contract")));
                }
                let expected = p.draft.items.iter().find(|i| seen.get(i.id.as_str())
                    .is_none_or(|prior| failed_execution(chain, prior)));
                if expected.map(|i| i.id.as_str()) != Some(e.item_id.as_str()) {
                    return Err(bad(crate::locale::text("plan.err.execution_order")));
                }
            }
            let c = chain
                .cycles()
                .nodes()
                .iter()
                .find(|c| {
                    c.id().to_ref().to_string() == e.cycle_ref && c.kind() == CycleKind::Experiment
                })
                .ok_or_else(|| bad(crate::locale::text("plan.err.execution_cycle_missing")))?;
            if let Some(prior) = seen.get(e.item_id.as_str()).filter(|_| !exploration) {
                // A retry must descend from the declared revisit of the last failed attempt.
                // A fresh Interview may intervene, but cannot erase the origin of the retry.
                let mut todo = vec![c.id()];
                let mut visited = BTreeSet::new();
                let mut inherited = false;
                while let Some(id) = todo.pop() {
                    if !visited.insert(id) { continue; }
                    let node = chain.cycles().node(id).ok_or_else(|| bad(crate::locale::text("plan.err.retry_lineage_missing")))?;
                    if let Some(from) = node.revisit_from() {
                        if from.to_ref().to_string() == prior.cycle_ref { inherited = true; break; }
                        todo.push(from);
                    }
                    if let Some(parent) = node.parent() { todo.push(parent); }
                }
                if !inherited {
                    return Err(bad(crate::locale::text("plan.err.retry_lineage")));
                }
            }
            seen.insert(&e.item_id, e);
            if c.id().to_ref().number() <= prior_cycle {
                return Err(bad(crate::locale::text("plan.err.binding_order")));
            }
            prior_cycle = c.id().to_ref().number();
            let latest = self.proposals.iter().rev().find(|q| {
                self.activated(chain, q)
                    && q.synthesis_ref
                        .parse::<StepRef>()
                        .is_ok_and(|r| r.cycle().number() < c.id().to_ref().number())
            });
            if latest.map(|q| q.revision) != Some(e.revision) {
                return Err(bad(crate::locale::text("plan.err.stale_revision")));
            }
            let approved: StepRef = p.synthesis_ref.parse().unwrap();
            if c.id().to_ref().number() <= approved.cycle().number() {
                return Err(bad(crate::locale::text("plan.err.before_approval")));
            }
        }
        for c in chain
            .cycles()
            .nodes()
            .iter()
            .filter(|c| c.kind() == CycleKind::Experiment)
        {
            if self
                .executed_cycles
                .iter()
                .filter(|e| e.cycle_ref == c.id().to_ref().to_string())
                .count()
                != 1
            {
                return Err(bad(crate::locale::text("plan.err.one_binding")));
            }
        }
        Ok(())
    }
}
impl Draft {
    fn validate(&self) -> Result<(), String> {
        if [
            &self.scope.goal,
            &self.scope.in_scope,
            &self.scope.out_of_scope,
            &self.scope.constraints,
            &self.scope.success_criteria,
        ]
        .iter()
        .any(|s| s.trim().is_empty())
        {
            return Err(bad(crate::locale::text("plan.err.scope_fields")));
        }
        if self.items.is_empty()
            || self.items.len() > 64
            || serde_json::to_vec(self).unwrap().len() > 64 * 1024
        {
            return Err(bad(crate::locale::text("plan.err.items_bounds")));
        }
        let mut ids = BTreeSet::new();
        for i in &self.items {
            if i.id.is_empty()
                || i.id.len() > 64
                || !i
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                || !ids.insert(&i.id)
                || i.question.trim().is_empty()
                || i.done_when.trim().is_empty()
            {
                // Which of the things this check covers went wrong is said, starting with the id:
                // an id such as "M1.1" was refused seven times in a row under one sentence that
                // named neither the item nor the rule (2026-11-28).
                if i.id.is_empty() || !i.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
                    return Err(bad(&crate::tr!("plan.err.item_id", id = format!("{:?}", i.id))));
                }
                return Err(bad(crate::locale::text("plan.err.item_fields")));
            }
        }
        let report: Report = self.synthesis.clone().into_iter().collect();
        if Report::parse(&report_text(&report)).ok().as_ref() != Some(&report) {
            return Err(bad(crate::locale::text("plan.err.synthesis_shape")));
        }
        if self.synthesis.get("exploration_checklist")
            != Some(
                &self
                    .items
                    .iter()
                    .map(|i| i.id.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        {
            return Err(bad(crate::locale::text("plan.err.checklist")));
        }
        if ["approved", "plan_revision", "plan_digest"]
            .iter()
            .any(|k| self.synthesis.contains_key(*k))
        {
            return Err(bad(crate::locale::text("plan.err.core_fields")));
        }
        Ok(())
    }
}
impl Project {
    pub fn approved_plan(&self) -> Option<&PlanState> {
        self.current_chain()?.approved_plan.as_ref()
    }
    fn plan_mut(&mut self) -> Result<&mut PlanState, String> {
        let crate::project::WorldGraph::Chains(chains) = &mut self.world else {
            return Err(bad(crate::locale::text("plan.err.not_profile")));
        };
        chains
            .last_mut()
            .and_then(|c| c.approved_plan.as_mut())
            .ok_or_else(|| bad(crate::locale::text("plan.err.no_auto_migration")))
    }
    pub fn propose_plan(&mut self, draft: Draft) -> Result<Proposal, String> {
        draft.validate()?;
        let c = self.current_cycle();
        let at = c
            .step_now_open()
            .ok_or_else(|| bad(crate::locale::text("plan.err.open_synthesis_first")))?;
        if c.kind() != CycleKind::Interview
            || c.steps().node(at).unwrap().kind != NodeKind::Synthesis
        {
            return Err(bad(crate::locale::text("plan.err.open_interview_synthesis")));
        }
        // World-first order: requirements are written after the given world has been read. A plan
        // drawn before anything was run fixed its items in under three minutes in every trial and
        // the Experiments followed them for hours (2026-12-07).
        #[cfg(feature = "world-cycles")]
        if !draft.items.is_empty() && !self.current_chain().is_some_and(|chain| chain.cycles().nodes().iter()
            .any(|cycle| cycle.kind() == CycleKind::Explore && cycle.is_closed())) {
            return Err(bad(crate::locale::text("plan.err.explore_first")));
        }
        let target = c.step_ref(at).to_string();
        let state = self
            .approved_plan()
            .ok_or_else(|| bad(crate::locale::text("plan.err.no_auto_migration")))?;
        // Exploration contract: a Chain is proposed closed as a success only when every problem of
        // the plan has an Experiment that closed as a success. Which Experiment served which
        // problem is already in the record; whether its success was deserved is not judged here.
        if state.exploration() && draft.synthesis.get("chain_verdict").map(String::as_str) == Some("success") {
            let chain = self.current_chain().expect("an approved plan lives in a Chain");
            let cycle_of = |execution: &Execution| chain.cycles().nodes().iter().find(|cycle| cycle.id().to_ref().to_string() == execution.cycle_ref);
            let open: Vec<&str> = draft.items.iter().filter(|item| !state.linked(&item.id).any(|execution| cycle_of(execution)
                .is_some_and(|cycle| cycle.is_closed() && cycle.report().and_then(|report| report.get("verdict")) == Some("success"))))
                .map(|item| item.id.as_str()).collect();
            if !open.is_empty() {
                return Err(bad(&crate::tr!("plan.err.closing_success_needs_experiments", ids = open.join(", "))));
            }
            // A success that saw less than the item's own observation does not solve the item.
            let weaker: Vec<&str> = draft.items.iter().filter(|item| !state.linked(&item.id).any(|execution| cycle_of(execution).is_some_and(solves_item)))
                .map(|item| item.id.as_str()).collect();
            if !weaker.is_empty() {
                return Err(bad(&crate::tr!("plan.err.success_not_same", items = weaker.join(", "))));
            }
        }
        // A Chain is not proposed closed while its Interview named something still to try or to run:
        // that is a new problem of the plan, so the proposal adds it and the work goes on. Only an
        // Interview that named nothing (or none) closes the Chain, as a success or a failure.
        if state.exploration() && draft.synthesis.get("chain_verdict").is_some()
            && self.interpreted("untried").is_some_and(|untried| !untried.trim().is_empty() && said_none(&untried).is_none()) {
            return Err(bad(crate::locale::text("plan.err.failure_with_untried")));
        }
        if let Some(last) = state.proposals.last().filter(|p| p.synthesis_ref == target) {
            if last.draft == draft {
                return Ok(last.clone());
            }
        }
        let mut p = Proposal {
            revision: u32::try_from(state.proposals.len() + 1).map_err(|_| bad(crate::locale::text("plan.err.revision_limit")))?,
            base_revision: state
                .active(self.current_chain().unwrap())
                .map(|p| p.revision),
            synthesis_ref: target,
            draft,
            digest: String::new(),
            receipt: None,
        };
        p.digest = p.hash();
        let mut next = self.clone();
        next.plan_mut()?.proposals.push(p.clone());
        next.approved_plan()
            .unwrap()
            .validate(next.current_chain().unwrap())?;
        // Check ordinary Synthesis grammar and lineage before asking the person to approve it.
        let mut validation = next.clone();
        validation.plan_mut()?.proposals.last_mut().unwrap().receipt = Some(Receipt {
            decision: Decision::Approve,
            source: "monitor_button".into(),
        });
        let report = validation
            .approved_plan()
            .unwrap()
            .proposals
            .last()
            .unwrap()
            .report()?;
        validation
            .close_action_step(report)
            .map_err(|e| bad(&e.to_string()))?;
        *self = next;
        Ok(p)
    }
    // Only the capability-checked MCP App adapter may record human input. No public agent/CLI setter.
    #[cfg(feature = "approved-plan")]
    pub(crate) fn decide_plan(
        &mut self,
        revision: u32,
        digest: &str,
        decision: Decision,
    ) -> Result<Proposal, String> {
        self.decide_plan_from(revision, digest, decision, crate::approval_source::MONITOR)
    }
    /// The same decision with the channel it came through (`crate::approval_source`).
    #[cfg(feature = "approved-plan")]
    pub(crate) fn decide_plan_from(
        &mut self,
        revision: u32,
        digest: &str,
        decision: Decision,
        source: &str,
    ) -> Result<Proposal, String> {
        let p = self
            .approved_plan()
            .and_then(|s| s.current(self))
            .ok_or_else(|| bad(crate::locale::text("plan.err.no_synthesis_to_approve")))?;
        if p.revision != revision || p.digest != digest {
            return Err(bad(crate::locale::text("plan.err.proposal_changed")));
        }
        if let Some(r) = &p.receipt {
            if r.decision != decision {
                return Err(bad(crate::locale::text("plan.err.response_final")));
            }
            return Ok(p.clone());
        }
        let p = self.plan_mut()?.proposals.last_mut().unwrap();
        p.receipt = Some(Receipt {
            decision,
            source: source.into(),
        });
        Ok(p.clone())
    }
    /// Whether this Chain already has an approved plan: the Interview now open is then a later one.
    pub fn plan_approved_in_chain(&self) -> bool {
        self.approved_plan().zip(self.current_chain()).is_some_and(|(state, chain)| state.active(chain).is_some())
    }
    /// The major problems the nearest closed Interpretation of the current Cycle listed, as written.
    pub fn listed_major_problems(&self) -> Option<String> {
        self.interpreted("major_problems")
    }
    /// A field the nearest closed Interpretation of the current Cycle wrote, as written.
    pub fn interpreted(&self, field: &str) -> Option<String> {
        let cycle = self.current_cycle();
        cycle.steps().nodes().iter().rev().filter(|node| node.kind == NodeKind::Interpretation)
            .find_map(|node| node.report.as_ref()?.get(field).map(str::to_owned))
    }
    /// The items of the Chain's approved plan that no Experiment has closed as a success yet, each
    /// with the last Cycle linked to it (if any). Empty outside an exploration Chain with a plan.
    pub fn unsolved_items(&self) -> Vec<(Item, Option<crate::CycleRef>)> {
        let (Some(state), Some(chain)) = (self.approved_plan(), self.current_chain()) else { return Vec::new() };
        let Some(plan) = state.active(chain).filter(|_| state.exploration()) else { return Vec::new() };
        let cycle_of = |execution: &Execution| chain.cycles().nodes().iter().find(|cycle| cycle.id().to_ref().to_string() == execution.cycle_ref);
        plan.draft.items.iter().filter(|item| !state.linked(&item.id).any(|execution| cycle_of(execution).is_some_and(solves_item)))
            .map(|item| (item.clone(), state.linked(&item.id).filter_map(|execution| cycle_of(execution)).last().map(|cycle| cycle.id().to_ref())))
            .collect()
    }
    /// Where a failure was seen on an item in this Chain: each Outcome of an Experiment linked to it
    /// that said failure, a step revisit's included (the record keeps them). An item with one is not
    /// waiting to be observed: the work already showed it unmet, and what it asks for is another way
    /// to meet it. KS trials closed with untried none over their own failing stand-ins (2026-12-01, B5).
    pub fn failures_seen(&self, requirement_id: &str) -> Vec<crate::StepRef> {
        let (Some(state), Some(chain)) = (self.approved_plan(), self.current_chain()) else { return Vec::new() };
        state.linked(requirement_id)
            .filter_map(|execution| chain.cycles().nodes().iter().find(|cycle| cycle.id().to_ref().to_string() == execution.cycle_ref))
            .flat_map(|cycle| cycle.steps().nodes().iter()
                .filter(|node| node.kind == NodeKind::Outcome && node.report.as_ref().and_then(|report| report.get("verdict")) == Some("failure"))
                .map(|node| cycle.step_ref(node.id)))
            .collect()
    }
    /// The failures of [`Self::failures_seen`] whose own Analysis said the check was the item's
    /// observation itself (against_item: same). Only these show the item unmet. A failure on an
    /// input the work made for itself shows the method's limit on that input: whether the request
    /// asks for that input is the model's to judge. A KS trial piled up 23 failures on stand-ins it
    /// had set just past its own method's limit, none of which could be let go, and spent three
    /// hours on them (2026-12-06).
    pub fn failures_on_item(&self, requirement_id: &str) -> Vec<crate::StepRef> {
        let (Some(state), Some(chain)) = (self.approved_plan(), self.current_chain()) else { return Vec::new() };
        state.linked(requirement_id)
            .filter_map(|execution| chain.cycles().nodes().iter().find(|cycle| cycle.id().to_ref().to_string() == execution.cycle_ref))
            .flat_map(|cycle| {
                let nodes = cycle.steps().nodes();
                nodes.iter().enumerate()
                    .filter(|(_, node)| node.kind == NodeKind::Outcome && node.report.as_ref().and_then(|report| report.get("verdict")) == Some("failure"))
                    .filter(|(at, _)| nodes[..*at].iter().rev().find(|node| node.kind == NodeKind::Analysis)
                        .and_then(|node| node.report.as_ref()?.get("against_item")).is_some_and(says_same))
                    .map(|(_, node)| cycle.step_ref(node.id)).collect::<Vec<_>>()
            })
            .collect()
    }
    /// A field of the last reading (Analysis) of the Chain's last Explore, as written.
    #[cfg(feature = "world-cycles")]
    pub fn explored(&self, field: &str) -> Option<String> {
        self.current_chain()?.cycles().nodes().iter().rev().find(|cycle| cycle.kind() == crate::CycleKind::Explore)?
            .steps().nodes().iter().rev().filter(|node| node.kind == NodeKind::Analysis)
            .find_map(|node| node.report.as_ref()?.get(field).map(str::to_owned))
    }
    /// The commands of the earlier checks on this item whose Analysis did not say the problem was
    /// solved: the inputs the work has already been changed against.
    #[cfg(feature = "world-cycles")]
    pub fn unsolved_checks(&self, requirement_id: &str) -> Vec<String> {
        let (Some(state), Some(chain)) = (self.approved_plan(), self.current_chain()) else { return Vec::new() };
        let mut seen = Vec::new();
        for cycle in state.linked(requirement_id).filter_map(|execution| chain.cycles().nodes().iter().find(|cycle| cycle.id().to_ref().to_string() == execution.cycle_ref)) {
            let nodes = cycle.steps().nodes();
            for (at, node) in nodes.iter().enumerate().filter(|(_, node)| node.kind == NodeKind::Analysis && node.is_closed()) {
                if node.report.as_ref().and_then(|report| report.get("problem_solved")).is_some_and(|said| said.trim().to_lowercase().starts_with("true")) { continue; }
                if let Some(command) = nodes[..at].iter().rev().find(|node| node.kind == NodeKind::Verify).and_then(|node| node.report.as_ref()?.get("command")) {
                    let command = command.split_whitespace().collect::<Vec<_>>().join(" ");
                    if !command.is_empty() && !seen.contains(&command) { seen.push(command); }
                }
            }
        }
        seen
    }
    /// What earlier Experiments of this Chain said to keep (guardrail) when they changed a file
    /// this Experiment's Hypothesis changes again: (Cycle, guardrail). Files are matched by name.
    /// A reader was written to repair a stale view silently under "do not quarantine a valid but
    /// inconsistent view", and ten minutes later another Experiment made it quarantine (2026-12-10).
    #[cfg(feature = "world-cycles")]
    pub fn earlier_guardrails(&self) -> Vec<(String, String)> {
        let Some(chain) = self.current_chain() else { return Vec::new() };
        let current = self.current_cycle();
        let files = |change: &str| -> BTreeSet<String> {
            change.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '`' | '\'' | '"' | '[' | ']'))
                .map(|word| word.trim_end_matches(['.', ':']).rsplit('/').next().unwrap_or("").to_owned())
                .filter(|name| name.rsplit_once('.').is_some_and(|(stem, ext)| !stem.is_empty() && (1..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric()) && ext.chars().any(|c| c.is_ascii_alphabetic())))
                .collect()
        };
        let said = |cycle: &crate::Cycle, field: &str| cycle.steps().nodes().iter().rev().filter(|node| node.kind == NodeKind::Hypothesis && node.is_closed())
            .find_map(|node| node.report.as_ref()?.get(field).map(str::to_owned)).unwrap_or_default();
        let mine = files(&said(current, "change"));
        if mine.is_empty() { return Vec::new(); }
        let mut kept = Vec::new();
        for cycle in chain.cycles().nodes().iter().filter(|cycle| cycle.kind() == crate::CycleKind::Experiment && cycle.id() != current.id()) {
            let guardrail = said(cycle, "guardrail").split_whitespace().collect::<Vec<_>>().join(" ");
            if guardrail.is_empty() || said_none(&guardrail).is_some() || files(&said(cycle, "change")).is_disjoint(&mine) { continue; }
            if !kept.iter().any(|(_, was): &(String, String)| *was == guardrail) { kept.push((cycle.id().to_ref().to_string(), guardrail)); }
        }
        kept
    }
    /// Whether the Explore recorded a measure of the request's own (a time, an error, a count
    /// against a line): only then is the measure asked for apart, by answer and by building path.
    #[cfg(feature = "world-cycles")]
    pub fn explored_measure(&self) -> bool {
        self.explored("measure").is_some_and(|said| !said.trim().is_empty() && said_none(&said).is_none())
    }
    /// The answers the Explore recorded the delivered work can return (the head of each by_answer
    /// line), or none.
    #[cfg(feature = "world-cycles")]
    pub fn explored_answers(&self) -> Vec<String> {
        let Some(said) = self.explored("by_answer").filter(|said| said_none(said).is_none()) else { return Vec::new() };
        // One answer per line, or several on a line parted by ';' outside brackets. A line counts
        // only when its head is parted from what was seen of it: "(a.md; b.md)." once gave a file
        // name as an answer, and every Analysis was held to it (2026-12-10).
        let mut lines = vec![String::new()];
        let mut depth = 0usize;
        for c in said.chars() {
            match c {
                '(' | '[' => { depth += 1; lines.last_mut().unwrap().push(c); }
                ')' | ']' => { depth = depth.saturating_sub(1); lines.last_mut().unwrap().push(c); }
                '\n' => { depth = 0; lines.push(String::new()); }
                ';' if depth == 0 => lines.push(String::new()),
                _ => lines.last_mut().unwrap().push(c),
            }
        }
        lines.iter().filter_map(|line| {
            let at = line.find('—').or_else(|| line.find(" - ")).or_else(|| line.find(':'))?;
            let head = line[..at].trim().trim_start_matches(['-', '*', ' ']).trim();
            (!head.is_empty() && head.chars().count() <= 40 && !head.contains(['(', ')'])).then(|| head.to_owned())
        }).collect()
    }
    /// A field of what the Chain's Survey noted (its last Interpretation), as written.
    #[cfg(feature = "world-cycles")]
    pub fn surveyed(&self, field: &str) -> Option<String> {
        self.current_chain()?.cycles().nodes().iter().rev().find(|cycle| cycle.kind() == crate::CycleKind::Survey)?
            .steps().nodes().iter().rev().filter(|node| node.kind == NodeKind::Interpretation)
            .find_map(|node| node.report.as_ref()?.get(field).map(str::to_owned)).filter(|said| !said.trim().is_empty())
    }
    /// A field of the Chain's plan-drawing reading: the latest Interview Interpretation that
    /// wrote it. What the plan said of where the work is judged is read again by every later check.
    #[cfg(feature = "world-cycles")]
    pub fn planned(&self, field: &str) -> Option<String> {
        self.current_chain()?.cycles().nodes().iter().rev().filter(|cycle| cycle.kind() == crate::CycleKind::Interview)
            .flat_map(|cycle| cycle.steps().nodes().iter().rev()).filter(|node| node.kind == NodeKind::Interpretation)
            .find_map(|node| node.report.as_ref()?.get(field).map(str::to_owned)).filter(|said| !said.trim().is_empty())
    }
    /// A field of the first Hypothesis, among the Experiments linked to an item, that wrote it:
    /// the ways the work named before it took one, in its own words.
    #[cfg(feature = "world-cycles")]
    pub fn first_way(&self, requirement_id: &str, field: &str) -> Option<String> {
        let (state, chain) = (self.approved_plan()?, self.current_chain()?);
        state.linked(requirement_id)
            .filter_map(|execution| chain.cycles().nodes().iter().find(|cycle| cycle.id().to_ref().to_string() == execution.cycle_ref))
            .flat_map(|cycle| cycle.steps().nodes().iter()).filter(|node| node.kind == NodeKind::Hypothesis)
            .find_map(|node| node.report.as_ref()?.get(field).map(str::to_owned)).filter(|said| !said.trim().is_empty())
    }
    /// What each Experiment linked to an item since the last closed Interview said its next
    /// question was for and what it gave up: (Cycle, verdict, next_from, gave_up) of its last
    /// Outcome. Asked at each Outcome, the answers changed nothing there (58 of 69 said the next
    /// question came from the work's own test, 2026-12-06); they are read together where the
    /// direction is chosen.
    pub fn directions_since_interview(&self, requirement_id: &str) -> Vec<(crate::CycleRef, String, String, String)> {
        let (Some(state), Some(chain)) = (self.approved_plan(), self.current_chain()) else { return Vec::new() };
        let nodes = chain.cycles().nodes();
        let from = nodes.iter().rposition(|cycle| cycle.kind() == crate::CycleKind::Interview && cycle.report().is_some()).map_or(0, |at| at + 1);
        state.linked(requirement_id)
            .filter_map(|execution| nodes.iter().position(|cycle| cycle.id().to_ref().to_string() == execution.cycle_ref))
            .filter(|at| *at >= from)
            .filter_map(|at| {
                let cycle = &nodes[at];
                let report = cycle.steps().nodes().iter().rev().find(|node| node.kind == NodeKind::Outcome)?.report.as_ref()?;
                let said = |field: &str| report.get(field).map(|v| v.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
                (!said("next_from").is_empty() || !said("gave_up").is_empty()).then(|| (cycle.id().to_ref(), said("verdict"), said("next_from"), said("gave_up")))
            })
            .collect()
    }
    /// The Synthesis Report as it will be recorded: the approval fields (`approved`, `plan_revision`,
    /// `plan_digest`) left out are filled from the recorded approval, and everything else must be the
    /// approved close_report. A digest retyped by hand lost characters or ran on for minutes
    /// (2026-11-30), so the agent need not type it, and a difference names its field.
    pub(crate) fn complete_plan_close(&self, kind: NodeKind, mut report: Report) -> Result<Report, String> {
        let Some(s) = self.approved_plan() else {
            return Ok(report);
        };
        if kind != NodeKind::Synthesis {
            return Ok(report);
        }
        let p = s
            .current(self)
            .ok_or_else(|| bad(crate::locale::text("plan.err.propose_then_wait")))?;
        let approved = p.report()?;
        for field in ["approved", "plan_revision", "plan_digest"] {
            if !report.has(field) && let Some(value) = approved.get(field) { report.insert(field, value); }
        }
        if approved == report { return Ok(report); }
        // A Report that differs from the approval is an input to correct, not an approval state to
        // wait on, so this reason carries no approval-state marker.
        let mut names: Vec<&str> = approved.field_names().chain(report.field_names()).collect();
        names.sort_unstable();
        names.dedup();
        let field = names.into_iter().find(|name| approved.get(name) != report.get(name)).unwrap_or_default();
        let (stored, received) = match (approved.get(field), report.get(field)) {
            (Some(stored), Some(received)) => around_difference(stored, received),
            (stored, received) => (stored.map_or("—".into(), |s| serde_json::to_string(s).unwrap()), received.map_or("—".into(), |s| serde_json::to_string(s).unwrap())),
        };
        Err(crate::tr!("plan.err.close_field", field = field, stored = stored, received = received))
    }
    /// What the Experiment about to open is bound to. The item queue picks its first pending
    /// item and takes no input. The exploration contract picks nothing: the caller names an
    /// approved requirement of the active revision, and that link is checked here.
    pub(crate) fn next_plan_execution(&self, link: Option<&ExperimentLink>) -> Result<Option<PlanBinding>, String> {
        let Some(s) = self.approved_plan() else {
            return match link {
                Some(_) => Err(link_bad(crate::locale::text("plan.err.link_outside_contract"))),
                None => Ok(None),
            };
        };
        let c = self.current_chain().unwrap();
        if !s.exploration() && link.is_some() {
            return Err(link_bad(crate::locale::text("plan.err.link_outside_contract")));
        }
        let p = self.plan_ready()?.expect("a ledger has an active revision once it is ready");
        if s.exploration() {
            let link = link.ok_or_else(|| link_bad(&crate::tr!("plan.err.link_required", skeleton = ExperimentLink::skeleton(Some(p)))))?;
            self.check_link(link, p)?;
            return Ok(Some(PlanBinding { revision: p.revision, item_id: link.requirement_id.clone(), selection: Some(link.selection.clone()) }));
        }
        let item = s
            .pending(c)
            .first()
            .copied()
            .ok_or_else(|| bad(crate::locale::text("plan.err.no_pending_items")))?;
        Ok(Some(PlanBinding { revision: p.revision, item_id: item.id.clone(), selection: None }))
    }
    /// The approval state an Experiment needs before anything else is looked at: no preserved
    /// re-interview request and an executable approved revision. `Ok(None)` without a ledger.
    /// Both contracts ask this first, so an approval-state refusal is never reported as a
    /// missing or wrong requirement link.
    pub(crate) fn plan_ready(&self) -> Result<Option<&Proposal>, String> {
        let Some(s) = self.approved_plan() else { return Ok(None); };
        let c = self.current_chain().unwrap();
        if !s.awaiting_interview(c).is_empty() {
            return Err(bad(crate::locale::text("plan.err.reinterview_pending")));
        }
        s.active(c).map(Some).ok_or_else(|| bad(crate::locale::text("plan.err.close_outcome_first")))
    }
    /// The link must name the active revision of **this** Chain exactly, and one of its
    /// requirements. A digest that belongs elsewhere is named as such: another Chain's approval
    /// is evidence to read, never permission to execute here, and an older revision of this
    /// Chain was superseded by a later approval.
    fn check_link(&self, link: &ExperimentLink, active: &Proposal) -> Result<(), String> {
        link.selection.validate()?;
        if link.revision != active.revision || link.digest != active.digest {
            let current = self.current_chain().map(|c| c.id());
            if let Some(other) = self.chains().iter().find(|chain| Some(chain.id()) != current
                && chain.approved_plan.as_ref().is_some_and(|s| s.proposals.iter().any(|p| p.digest == link.digest)))
            {
                return Err(link_bad(&crate::tr!("plan.err.link_other_chain", chain = other.id(), revision = active.revision)));
            }
            let state = self.approved_plan().unwrap();
            if state.proposals.iter().any(|p| p.revision != active.revision
                && (p.digest == link.digest || p.revision == link.revision))
            {
                return Err(link_bad(&crate::tr!("plan.err.link_stale", given = link.revision, revision = active.revision)));
            }
            return Err(link_bad(&crate::tr!("plan.err.link_mismatch", revision = active.revision)));
        }
        if !active.draft.items.iter().any(|i| i.id == link.requirement_id) {
            let ids = active.draft.items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>().join(", ");
            return Err(link_bad(&crate::tr!("plan.err.link_unapproved", id = format!("{:?}", link.requirement_id), revision = active.revision, ids = ids)));
        }
        Ok(())
    }
    pub(crate) fn bind_plan_execution(&mut self, binding: PlanBinding, cycle_ref: String) {
        self.plan_mut().unwrap().executed_cycles.push(Execution {
            cycle_ref,
            revision: binding.revision,
            item_id: binding.item_id,
            selection: binding.selection,
        });
    }
    /// Whether the current Chain links Experiments to requirements (exploration contract).
    pub fn exploration_contract(&self) -> bool {
        self.approved_plan().is_some_and(PlanState::exploration)
    }
    /// The selection statements recorded when the current Experiment was linked, if any.
    pub fn current_plan_selection(&self) -> Option<&Selection> {
        let cycle = self.current_cycle().id().to_ref().to_string();
        self.approved_plan()?.executed_cycles.iter().find(|e| e.cycle_ref == cycle)?.selection.as_ref()
    }
    pub fn request_plan_interview(&mut self, reason: String) -> Result<(), String> {
        if reason.trim().is_empty()
            || reason.len() > 4096
            || self.current_cycle().kind() != CycleKind::Experiment
        {
            return Err(bad(crate::locale::text("plan.err.reinterview_reason")));
        }
        let request = ReinterviewRequest {
            cycle_ref: self.current_cycle().id().to_ref().to_string(),
            reason,
        };
        let state = self.plan_mut()?;
        if !state.reinterview_requests.contains(&request) {
            state.reinterview_requests.push(request);
        }
        Ok(())
    }
    pub fn current_plan_item(&self) -> Option<&Item> {
        let state = self.approved_plan()?;
        let e = state
            .executed_cycles
            .iter()
            .find(|e| e.cycle_ref == self.current_cycle().id().to_ref().to_string())?;
        state
            .proposals
            .iter()
            .find(|p| p.revision == e.revision)?
            .draft
            .items
            .iter()
            .find(|i| i.id == e.item_id)
    }
    /// The documents of every plan revision this project has proposed. GIL saves the bound one when
    /// a Verify opens; a file holding one of the others is an earlier save of its own.
    pub(crate) fn plan_documents(&self) -> Vec<String> {
        self.approved_plan().map(|state| state.proposals.iter().map(Proposal::document).collect()).unwrap_or_default()
    }
    pub fn plan_document(&self) -> Option<String> {
        let state = self.approved_plan()?;
        let e = state
            .executed_cycles
            .iter()
            .find(|e| e.cycle_ref == self.current_cycle().id().to_ref().to_string())?;
        state
            .proposals
            .iter()
            .find(|p| p.revision == e.revision)
            .map(Proposal::document)
    }
}

#[cfg(test)]
impl Project {
    /// Test fixture only: the first Chain as a build without the exploration contract opened it.
    pub(crate) fn as_item_queue_for_test(mut self) -> Self {
        self.plan_mut().expect("approved-plan profile").contract = None;
        self
    }
}

/// A checked binding waiting for the Cycle it belongs to. Built only by `next_plan_execution`.
pub(crate) struct PlanBinding {
    revision: u32,
    item_id: String,
    selection: Option<Selection>,
}

#[cfg(all(test, feature = "approved-plan"))]
pub(crate) mod tests;
#[cfg(all(test, feature = "exploration-flow"))]
mod exploration_tests;

pub(crate) fn report_text(report: &Report) -> String {
    report
        .field_names()
        .map(|key| {
            format!(
                "{key}: |\n{}\n",
                report
                    .get(key)
                    .unwrap()
                    .split('\n')
                    .map(|line| format!("  {line}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        })
        .collect()
}


/// Whether this Experiment solved the item it served: it closed as a success, and its Analysis set
/// what it saw beside the approved item's observation as `same`. A success of a check easier than
/// the item (a stand-in, a narrower benchmark) closed Chains as successes with the graded criterion
/// never observed (2026-11-30); it leaves the item unsolved, so a later Interview asks what is left
/// untried. An Analysis written before `against_item` existed counts as `same`.
fn solves_item(cycle: &crate::Cycle) -> bool {
    if !cycle.is_closed() || cycle.report().and_then(|report| report.get("verdict")) != Some("success") { return false; }
    let against = cycle.steps().nodes().iter().rev().find(|node| node.kind == NodeKind::Analysis)
        .and_then(|node| node.report.as_ref()).and_then(|report| report.get("against_item"));
    against.is_none_or(says_same)
}

#[cfg(test)]
mod none_tests {
    use super::{said_none, says_same};

    /// untried is written for each unsolved item, so "SPEED: none" is a none. It closed the
    /// Interpretation as a closing one and then refused the proposal as something still to try
    /// (2026-11-30).
    #[test]
    fn a_none_written_for_each_item_is_a_none() {
        assert_eq!(said_none("none"), Some(""));
        assert_eq!(said_none("none — the grader is hidden"), Some("the grader is hidden"));
        assert!(said_none("SPEED: none").is_some());
        assert!(said_none("SPEED: none\nAPI: none — every method was compared").is_some());
        assert!(said_none("SPEED: none; API: None.").is_some());
        assert_eq!(said_none("SPEED: none"), Some(""), "no reason is given, so why_nothing_more is still asked for");
        assert!(said_none("SPEED: none — the seeds are hidden").is_some_and(|why| !why.is_empty()));
        assert!(said_none("SPEED: none\nAPI: run the full differential suite").is_none(), "one item still has a method");
        assert!(said_none("nonexistent edge cases").is_none());
        assert!(said_none("SPEED: rerun on isomorphic pairs").is_none());
        // A field sent as a list is stored as points.
        assert!(said_none("- SPEED: none\n- API: none").is_some());
        assert!(said_none("- none — the grader is hidden").is_some());
        assert!(said_none("- SPEED: none\n- API: run the suite").is_none());
    }

    #[test]
    fn same_written_as_a_point_is_same() {
        assert!(says_same("same"));
        assert!(says_same("- same\n- seen on the grader's own kind of input"));
        assert!(says_same("Same: the full suite"));
        assert!(!says_same("- narrower: mocked form"));
        assert!(!says_same("sameish"));
    }
}

#[cfg(test)]
mod copy_tests {
    /// A copied item that differs late in a long observation showed two excerpts cut before the
    /// difference, under the stored name `done_when` (two wasted proposals, 2026-11-30).
    #[test]
    fn a_changed_copy_shows_the_difference_under_its_wire_name() {
        let head = "Differential checks agree on is_isomorphic, returned mapping validity, and complete all-isomorphism mapping sets for directed graphs, undirected graphs, ";
        let stored = format!("{head}isolated and empty graphs.");
        let received = format!("{head}isolates, empties.");
        let (a, b) = super::around_difference(&stored, &received);
        assert!(a.contains("isolated and empty") && b.contains("isolates, empties"), "{a} / {b}");
        assert!(a.starts_with('…') && b.starts_with('…'), "{a} / {b}");
        let short = super::around_difference("abc", "abd");
        assert_eq!(short, ("\"abc\"".to_string(), "\"abd\"".to_string()));
    }
}
