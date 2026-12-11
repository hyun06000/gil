//! Real Chain containment and approval-linked closure. Serial successors retain their parent and immutable handoff.
//! Cycle lineage lives inside the container; it is not Chain ownership.
use crate::{ChainRef, CycleKind, CycleRef, Cycles, ExistenceRef, Report, SnapshotRef, StepRef};

/// What an Experiment's Cycle Report and a Chain Report both say beside verdict and direction.
pub const REFLECTIVE: [&str; 2] = ["analysis", "reflection"];
/// The direction fields of a Chain Report.
const DIRECTION: [&str; 3] = ["next_direction.action", "next_direction.reason", "next_direction.target_cycle_ref"];

#[derive(Debug, Clone)]
pub struct Chain {
    id: ChainRef,
    existence: ExistenceRef,
    parent: Option<ChainRef>,
    entry: SnapshotRef,
    report: Option<Report>,
    pub(crate) cycles: Cycles,
    pub(crate) approved_plan: Option<crate::approved_plan::PlanState>,
}

impl Chain {
    pub(crate) fn start(cycles: Cycles) -> Self {
        let first = &cycles.nodes()[0];
        let mut chain = Self::restore(
            ChainRef::new(1).unwrap(),
            first.existence(),
            first.entry_snapshot(),
            None,
            cycles,
        );
        if cfg!(feature = "approved-plan") { chain.approved_plan = Some(crate::approved_plan::PlanState::for_new_chain()); }
        chain
    }
    pub(crate) fn restore(
        id: ChainRef,
        existence: ExistenceRef,
        entry: SnapshotRef,
        parent: Option<ChainRef>,
        cycles: Cycles,
    ) -> Self {
        Self {
            id,
            existence,
            parent,
            entry,
            report: None,
            approved_plan: None,
            cycles,
        }
    }
    pub fn id(&self) -> ChainRef {
        self.id
    }
    pub fn existence(&self) -> ExistenceRef {
        self.existence
    }
    pub fn entry_snapshot(&self) -> SnapshotRef {
        self.entry
    }
    pub fn exit_snapshot(&self) -> Option<SnapshotRef> {
        self.report
            .as_ref()
            .and(self.cycles.current().exit_snapshot())
    }
    pub fn journey(&self) -> Option<crate::JourneyRef> {
        self.report.as_ref().and(self.cycles.current().journey())
    }
    pub fn is_closed(&self) -> bool {
        self.report.is_some()
    }
    pub fn report(&self) -> Option<&Report> {
        self.report.as_ref()
    }

    pub fn awaiting_report(&self) -> bool {
        !self.is_closed()
            && self.cycles.current().is_closed()
            && self.cycles.current().declared_action() == Some("close_chain")
    }
    /// The closing Synthesis the user approved and the Chain verdict it carries, once the
    /// Closing Interview is closed toward `close_chain`. Read from the record; nothing is judged.
    pub fn approved_closing(&self) -> Option<(String, &str)> {
        let cycle = self.cycles.current();
        cycle
            .report()
            .and_then(|report| cycle.closing_synthesis(report).ok())
            .map(|(id, report)| (id.to_string(), report.get("chain_verdict").unwrap_or("")))
    }
    pub fn close_hint(&self) -> String {
        let (target, verdict) = self.approved_closing()
            .unwrap_or((
                crate::locale::text("chain.close_hint_target").into(),
                "<success|failure>",
            ));
        crate::tr!("chain.close_hint", marker = crate::locale::text("receipt.marker.chain_report"), verdict = verdict, target = target)
    }

    pub(crate) fn close(&mut self, report: Report) -> Result<(), ChainError> {
        if self.is_closed() {
            return Err(ChainError::AlreadyClosed);
        }
        self.check_report(&report)?;
        // Under the exploration contract the Chain Report carries what an Experiment's Cycle
        // Report carries: the analysis, the reflection and what follows. Checked when the Report
        // is submitted, so Chains closed before this form existed still load.
        if self.approved_plan.as_ref().is_some_and(|plan| plan.exploration()) {
            for field in REFLECTIVE.iter().chain(&DIRECTION[..2]) {
                if report.get(field).is_none_or(|value| value.trim().is_empty()) {
                    return Err(ChainError::Invalid(match *field {
                        "analysis" => "analysis must not be empty: say for each major problem whether it was solved, not solved or could not be judged",
                        "reflection" => "reflection must not be empty: say why it went this way and what you would do differently",
                        "next_direction.action" => "next_direction.action must be end, open_chain or revisit",
                        _ => "next_direction.reason must not be empty: for a failure that ends, say why nothing more is tried",
                    }));
                }
            }
        }
        self.report = Some(report);
        Ok(())
    }

    fn check_report(&self, report: &Report) -> Result<(), ChainError> {
        let invalid = |why| ChainError::Invalid(why);
        let cycle = self.cycles.current();
        if !cycle.is_closed() || self.cycles.pending_revisit().is_some() {
            return Err(invalid("close the approved Closing Interview first"));
        }
        let (expected, synthesis) = cycle
            .closing_synthesis(
                cycle
                    .report()
                    .ok_or_else(|| invalid("missing Cycle Report"))?,
            )
            .map_err(|_| invalid("current Cycle is not a successful approved Closing Interview"))?;
        let target: StepRef = report
            .get("closing_synthesis_ref")
            .unwrap_or("")
            .parse()
            .map_err(|_| invalid("closing_synthesis_ref must be a canonical Step reference"))?;
        if target != expected || !self.owns(target.cycle()) {
            return Err(invalid(
                "closing_synthesis_ref must be the current Closing Interview's final approved Synthesis",
            ));
        }
        if report.get("verdict") != synthesis.get("chain_verdict") {
            return Err(invalid(
                "Chain verdict must match the approved Synthesis chain_verdict",
            ));
        }
        if report
            .get("handoff_summary")
            .is_none_or(|value| value.trim().is_empty())
        {
            return Err(invalid("handoff_summary must not be empty"));
        }
        if report.field_names().any(|key| !["verdict", "closing_synthesis_ref", "handoff_summary"].contains(&key)
            && !REFLECTIVE.contains(&key) && !DIRECTION.contains(&key))
        {
            return Err(invalid(
                "Chain Report accepts verdict, closing_synthesis_ref, handoff_summary, analysis, reflection and next_direction (action, reason, target_cycle_ref)",
            ));
        }
        // What follows the Chain is written with it, as a Cycle Report writes what follows the Cycle.
        match report.get("next_direction.action") {
            None | Some("end" | "open_chain") => {
                if report.has("next_direction.target_cycle_ref") {
                    return Err(invalid("next_direction.target_cycle_ref belongs to revisit only"));
                }
            }
            Some("revisit") => {
                if report.get("verdict") != Some("failure") {
                    return Err(invalid("a Chain goes back only when its verdict is failure; a success ends or opens a new Chain"));
                }
                if self.revisit_world_of(report).is_none() {
                    return Err(invalid("revisit needs next_direction.target_cycle_ref: a closed Cycle of this Chain (cycle:C<number>) whose world the next Chain starts from"));
                }
            }
            Some(_) => return Err(invalid("next_direction.action of a Chain Report is end, open_chain or revisit")),
        }
        Ok(())
    }

    /// The world a Chain Report's `revisit` names: the Exit of a closed Cycle this Chain owns.
    fn revisit_world_of(&self, report: &Report) -> Option<SnapshotRef> {
        let target: CycleRef = report.get("next_direction.target_cycle_ref")?.parse().ok()?;
        self.cycles.nodes().iter().find(|cycle| cycle.id().to_ref() == target && cycle.is_closed())?.exit_snapshot()
    }

    /// **The world the Chain after this one starts from.** Its Exit, unless its Report goes back:
    /// then the world of the Cycle it named. The Chain itself stays closed as it was judged; only
    /// the world returns (every going back returns the world and lets the self move on).
    pub fn successor_entry(&self) -> Option<SnapshotRef> {
        let report = self.report.as_ref()?;
        if report.get("next_direction.action") == Some("revisit") { return self.revisit_world_of(report); }
        self.exit_snapshot()
    }
    /// The direction a closed Chain's Report wrote, if it wrote one.
    pub fn declared_action(&self) -> Option<&str> {
        self.report.as_ref()?.get("next_direction.action")
    }

    pub(crate) fn validate_state(
        &self,
        owner: ExistenceRef,
        journey: crate::JourneyRef,
    ) -> Result<(), ChainError> {
        if let Some(plan) = &self.approved_plan { plan.validate(self).map_err(ChainError::Plan)?; }
        else if self.cycles.nodes().iter().flat_map(|c| c.steps().nodes()).any(|n| n.report.as_ref().is_some_and(|r| r.has("plan_revision") || r.has("plan_digest"))) {
            return Err(ChainError::Invalid("approval ledger is missing; do not downgrade planned records"));
        }
        Self::validate(self.id, self.existence, self.entry, &self.cycles, owner)?;
        for cycle in self.cycles.nodes() {
            if cycle.declared_action() == Some("close_chain")
                && cycle.id() != self.cycles.current_id()
            {
                return Err(ChainError::Invalid(
                    "a Closing Interview cannot be left behind",
                ));
            }
        }
        if let Some(report) = &self.report {
            self.check_report(report)?;
            if self.journey().is_none_or(|at| at.existence() != journey.existence() || at.revision() > journey.revision()) {
                return Err(ChainError::Invalid(
                    "closed Chain Journey must belong to its owner and not be in the future",
                ));
            }
        }
        Ok(())
    }
    pub fn parent(&self) -> Option<ChainRef> {
        self.parent
    }
    pub fn cycles(&self) -> &Cycles {
        &self.cycles
    }
    pub fn current_cycle(&self) -> CycleRef {
        self.cycles.current_id().to_ref()
    }
    pub fn owns(&self, cycle: CycleRef) -> bool {
        self.cycles
            .nodes()
            .iter()
            .any(|node| node.id().to_ref() == cycle)
    }
    pub(crate) fn validate(
        id: ChainRef,
        owner: ExistenceRef,
        entry: SnapshotRef,
        cycles: &Cycles,
        current_owner: ExistenceRef,
    ) -> Result<(), ChainError> {
        let Some(first) = cycles.nodes().first() else {
            return Err(ChainError::Invalid("Chain has no opening Interview"));
        };
        if id.number() == 0 || (first.kind() != CycleKind::Interview && first.kind() != CycleKind::ROOT) || first.parent().is_some() {
            return Err(ChainError::Invalid(
                "the root Chain must contain its opening Interview",
            ));
        }
        if owner != current_owner
            || cycles
                .nodes()
                .iter()
                .any(|cycle| cycle.existence() != owner)
        {
            return Err(ChainError::Invalid(
                "an open Chain cannot change its Existence",
            ));
        }
        if entry != first.entry_snapshot() {
            return Err(ChainError::Invalid(
                "Chain Entry must be the opening Interview Entry",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Plan(String),
    AlreadyClosed,
    IdExhausted,
    ParentOpen(ChainRef),
    LegacyProject,
    Invalid(&'static str),
}
impl std::fmt::Display for ChainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Plan(reason) => write!(f, "{reason}"),
            Self::AlreadyClosed => f.write_str(crate::locale::text("chain.err.already_closed")),
            Self::IdExhausted => f.write_str(crate::locale::text("chain.err.id_exhausted")),
            Self::ParentOpen(id) => f.write_str(&crate::tr!("chain.err.parent_open", id = id)),
            Self::LegacyProject => f.write_str(crate::locale::text("chain.err.legacy")),
            Self::Invalid(why) => f.write_str(&crate::tr!("chain.err.invalid", why = why)),
        }
    }
}
impl std::error::Error for ChainError {}
