//! The self pool: Knowledge, Memory and Relations of one Journey (formats 12–15).
//!
//! Spec: `spec/proposals/Self_Knowledge_Memory_Objects_v0.2.md`. The world is the filesystem only;
//! everything here is the self.
//!
//! ```text
//! Knowledge  a proposition whose source is a Snapshot, a path in it and (for text) a line range
//! Memory     a proposition from outside the tracked world (claim), or a rule of conduct (rule / when),
//!            sourced to a Relation or to the agent's own reflection at a Step
//! Relations  the registry of sources: the user, outside documents, tools, graders
//! ```
//!
//! Knowledge and Memory share one pool. Every item is short-term, long-term, forgotten or replaced:
//!
//! ```text
//!   new ──▶ short ──promote──▶ long
//!           short ◀──demote─── long          long is never forgotten directly
//!           short ──forget───▶ forgotten ──recall──▶ short
//!           short/long ──revise──▶ replaced  (a new short item `replaces` it)
//! ```
//!
//! Nothing here is ever deleted or rewritten. Items and relations are append-only; each Journey
//! revision keeps the management decisions taken at that close, and the pool at any revision is
//! **derived by replaying them** — the tiers are never stored, so they cannot drift from the log.
//!
//! What this module judges is the pool's own rules. Whether a cited Snapshot or Step exists, whether a
//! path is in that Snapshot and whether a line range fits the file are asked of the caller through
//! [`Lookup`]: those answers live in the Project graph and the object store.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::refs::{KnowledgeRef, MemoryRef, RelationRef, SnapshotRef, StepRef};

// ── identities ─────────────────────────────────────────────────────────────

/// One item of the pool: `K3` or `M7`. Numbers are issued project-wide, per kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemId {
    Knowledge(KnowledgeRef),
    Memory(MemoryRef),
}

impl ItemId {
    /// The bare name, `K3` / `M7`, as items carry it and the context shows it.
    pub fn id(self) -> String {
        match self {
            ItemId::Knowledge(k) => k.id(),
            ItemId::Memory(m) => m.id(),
        }
    }

    pub fn is_knowledge(self) -> bool {
        matches!(self, ItemId::Knowledge(_))
    }

    /// Reads `K3`, `M7`, `knowledge:K3` or `memory:M7`.
    pub fn parse(text: &str) -> Option<ItemId> {
        let text = text.trim();
        if let Ok(k) = text.parse::<KnowledgeRef>() {
            return Some(ItemId::Knowledge(k));
        }
        if let Ok(m) = text.parse::<MemoryRef>() {
            return Some(ItemId::Memory(m));
        }
        if let Ok(k) = format!("{}:{text}", KnowledgeRef::KIND).parse::<KnowledgeRef>() {
            return (k.id() == text).then_some(ItemId::Knowledge(k));
        }
        if let Ok(m) = format!("{}:{text}", MemoryRef::KIND).parse::<MemoryRef>() {
            return (m.id() == text).then_some(ItemId::Memory(m));
        }
        None
    }
}

/// The qualified name, `knowledge:K3` / `memory:M7`: what every receipt, refusal and context line
/// shows, so a self item is never read as a plan's major problem `M1`.
impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ItemId::Knowledge(k) => k.fmt(f),
            ItemId::Memory(m) => m.fmt(f),
        }
    }
}

/// The form of a Memory item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryForm {
    /// A proposition from outside the tracked world.
    Claim,
    /// A rule of conduct (Retrospective Memory).
    Rule,
    /// A conditional rule: when the condition comes, then act (Prospective Memory).
    When,
}

impl MemoryForm {
    pub fn as_str(self) -> &'static str {
        match self {
            MemoryForm::Claim => "claim",
            MemoryForm::Rule => "rule",
            MemoryForm::When => "when",
        }
    }
}

/// A line range `L4-L9` (or `L4`), 1-based and inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lines {
    pub first: u32,
    pub last: u32,
}

impl Lines {
    pub fn parse(text: &str) -> Option<Lines> {
        let number = |part: &str| part.strip_prefix('L')?.parse::<u32>().ok().filter(|n| *n >= 1);
        let (first, last) = match text.trim().split_once('-') {
            Some((a, b)) => (number(a.trim())?, number(b.trim())?),
            None => {
                let n = number(text.trim())?;
                (n, n)
            }
        };
        (first <= last).then_some(Lines { first, last })
    }
}

impl fmt::Display for Lines {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.first == self.last {
            true => write!(f, "L{}", self.first),
            false => write!(f, "L{}-L{}", self.first, self.last),
        }
    }
}

/// Where an item's proposition comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// Knowledge: a file at a path in a Snapshot; a line range for text, none for images and binaries.
    World { snapshot: SnapshotRef, path: String, at: Option<Lines> },
    /// Memory: what a Relation said (or an outside source showed), and the Step where it came in.
    Relation { relation: RelationRef, said_in: StepRef },
    /// Memory: a rule the agent formed itself, and the Step where it reflected.
    Reflection { reflected_in: StepRef },
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Source::World { snapshot, path, at: Some(at) } => write!(f, "{snapshot} {path} {at}"),
            Source::World { snapshot, path, at: None } => write!(f, "{snapshot} {path}"),
            Source::Relation { relation, said_in } => write!(f, "{relation} @ {said_in}"),
            Source::Reflection { reflected_in } => write!(f, "reflected @ {reflected_in}"),
        }
    }
}

/// One Knowledge or Memory item. Never rewritten once recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfItem {
    pub id: ItemId,
    /// Memory only.
    pub form: Option<MemoryForm>,
    /// The condition of a `when` Memory.
    pub when: Option<String>,
    pub text: String,
    pub source: Source,
    /// The Step whose close recorded this item.
    pub formed_at: StepRef,
    /// The item this one revises. That item is `replaced` from this close on.
    pub replaces: Option<ItemId>,
}

/// One source in the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    pub id: RelationRef,
    /// Who or what: `participant:U1`, a document title and address, a grader.
    pub with: String,
    pub description: String,
    pub formed_at: StepRef,
}

impl Relation {
    /// A participant of the project — the user. Memory from it is protected (decision 11e).
    pub fn is_participant(&self) -> bool {
        self.with.trim().parse::<crate::refs::ParticipantRef>().is_ok()
    }
}

/// A `forget` decision. `basis` is required for Memory sourced to a participant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forget {
    pub id: ItemId,
    pub basis: Option<StepRef>,
}

/// What one close changed in the pool. Stored inside the Journey revision it made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Change {
    /// The Step whose close made this change. Every change is made at a Step close.
    pub at: Option<StepRef>,
    pub new_items: Vec<ItemId>,
    pub new_relations: Vec<RelationRef>,
    /// Short → long. May name items recorded by this same close.
    pub promote: Vec<ItemId>,
    pub keep: Vec<ItemId>,
    pub forget: Vec<Forget>,
    /// Long → short.
    pub demote: Vec<ItemId>,
    /// Forgotten or replaced → short.
    pub recall: Vec<ItemId>,
    /// The result a promote, demote or revise rests on, or that confirms an item already long: a later
    /// closed Verify, Analysis or Outcome (decided 2026-12-15; confirm and the Step kinds after the
    /// benchmark run 49424721813). A `by` on a long item this close does not demote is a confirmation.
    pub by: Vec<By>,
}

/// The Step whose result a decision on an item rests on — it bore the item out (promote) or went
/// against it (demote, revise). The Core checks that it is a closed Step after the item formed; whether
/// the result really confirms or contradicts the item is read by the model and the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct By {
    pub id: ItemId,
    pub step: StepRef,
}

impl Change {
    pub fn is_empty(&self) -> bool {
        *self == Change { at: self.at, ..Change::default() }
    }
}

/// Where an item stands in the pool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Short,
    Long,
    Forgotten,
    Replaced,
}

impl Tier {
    pub fn as_str(self) -> &'static str {
        match self {
            Tier::Short => "short",
            Tier::Long => "long",
            Tier::Forgotten => "forgotten",
            Tier::Replaced => "replaced",
        }
    }

    /// Projected into context: short and long only.
    pub fn is_held(self) -> bool {
        matches!(self, Tier::Short | Tier::Long)
    }
}

/// The self of one Journey: items, relations and the change each revision made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelfRecord {
    items: Vec<SelfItem>,
    relations: Vec<Relation>,
    changes: BTreeMap<u32, Change>,
}

impl SelfRecord {
    pub fn items(&self) -> &[SelfItem] {
        &self.items
    }

    pub fn relations(&self) -> &[Relation] {
        &self.relations
    }

    pub fn item(&self, id: ItemId) -> Option<&SelfItem> {
        self.items.iter().find(|item| item.id == id)
    }

    pub fn relation(&self, id: RelationRef) -> Option<&Relation> {
        self.relations.iter().find(|relation| relation.id == id)
    }

    /// The change recorded by that revision, if it changed the pool.
    pub fn change(&self, revision: u32) -> Option<&Change> {
        self.changes.get(&revision)
    }

    pub fn changes(&self) -> impl Iterator<Item = (u32, &Change)> {
        self.changes.iter().map(|(n, c)| (*n, c))
    }

    /// The pool as it stood **after** that revision — replayed from the start.
    pub fn pool_at(&self, revision: u32) -> BTreeMap<ItemId, Tier> {
        let mut pool = BTreeMap::new();
        for (_, change) in self.changes.range(..=revision) {
            replay(&mut pool, change, &self.items);
        }
        pool
    }

    /// The pool after the newest revision.
    pub fn pool(&self) -> BTreeMap<ItemId, Tier> {
        self.pool_at(u32::MAX)
    }

    /// The record as it stood after that revision: the items, relations and changes made up to it.
    pub(crate) fn until(&self, revision: u32) -> SelfRecord {
        let changes: BTreeMap<u32, Change> = self.changes.range(..=revision).map(|(n, c)| (*n, c.clone())).collect();
        let items: BTreeSet<ItemId> = changes.values().flat_map(|c| c.new_items.iter().copied()).collect();
        let relations: BTreeSet<RelationRef> = changes.values().flat_map(|c| c.new_relations.iter().copied()).collect();
        SelfRecord {
            items: self.items.iter().filter(|i| items.contains(&i.id)).cloned().collect(),
            relations: self.relations.iter().filter(|r| relations.contains(&r.id)).cloned().collect(),
            changes,
        }
    }

    /// The result that confirmed a long-term item: the `by` of the promote that made it long, if that
    /// promote named one. `None` for an item that is not long or was promoted without `by`.
    pub fn confirmed_by(&self, id: ItemId) -> Option<StepRef> {
        let mut confirmed = None;
        for change in self.changes.values() {
            let by = change.by.iter().find(|by| by.id == id).map(|by| by.step);
            if change.demote.contains(&id) {
                confirmed = None;
            } else if change.promote.contains(&id) {
                confirmed = by;
            } else if by.is_some() {
                // A confirm: a later result that bore out an item already long.
                confirmed = by;
            }
        }
        match self.pool().get(&id) {
            Some(Tier::Long) => confirmed,
            _ => None,
        }
    }

    /// What a long-term item shows about its confirmation: `Some(Some(step))` confirmed by that result,
    /// `Some(None)` unconfirmed, `None` where it does not apply — a short item, or one whose source is
    /// not the agent's own reflection (Knowledge rests on its file, a told claim on who said it).
    pub fn confirmation(&self, id: ItemId) -> Option<Option<StepRef>> {
        let reflected = matches!(self.item(id).map(|item| &item.source), Some(Source::Reflection { .. }));
        (reflected && self.pool().get(&id) == Some(&Tier::Long)).then(|| self.confirmed_by(id))
    }

    /// Whether a forget of that item needs a basis: Memory sourced to a participant.
    pub fn is_user_sourced(&self, id: ItemId) -> bool {
        match self.item(id).map(|item| &item.source) {
            Some(Source::Relation { relation, .. }) => self.relation(*relation).is_some_and(Relation::is_participant),
            _ => false,
        }
    }

    pub(crate) fn restore(items: Vec<SelfItem>, relations: Vec<Relation>, changes: BTreeMap<u32, Change>) -> SelfRecord {
        SelfRecord { items, relations, changes }
    }

    /// Checks what restore read: every change names items and relations recorded by that same revision
    /// or earlier, in order, and replays under the rules a close enforces.
    pub(crate) fn check(&self) -> Result<(), String> {
        let mut seen_items = BTreeSet::new();
        let mut seen_relations = BTreeSet::new();
        let mut pool = BTreeMap::new();
        let mut recorded_items = 0usize;
        let mut recorded_relations = 0usize;
        for (revision, change) in &self.changes {
            for id in &change.new_relations {
                let Some(relation) = self.relations.get(recorded_relations).filter(|r| r.id == *id) else {
                    return Err(format!("J{revision}: relation {id} is not the next recorded relation"));
                };
                seen_relations.insert(relation.id);
                recorded_relations += 1;
            }
            let Some(at) = change.at else {
                return Err(format!("J{revision}: the change names no Step close"));
            };
            for id in &change.new_items {
                let Some(item) = self.items.get(recorded_items).filter(|i| i.id == *id) else {
                    return Err(format!("J{revision}: item {id} is not the next recorded item"));
                };
                if item.formed_at != at {
                    return Err(format!("J{revision}: item {id} was formed at {}, not at the close {at} that recorded it", item.formed_at));
                }
                if let Source::Relation { relation, .. } = &item.source {
                    if !seen_relations.contains(relation) {
                        return Err(format!("J{revision}: item {id} cites {relation}, which is not recorded before it"));
                    }
                }
                if let Some(old) = item.replaces {
                    if !seen_items.contains(&old) {
                        return Err(format!("J{revision}: item {id} replaces {old}, which is not recorded before it"));
                    }
                }
                seen_items.insert(item.id);
                recorded_items += 1;
            }
            // A user-sourced memory is forgotten only with a basis (the Question it rests on is checked at close).
            if let Some(forget) = change.forget.iter().find(|f| f.basis.is_none() && self.is_user_sourced(f.id)) {
                return Err(format!("J{revision}: {}", SelfError::UserSourcedNeedsBasis(forget.id)));
            }
            for by in &change.by {
                let formed = self.items.iter().find(|item| item.id == by.id).map(|item| item.formed_at);
                if formed.is_none_or(|formed| by.step <= formed || by.step > at) {
                    return Err(format!("J{revision}: {} rests on {}, which is not after the item formed and at or before this close", by.id, by.step));
                }
            }
            let before = pool.clone();
            check_change(&before, change, &self.items).map_err(|e| format!("J{revision}: {e}"))?;
            replay(&mut pool, change, &self.items);
        }
        if recorded_items != self.items.len() || recorded_relations != self.relations.len() {
            return Err("items or relations are recorded without a revision that made them".into());
        }
        Ok(())
    }

    /// Next free numbers: (knowledge, memory, relation), given the highest already issued project-wide.
    pub(crate) fn highest(&self) -> (u32, u32, u32) {
        let mut high = (0, 0, 0);
        for item in &self.items {
            match item.id {
                ItemId::Knowledge(k) => high.0 = high.0.max(k.number()),
                ItemId::Memory(m) => high.1 = high.1.max(m.number()),
            }
        }
        for relation in &self.relations {
            high.2 = high.2.max(relation.id.number());
        }
        high
    }

    /// The newest item of each kind and the newest relation: the revision's heads.
    pub(crate) fn heads(&self) -> (Option<KnowledgeRef>, Option<MemoryRef>, Option<RelationRef>) {
        let knowledge = self.items.iter().rev().find_map(|item| match item.id {
            ItemId::Knowledge(k) => Some(k),
            _ => None,
        });
        let memory = self.items.iter().rev().find_map(|item| match item.id {
            ItemId::Memory(m) => Some(m),
            _ => None,
        });
        (knowledge, memory, self.relations.last().map(|r| r.id))
    }
}

/// Applies one change to a pool. The order is fixed: demote, recall, new items (and what they
/// replace), promote, forget. `keep` changes nothing.
fn replay(pool: &mut BTreeMap<ItemId, Tier>, change: &Change, items: &[SelfItem]) {
    for id in &change.demote {
        pool.insert(*id, Tier::Short);
    }
    for id in &change.recall {
        pool.insert(*id, Tier::Short);
    }
    for id in &change.new_items {
        pool.insert(*id, Tier::Short);
        if let Some(old) = items.iter().find(|item| item.id == *id).and_then(|item| item.replaces) {
            pool.insert(old, Tier::Replaced);
        }
    }
    for id in &change.promote {
        pool.insert(*id, Tier::Long);
    }
    for forget in &change.forget {
        pool.insert(forget.id, Tier::Forgotten);
    }
}

/// The pool rules of one close, judged against the pool as it stood before it.
fn check_change(before: &BTreeMap<ItemId, Tier>, change: &Change, items: &[SelfItem]) -> Result<(), SelfError> {
    let tier = |id: &ItemId| before.get(id).copied();
    let new: BTreeSet<ItemId> = change.new_items.iter().copied().collect();
    let mut named = BTreeSet::new();
    let mut once = |id: ItemId| match named.insert(id) {
        true => Ok(()),
        false => Err(SelfError::Repeated(id)),
    };
    for id in &change.demote {
        if tier(id) != Some(Tier::Long) {
            return Err(SelfError::NotIn { id: *id, list: "demote", wants: Tier::Long, is: tier(id) });
        }
    }
    let demoted: BTreeSet<ItemId> = change.demote.iter().copied().collect();
    for id in &change.recall {
        if !matches!(tier(id), Some(Tier::Forgotten | Tier::Replaced)) {
            return Err(SelfError::NotIn { id: *id, list: "recall", wants: Tier::Forgotten, is: tier(id) });
        }
        once(*id)?;
    }
    // What this close revises: each replaced item counts as that item's answer for this close.
    let mut revised = BTreeSet::new();
    for id in &change.new_items {
        let Some(old) = items.iter().find(|item| item.id == *id).and_then(|item| item.replaces) else { continue };
        let open = tier(&old) == Some(Tier::Short) || demoted.contains(&old);
        if !open {
            return Err(SelfError::ReviseClosed { id: old, is: tier(&old) });
        }
        if !revised.insert(old) {
            return Err(SelfError::Repeated(old));
        }
        once(old)?;
    }
    for id in &change.promote {
        let fresh = new.contains(id);
        if !fresh && tier(id) == Some(Tier::Long) {
            return Err(SelfError::PromoteLong(*id));
        }
        if !fresh && tier(id) != Some(Tier::Short) {
            return Err(SelfError::NotIn { id: *id, list: "promote", wants: Tier::Short, is: tier(id) });
        }
        if fresh {
            if revised.iter().any(|old| items.iter().any(|item| item.id == *id && item.replaces == Some(*old))) {
                return Err(SelfError::RevisedPromoted(*id));
            }
        } else {
            once(*id)?;
        }
    }
    for id in &change.keep {
        if tier(id) != Some(Tier::Short) {
            return Err(SelfError::NotIn { id: *id, list: "keep", wants: Tier::Short, is: tier(id) });
        }
        once(*id)?;
    }
    for forget in &change.forget {
        let id = forget.id;
        if demoted.contains(&id) {
            return Err(SelfError::ForgetDemoted(id));
        }
        if tier(&id) != Some(Tier::Short) {
            return Err(SelfError::NotIn { id, list: "forget", wants: Tier::Short, is: tier(&id) });
        }
        once(id)?;
    }
    // `by` belongs to a promote, demote or revise of this close, or confirms an item already long
    // (one this close neither demotes nor revises); once per item.
    let mut rested = BTreeSet::new();
    for by in &change.by {
        let decided = change.promote.contains(&by.id) || demoted.contains(&by.id) || revised.contains(&by.id);
        if !decided {
            if tier(&by.id) != Some(Tier::Long) {
                return Err(SelfError::ByWithoutDecision(by.id));
            }
            once(by.id)?;
        }
        if !rested.insert(by.id) {
            return Err(SelfError::Repeated(by.id));
        }
    }
    // A short item this close does not name stays short: `keep` is the default, not a duty
    // (decided 2026-12-15 after the benchmark run 49300871992, where answering every item at every
    // close became 98–155 keep-only closes and a dozen refusals per trial).
    Ok(())
}

// ── the update a close carries ─────────────────────────────────────────────

/// The `self` input of a close, as the agent wrote it (YAML).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelfUpdate {
    #[serde(default)]
    pub relations: Vec<NewRelation>,
    #[serde(default)]
    pub new: Vec<NewItem>,
    #[serde(default)]
    pub manage: Manage,
}


#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewRelation {
    pub with: String,
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NewKind {
    Knowledge,
    Memory,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewItem {
    pub kind: NewKind,
    #[serde(default)]
    pub form: Option<MemoryForm>,
    #[serde(default)]
    pub when: Option<String>,
    pub text: String,
    pub source: SourceInput,
    /// O2: promote at birth. The agent's call.
    #[serde(default)]
    pub promote: bool,
}

/// A source as written: exactly one of the three shapes.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceInput {
    #[serde(default)]
    pub snapshot: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub at: Option<String>,
    /// `relation:R1`, or the exact `with` of a recorded relation (or one this close registers).
    #[serde(default)]
    pub relation: Option<String>,
    /// A Step reference, or `this` for the Step being closed.
    #[serde(default)]
    pub said_in: Option<String>,
    #[serde(default)]
    pub reflected_in: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manage {
    #[serde(default)]
    pub promote: Vec<NameInput>,
    #[serde(default)]
    pub keep: Vec<String>,
    #[serde(default)]
    pub forget: Vec<ForgetInput>,
    #[serde(default)]
    pub demote: Vec<NameInput>,
    #[serde(default)]
    pub recall: Vec<String>,
    #[serde(default)]
    pub revise: Vec<ReviseInput>,
    /// Long-term items a later result bore out: `{id: memory:M3, by: step:C7/S5}`. Tier unchanged.
    #[serde(default)]
    pub confirm: Vec<ConfirmInput>,
}

/// `{id, by}`: the result is required, since confirming is naming it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmInput {
    pub id: String,
    pub by: String,
}

/// `memory:M3`, or `{id: memory:M3, by: step:C7/S3}`: the decision with the result it rests on.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum NameInput {
    Bare(String),
    WithBy {
        id: String,
        #[serde(default)]
        by: Option<String>,
    },
}

impl NameInput {
    fn parts(&self) -> (&str, Option<&str>) {
        match self {
            NameInput::Bare(id) => (id, None),
            NameInput::WithBy { id, by } => (id, by.as_deref()),
        }
    }
}

/// `K3`, or `{id: M7, basis: step:C6/S2}`.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ForgetInput {
    Bare(String),
    WithBasis {
        id: String,
        #[serde(default)]
        basis: Option<String>,
    },
}

/// A revision: a new short item replacing `id`. Kind and form are the old item's; the source is the
/// old one unless a new one is given ("revised without changing the source", decision 11b).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviseInput {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub when: Option<String>,
    #[serde(default)]
    pub source: Option<SourceInput>,
    /// The result that showed the old item wrong.
    #[serde(default)]
    pub by: Option<String>,
}

impl SelfUpdate {
    /// Reads the YAML the agent sent. An empty text is an empty update.
    pub fn parse(text: &str) -> Result<SelfUpdate, SelfError> {
        if text.trim().is_empty() {
            return Ok(SelfUpdate::default());
        }
        serde_norway::from_str(text).map_err(|e| SelfError::Syntax(e.to_string()))
    }
}

/// What the pool needs to know about the world and the graph, answered by the Project and the session.
pub trait Lookup {
    /// The Snapshot is recorded in this project.
    fn snapshot_exists(&self, snapshot: SnapshotRef) -> bool;
    /// The world as it stands at this close: in a Verify close, the Snapshot that close records; at
    /// any other Step, the newest one recorded on the way here. A Knowledge source without
    /// `snapshot` cites it (decided 2026-12-15).
    fn world_now(&self) -> SnapshotRef;
    /// The Step is closed (or is the Step being closed).
    fn step_closed(&self, step: StepRef) -> bool;
    /// The Step is a closed Question (or the Question being closed): where a user's answer is kept.
    fn is_question(&self, step: StepRef) -> bool;
    /// The Step is a closed Verify, Analysis or Outcome (or one being closed): a result a `by` can name.
    fn is_result(&self, step: StepRef) -> bool;
    /// Checks a Knowledge source against the Snapshot's files. `Ok(())` when it cannot be checked here.
    fn check_world(&self, snapshot: SnapshotRef, path: &str, at: Option<Lines>) -> Result<(), SelfError>;
}

/// Answers whether a Knowledge source's path is in its Snapshot and whether its line range fits. The
/// Snapshot comes with the manifest it names in the project being closed — a Verify close's own new
/// Snapshot is named only there.
pub type WorldCheck<'a> = dyn Fn(SnapshotRef, &crate::ManifestAddress, &str, Option<Lines>) -> Result<(), SelfError> + 'a;

/// Numbers issued so far, project-wide.
#[derive(Debug, Clone, Copy, Default)]
pub struct Issued {
    pub knowledge: u32,
    pub memory: u32,
    pub relation: u32,
}

impl SelfRecord {
    /// Applies an update made by the close of `here`, which makes Journey revision `revision`.
    ///
    /// Validates everything against the pool as it stood, then appends. A refusal leaves `self` as it
    /// was: the caller works on a clone and keeps it only on success.
    pub(crate) fn apply(
        &mut self,
        update: &SelfUpdate,
        here: StepRef,
        revision: u32,
        issued: &mut Issued,
        lookup: &dyn Lookup,
    ) -> Result<(), SelfError> {
        let before = self.pool();
        let mut change = Change { at: Some(here), ..Change::default() };

        // Relations first: items may cite them by their `with`.
        for new in &update.relations {
            let with = nonblank(&new.with, "relations.with")?;
            let description = nonblank(&new.description, "relations.description")?;
            if self.relations.iter().any(|r| r.with.trim() == with) {
                return Err(SelfError::RelationExists(with.to_owned()));
            }
            issued.relation += 1;
            let id = RelationRef::new(issued.relation).expect("relation numbers start at 1");
            self.relations.push(Relation { id, with: with.to_owned(), description: description.to_owned(), formed_at: here });
            change.new_relations.push(id);
        }

        let step = |text: &str, field: &'static str| -> Result<StepRef, SelfError> {
            let step = match text.trim() {
                "this" => here,
                other => other.parse::<StepRef>().map_err(|_| SelfError::BadRef { field, value: other.to_owned() })?,
            };
            match step == here || lookup.step_closed(step) {
                true => Ok(step),
                false => Err(SelfError::StepNotClosed { field, step }),
            }
        };

        let result = |text: &str, field: &'static str| -> Result<StepRef, SelfError> {
            let found = step(text, field)?;
            match lookup.is_result(found) {
                true => Ok(found),
                false => Err(SelfError::ByNotResult { field, step: found }),
            }
        };

        let mut promote_new = Vec::new();
        let mut items = Vec::new();
        let mut rests: Vec<(ItemId, StepRef)> = Vec::new();
        for (index, new) in update.new.iter().enumerate() {
            let form = match (new.kind, new.form) {
                (NewKind::Knowledge, None) => None,
                (NewKind::Knowledge, Some(_)) => return Err(SelfError::Shape { at: index, why: "knowledge has no form" }),
                (NewKind::Memory, None) => return Err(SelfError::Shape { at: index, why: "memory needs form: claim, rule or when" }),
                (NewKind::Memory, Some(form)) => Some(form),
            };
            let when = self.when_of(form, new.when.as_deref(), index)?;
            let text = nonblank(&new.text, "new.text")?.to_owned();
            let source = self.source(&new.source, new.kind, form, &step, lookup, index)?;
            let id = issue(new.kind == NewKind::Knowledge, issued);
            if new.promote {
                promote_new.push(id);
            }
            items.push(SelfItem { id, form, when, text, source, formed_at: here, replaces: None });
        }

        // Revisions: new short items replacing their target.
        for (offset, revise) in update.manage.revise.iter().enumerate() {
            let index = update.new.len() + offset;
            let old_id = item_id(&revise.id, "manage.revise.id")?;
            let old = self.item(old_id).ok_or(SelfError::Unknown(old_id))?.clone();
            let kind = if old_id.is_knowledge() { NewKind::Knowledge } else { NewKind::Memory };
            let when = match old.form {
                Some(MemoryForm::When) => Some(match &revise.when {
                    Some(when) => nonblank(when, "manage.revise.when")?.to_owned(),
                    None => old.when.clone().unwrap_or_default(),
                }),
                _ if revise.when.is_some() => return Err(SelfError::Shape { at: index, why: "only a when memory has a condition" }),
                _ => None,
            };
            let source = match &revise.source {
                Some(source) => self.source(source, kind, old.form, &step, lookup, index)?,
                None => old.source.clone(),
            };
            let text = nonblank(&revise.text, "manage.revise.text")?.to_owned();
            if let Some(by) = revise.by.as_deref() {
                rests.push((old_id, result(by, "manage.revise.by")?));
            }
            let id = issue(old_id.is_knowledge(), issued);
            items.push(SelfItem { id, form: old.form, when, text, source, formed_at: here, replaces: Some(old_id) });
        }

        for item in items {
            change.new_items.push(item.id);
            self.items.push(item);
        }
        let parse_all = |list: &[String], field: &'static str| -> Result<Vec<ItemId>, SelfError> {
            list.iter().map(|text| item_id(text, field)).collect()
        };
        let mut named = |list: &[NameInput], field: &'static str, by_field: &'static str| -> Result<Vec<ItemId>, SelfError> {
            let mut ids = Vec::new();
            for input in list {
                let (id, by) = input.parts();
                let id = item_id(id, field)?;
                if let Some(by) = by {
                    rests.push((id, result(by, by_field)?));
                }
                ids.push(id);
            }
            Ok(ids)
        };
        change.promote = promote_new;
        change.promote.extend(named(&update.manage.promote, "manage.promote", "manage.promote.by")?);
        change.keep = parse_all(&update.manage.keep, "manage.keep")?;
        change.demote = named(&update.manage.demote, "manage.demote", "manage.demote.by")?;
        change.recall = parse_all(&update.manage.recall, "manage.recall")?;
        // A confirm names an item this close decides nothing else about: the same item promoted,
        // demoted or revised here already carries its own `by`.
        for confirm in &update.manage.confirm {
            let id = item_id(&confirm.id, "manage.confirm.id")?;
            let revised = update.manage.revise.iter().any(|revise| item_id(&revise.id, "manage.revise.id").ok() == Some(id));
            if change.promote.contains(&id) || change.demote.contains(&id) || revised {
                return Err(SelfError::Repeated(id));
            }
            rests.push((id, result(&confirm.by, "manage.confirm.by")?));
        }
        for forget in &update.manage.forget {
            let (id, basis) = match forget {
                ForgetInput::Bare(id) => (item_id(id, "manage.forget")?, None),
                ForgetInput::WithBasis { id, basis } => (
                    item_id(id, "manage.forget.id")?,
                    basis.as_deref().map(|b| step(b, "manage.forget.basis")).transpose()?,
                ),
            };
            if self.is_user_sourced(id) {
                match basis {
                    None => return Err(SelfError::UserSourcedNeedsBasis(id)),
                    Some(basis) if !lookup.is_question(basis) => return Err(SelfError::BasisNotQuestion { id, basis }),
                    Some(_) => {}
                }
            }
            change.forget.push(Forget { id, basis });
        }
        for id in change.promote.iter().chain(&change.keep).chain(&change.demote).chain(&change.recall)
            .chain(change.forget.iter().map(|f| &f.id))
        {
            if self.item(*id).is_none() {
                return Err(SelfError::Unknown(*id));
            }
        }
        // A result an item rests on comes after the item formed: an item promoted where it formed has
        // nothing yet to rest on. A demote and a revise of the same item may name one result, not two.
        for (id, step) in rests {
            let formed = self.item(id).ok_or(SelfError::Unknown(id))?.formed_at;
            if step <= formed {
                return Err(SelfError::ByNotAfter { id, by: step, formed });
            }
            match change.by.iter().find(|by| by.id == id) {
                Some(by) if by.step == step => {}
                Some(_) => return Err(SelfError::Repeated(id)),
                None => change.by.push(By { id, step }),
            }
        }

        check_change(&before, &change, &self.items)?;
        if !change.is_empty() {
            self.changes.insert(revision, change);
        }
        Ok(())
    }

    fn when_of(&self, form: Option<MemoryForm>, when: Option<&str>, index: usize) -> Result<Option<String>, SelfError> {
        match (form, when) {
            (Some(MemoryForm::When), Some(when)) => Ok(Some(nonblank(when, "new.when")?.to_owned())),
            (Some(MemoryForm::When), None) => Err(SelfError::Shape { at: index, why: "a when memory needs its condition in when" }),
            (_, Some(_)) => Err(SelfError::Shape { at: index, why: "only a when memory has a condition" }),
            (_, None) => Ok(None),
        }
    }

    fn source(
        &self,
        input: &SourceInput,
        kind: NewKind,
        form: Option<MemoryForm>,
        step: &dyn Fn(&str, &'static str) -> Result<StepRef, SelfError>,
        lookup: &dyn Lookup,
        index: usize,
    ) -> Result<Source, SelfError> {
        let world = input.snapshot.is_some() || input.path.is_some() || input.at.is_some();
        let relation = input.relation.is_some() || input.said_in.is_some();
        let reflection = input.reflected_in.is_some();
        let source = match (world, relation, reflection) {
            (true, false, false) => {
                // Without `snapshot`, the world as it stands at this close (decided 2026-12-15): what was
                // read from a file is Knowledge without first finding which Snapshot holds it.
                let snapshot = match input.snapshot.as_deref() {
                    None => lookup.world_now(),
                    Some(text) => text.trim().parse::<SnapshotRef>()
                        .map_err(|_| SelfError::BadRef { field: "source.snapshot", value: text.to_owned() })?,
                };
                if !lookup.snapshot_exists(snapshot) {
                    return Err(SelfError::UnknownSnapshot(snapshot));
                }
                let path = nonblank(input.path.as_deref().unwrap_or(""), "source.path")?.to_owned();
                let at = match input.at.as_deref() {
                    None => None,
                    Some(text) => Some(Lines::parse(text).ok_or(SelfError::BadLines(text.to_owned()))?),
                };
                lookup.check_world(snapshot, &path, at)?;
                Source::World { snapshot, path, at }
            }
            (false, true, false) => {
                let text = input.relation.as_deref().ok_or(SelfError::Shape { at: index, why: "a relation source needs relation" })?;
                let relation = self.relation_named(text)?;
                let said_in = step(input.said_in.as_deref().ok_or(SelfError::Shape { at: index, why: "a relation source needs said_in" })?, "source.said_in")?;
                Source::Relation { relation, said_in }
            }
            (false, false, true) => Source::Reflection {
                reflected_in: step(input.reflected_in.as_deref().unwrap_or_default(), "source.reflected_in")?,
            },
            _ => return Err(SelfError::Shape { at: index, why: "a source is exactly one of {path, at} (with snapshot if not the current one), {relation, said_in} or {reflected_in}" }),
        };
        match (kind, form, &source) {
            (NewKind::Knowledge, _, Source::World { .. }) => Ok(source),
            (NewKind::Knowledge, _, _) => Err(SelfError::Shape { at: index, why: "knowledge is sourced to a Snapshot file; what was told or reflected is memory" }),
            (NewKind::Memory, _, Source::World { .. }) => Err(SelfError::Shape { at: index, why: "a proposition sourced to a Snapshot file is knowledge, not memory" }),
            (NewKind::Memory, Some(MemoryForm::Claim), Source::Reflection { .. }) => Err(SelfError::Shape { at: index, why: "a claim comes from a relation; a reflection forms a rule or when" }),
            (NewKind::Memory, _, _) => Ok(source),
        }
    }

    fn relation_named(&self, text: &str) -> Result<RelationRef, SelfError> {
        let text = text.trim();
        if let Ok(id) = text.parse::<RelationRef>() {
            return self.relation(id).map(|r| r.id).ok_or(SelfError::UnknownRelation(text.to_owned()));
        }
        self.relations.iter().find(|r| r.with.trim() == text).map(|r| r.id)
            .ok_or(SelfError::UnknownRelation(text.to_owned()))
    }
}

fn issue(knowledge: bool, issued: &mut Issued) -> ItemId {
    match knowledge {
        true => {
            issued.knowledge += 1;
            ItemId::Knowledge(KnowledgeRef::new(issued.knowledge).expect("starts at 1"))
        }
        false => {
            issued.memory += 1;
            ItemId::Memory(MemoryRef::new(issued.memory).expect("starts at 1"))
        }
    }
}

fn item_id(text: &str, field: &'static str) -> Result<ItemId, SelfError> {
    ItemId::parse(text).ok_or_else(|| SelfError::BadRef { field, value: text.to_owned() })
}

fn nonblank<'a>(text: &'a str, field: &'static str) -> Result<&'a str, SelfError> {
    let text = text.trim();
    match text.is_empty() {
        true => Err(SelfError::Blank(field)),
        false => Ok(text),
    }
}

// ── refusals ───────────────────────────────────────────────────────────────

/// Why a self update was refused. Nothing was closed or recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelfError {
    /// The project's format keeps no self pool.
    NotThisFormat { format: u32 },
    Syntax(String),
    Blank(&'static str),
    BadRef { field: &'static str, value: String },
    BadLines(String),
    Shape { at: usize, why: &'static str },
    Unknown(ItemId),
    UnknownRelation(String),
    RelationExists(String),
    UnknownSnapshot(SnapshotRef),
    PathNotInSnapshot { snapshot: SnapshotRef, path: String },
    /// `at` was given for a file that is not text, or left out for one that is.
    LinesForBinary { snapshot: SnapshotRef, path: String },
    LinesMissing { snapshot: SnapshotRef, path: String },
    LinesBeyondFile { snapshot: SnapshotRef, path: String, lines: u32 },
    StepNotClosed { field: &'static str, step: StepRef },
    Repeated(ItemId),
    NotIn { id: ItemId, list: &'static str, wants: Tier, is: Option<Tier> },
    ReviseClosed { id: ItemId, is: Option<Tier> },
    RevisedPromoted(ItemId),
    ForgetDemoted(ItemId),
    UserSourcedNeedsBasis(ItemId),
    BasisNotQuestion { id: ItemId, basis: StepRef },
    /// `by` on an item this close does not promote, demote or revise.
    ByWithoutDecision(ItemId),
    /// `by` names a Step at or before the one where the item formed.
    ByNotAfter { id: ItemId, by: StepRef, formed: StepRef },
    /// `by` names a Step that is not a result: only a Verify, Analysis or Outcome shows how a check came out.
    ByNotResult { field: &'static str, step: StepRef },
    /// A promote of an item already long: a later result that bore it out is a confirm.
    PromoteLong(ItemId),
}

impl fmt::Display for SelfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use crate::tr;
        let tier = |t: &Option<Tier>| t.map_or("absent", Tier::as_str);
        let said = match self {
            SelfError::NotThisFormat { format } => tr!("self.not_this_format", format = format),
            SelfError::Syntax(why) => tr!("self.syntax", why = why),
            SelfError::Blank(field) => tr!("self.blank", field = field),
            SelfError::BadRef { field, value } => tr!("self.bad_ref", field = field, value = format!("{value:?}")),
            SelfError::BadLines(value) => tr!("self.bad_lines", value = format!("{value:?}")),
            SelfError::Shape { at, why } => tr!("self.shape", at = at + 1, why = why),
            SelfError::Unknown(id) => tr!("self.unknown", id = id),
            SelfError::UnknownRelation(name) => tr!("self.unknown_relation", name = format!("{name:?}")),
            SelfError::RelationExists(with) => tr!("self.relation_exists", with = format!("{with:?}")),
            SelfError::UnknownSnapshot(snapshot) => tr!("self.unknown_snapshot", snapshot = snapshot),
            SelfError::PathNotInSnapshot { snapshot, path } => tr!("self.path_not_in_snapshot", snapshot = snapshot, path = path),
            SelfError::LinesForBinary { snapshot, path } => tr!("self.lines_for_binary", snapshot = snapshot, path = path),
            SelfError::LinesMissing { snapshot, path } => tr!("self.lines_missing", snapshot = snapshot, path = path),
            SelfError::LinesBeyondFile { snapshot, path, lines } => tr!("self.lines_beyond_file", snapshot = snapshot, path = path, lines = lines),
            SelfError::StepNotClosed { field, step } => tr!("self.step_not_closed", field = field, step = step),
            SelfError::Repeated(id) => tr!("self.repeated", id = id),
            SelfError::NotIn { id, list, wants, is } => tr!("self.not_in", id = id, list = list, wants = wants.as_str(), is = tier(is)),
            SelfError::ReviseClosed { id, is } => tr!("self.revise_closed", id = id, is = tier(is)),
            SelfError::RevisedPromoted(id) => tr!("self.revised_promoted", id = id),
            SelfError::ForgetDemoted(id) => tr!("self.forget_demoted", id = id),
            SelfError::UserSourcedNeedsBasis(id) => tr!("self.user_sourced_basis", id = id),
            SelfError::BasisNotQuestion { id, basis } => tr!("self.basis_not_question", id = id, basis = basis),
            SelfError::ByWithoutDecision(id) => tr!("self.by_without_decision", id = id),
            SelfError::ByNotAfter { id, by, formed } => tr!("self.by_not_after", id = id, by = by, formed = formed),
            SelfError::ByNotResult { field, step } => tr!("self.by_not_result", field = field, step = step),
            SelfError::PromoteLong(id) => tr!("self.promote_long", id = id),
        };
        f.write_str(&said)
    }
}

impl std::error::Error for SelfError {}

#[cfg(test)]
mod tests {
    use super::*;

    struct World;
    impl Lookup for World {
        fn snapshot_exists(&self, snapshot: SnapshotRef) -> bool {
            snapshot.number() <= 3
        }
        fn step_closed(&self, step: StepRef) -> bool {
            step.to_string() != "step:C9/S9"
        }
        fn is_question(&self, step: StepRef) -> bool {
            step.to_string() == "step:C1/S1"
        }
        fn world_now(&self) -> SnapshotRef {
            "snapshot:A3".parse().unwrap()
        }
        fn is_result(&self, step: StepRef) -> bool {
            step.to_string() != "step:C2/S7"
        }
        fn check_world(&self, _: SnapshotRef, path: &str, at: Option<Lines>) -> Result<(), SelfError> {
            let snapshot = "snapshot:A1".parse().unwrap();
            match (path, at) {
                ("missing.txt", _) => Err(SelfError::PathNotInSnapshot { snapshot, path: path.into() }),
                ("chart.png", Some(_)) => Err(SelfError::LinesForBinary { snapshot, path: path.into() }),
                _ => Ok(()),
            }
        }
    }

    fn here(n: u32) -> StepRef {
        format!("step:C2/S{n}").parse().unwrap()
    }

    fn apply(record: &mut SelfRecord, issued: &mut Issued, revision: u32, yaml: &str) -> Result<(), SelfError> {
        let update = SelfUpdate::parse(yaml)?;
        let mut next = record.clone();
        let mut next_issued = *issued;
        next.apply(&update, here(revision), revision, &mut next_issued, &World)?;
        next.check().expect("what apply accepts, restore accepts");
        *record = next;
        *issued = next_issued;
        Ok(())
    }

    fn tiers(record: &SelfRecord) -> Vec<(String, &'static str)> {
        record.pool().into_iter().map(|(id, tier)| (id.id(), tier.as_str())).collect()
    }

    const FIRST: &str = r#"
relations:
  - { with: "participant:U1", description: "the user" }
new:
  - { kind: knowledge, text: "two currencies", source: { snapshot: snapshot:A1, path: evidence/c.txt, at: L1-L3 } }
  - { kind: memory, form: claim, text: "deadline is Friday", source: { relation: "participant:U1", said_in: step:C1/S1 } }
  - { kind: memory, form: rule, text: "convert first", source: { reflected_in: this }, promote: true }
"#;

    fn started() -> (SelfRecord, Issued) {
        let mut record = SelfRecord::default();
        let mut issued = Issued::default();
        apply(&mut record, &mut issued, 1, FIRST).unwrap();
        (record, issued)
    }

    #[test]
    fn new_items_start_short_unless_promoted_at_birth() {
        let (record, _) = started();
        assert_eq!(tiers(&record), [("K1".into(), "short"), ("M1".into(), "short"), ("M2".into(), "long")]);
        assert_eq!(record.heads().0.map(|k| k.id()), Some("K1".into()));
        assert!(record.is_user_sourced(ItemId::parse("M1").unwrap()));
    }

    #[test]
    fn a_short_item_not_named_stays_short_and_one_is_decided_at_most_once() {
        let (mut record, mut issued) = started();
        // Naming nothing keeps everything short and records no change.
        let changes = record.changes().count();
        apply(&mut record, &mut issued, 2, "").unwrap();
        assert_eq!((record.changes().count(), tiers(&record)[1].1), (changes, "short"));
        let err = apply(&mut record, &mut issued, 2, "manage: { keep: [K1, M1], promote: [K1] }").unwrap_err();
        assert_eq!(err, SelfError::Repeated(ItemId::parse("K1").unwrap()));
        // The qualified name is read as well as the bare one, and the refusal shows the qualified one.
        apply(&mut record, &mut issued, 2, "manage: { promote: [knowledge:K1] }").unwrap();
        assert_eq!(tiers(&record)[0], ("K1".into(), "long"));
        assert_eq!(tiers(&record)[1], ("M1".into(), "short"));
        assert!(SelfError::Repeated(ItemId::parse("M1").unwrap()).to_string().contains("memory:M1"));
    }

    #[test]
    fn long_is_demoted_before_it_can_be_forgotten() {
        let (mut record, mut issued) = started();
        let err = apply(&mut record, &mut issued, 2, "manage: { keep: [K1, M1], forget: [M2] }").unwrap_err();
        assert!(matches!(err, SelfError::NotIn { list: "forget", .. }), "{err:?}");
        let err = apply(&mut record, &mut issued, 2, "manage: { keep: [K1, M1], demote: [M2], forget: [M2] }").unwrap_err();
        assert_eq!(err, SelfError::ForgetDemoted(ItemId::parse("M2").unwrap()));
        apply(&mut record, &mut issued, 2, "manage: { keep: [K1, M1], demote: [M2] }").unwrap();
        apply(&mut record, &mut issued, 3, "manage: { keep: [K1, M1], forget: [M2] }").unwrap();
        assert_eq!(record.pool()[&ItemId::parse("M2").unwrap()], Tier::Forgotten);
    }

    #[test]
    fn revising_a_long_item_demotes_it_into_a_new_short_one_with_the_same_source() {
        let (mut record, mut issued) = started();
        apply(&mut record, &mut issued, 2, "manage: { promote: [K1], keep: [M1] }").unwrap();
        let err = apply(&mut record, &mut issued, 3, "manage: { keep: [M1], revise: [{ id: K1, text: three }] }").unwrap_err();
        assert!(matches!(err, SelfError::ReviseClosed { .. }), "{err:?}");
        apply(&mut record, &mut issued, 3, "manage: { keep: [M1], demote: [K1], revise: [{ id: K1, text: three }] }").unwrap();
        let k2 = record.item(ItemId::parse("K2").unwrap()).unwrap();
        assert_eq!((k2.replaces, &k2.source), (ItemId::parse("K1"), &record.item(ItemId::parse("K1").unwrap()).unwrap().source));
        assert_eq!(record.pool()[&ItemId::parse("K1").unwrap()], Tier::Replaced);
        assert_eq!(record.pool()[&ItemId::parse("K2").unwrap()], Tier::Short);
        // A revised short item counts as answered.
        apply(&mut record, &mut issued, 4, "manage: { keep: [K2], revise: [{ id: M1, text: Saturday }] }").unwrap();
        assert_eq!(record.pool()[&ItemId::parse("M3").unwrap()], Tier::Short);
    }

    #[test]
    fn user_sourced_memory_is_forgotten_only_on_a_question_basis() {
        let (mut record, mut issued) = started();
        let err = apply(&mut record, &mut issued, 2, "manage: { keep: [K1], forget: [M1] }").unwrap_err();
        assert_eq!(err, SelfError::UserSourcedNeedsBasis(ItemId::parse("M1").unwrap()));
        let err = apply(&mut record, &mut issued, 2, "manage: { keep: [K1], forget: [{ id: M1, basis: step:C1/S2 }] }").unwrap_err();
        assert!(matches!(err, SelfError::BasisNotQuestion { .. }), "{err:?}");
        apply(&mut record, &mut issued, 2, "manage: { keep: [K1], forget: [{ id: M1, basis: step:C1/S1 }] }").unwrap();
        // Recall brings it back short; it is then answered like any short item.
        apply(&mut record, &mut issued, 3, "manage: { keep: [K1], recall: [M1] }").unwrap();
        assert_eq!(record.pool()[&ItemId::parse("M1").unwrap()], Tier::Short);
    }

    #[test]
    fn sources_follow_the_kind() {
        let mut record = SelfRecord::default();
        let mut issued = Issued::default();
        for (yaml, want) in [
            ("new: [{ kind: knowledge, text: t, source: { reflected_in: this } }]", "knowledge is sourced"),
            ("new: [{ kind: memory, form: rule, text: t, source: { snapshot: snapshot:A1, path: a.txt, at: L1 } }]", "is knowledge"),
            ("new: [{ kind: memory, form: claim, text: t, source: { reflected_in: this } }]", "a claim comes from a relation"),
            ("new: [{ kind: memory, form: when, text: t, source: { reflected_in: this } }]", "needs its condition"),
            ("new: [{ kind: memory, text: t, source: { reflected_in: this } }]", "needs form"),
        ] {
            match apply(&mut record, &mut issued, 1, yaml).unwrap_err() {
                SelfError::Shape { why, .. } => assert!(why.contains(want), "{why}"),
                other => panic!("{other:?}"),
            }
        }
        let err = apply(&mut record, &mut issued, 1, "new: [{ kind: knowledge, text: t, source: { snapshot: snapshot:A7, path: a.txt } }]").unwrap_err();
        assert!(matches!(err, SelfError::UnknownSnapshot(_)));
        let err = apply(&mut record, &mut issued, 1, "new: [{ kind: knowledge, text: t, source: { snapshot: snapshot:A1, path: chart.png, at: L1 } }]").unwrap_err();
        assert!(matches!(err, SelfError::LinesForBinary { .. }));
        let err = apply(&mut record, &mut issued, 1, "new: [{ kind: memory, form: rule, text: t, source: { reflected_in: step:C9/S9 } }]").unwrap_err();
        assert!(matches!(err, SelfError::StepNotClosed { .. }));
        assert_eq!(record, SelfRecord::default(), "refusals record nothing");
        assert_eq!(issued.knowledge + issued.memory, 0);
    }

    #[test]
    fn restore_check_refuses_a_log_that_breaks_the_rules() {
        let (record, _) = started();
        let mut forged = record.clone();
        let at = record.changes().next().and_then(|(_, change)| change.at);
        forged.changes.insert(2, Change { at, forget: vec![Forget { id: ItemId::parse("M2").unwrap(), basis: None }], ..Change::default() });
        assert!(forged.check().is_err());
        let mut orphan = record.clone();
        orphan.items.push(orphan.items[0].clone());
        assert!(orphan.check().is_err());
    }

    /// The guidance writes its example ids as placeholders (`memory:M<n>`, `step:Cn/Sm`) so that an
    /// example never names a real item of the pool. Copied as they are, they are refused as bad
    /// references and nothing is recorded (2026-12-15).
    #[test]
    fn a_copied_placeholder_id_is_refused() {
        for text in [
            "manage: { confirm: [{ id: 'memory:M<n>', by: this }] }",
            "manage: { promote: ['memory:M<n>'] }",
            "manage: { forget: ['knowledge:K<k>'] }",
            "manage: { promote: [{ id: memory:M1, by: 'step:Cn/Sm' }] }",
        ] {
            let (mut record, mut issued) = started();
            let before = record.clone();
            let refused = apply(&mut record, &mut issued, 3, text).unwrap_err();
            assert!(matches!(refused, SelfError::BadRef { .. }), "{text}: {refused:?}");
            assert_eq!(record, before, "{text}: a refused update records nothing");
        }
    }

    /// A promote, demote or revise may name the result it rests on: a closed Step after the item
    /// formed. The promote's `by` is what a long item shows as its confirmation (2026-12-15).
    #[test]
    fn a_decision_names_the_later_result_it_rests_on() {
        let (mut record, mut issued) = started();
        let m1 = ItemId::parse("M1").unwrap();
        let m2 = ItemId::parse("M2").unwrap();
        // Promoted at birth: nothing to rest on yet, so `by` is refused there and shows unconfirmed.
        assert_eq!(record.confirmed_by(m2), None);
        let refused = apply(&mut record, &mut issued, 2,
            "new:\n  - { kind: memory, form: rule, text: r, source: { reflected_in: this } }\nmanage:\n  promote: [{ id: memory:M3, by: this }]").unwrap_err();
        assert!(matches!(refused, SelfError::ByNotAfter { .. }), "{refused:?}");
        // A later result confirms M1.
        apply(&mut record, &mut issued, 3, "manage: { promote: [{ id: memory:M1, by: step:C2/S2 }] }").unwrap();
        assert_eq!(record.confirmed_by(m1), Some(here(2)));
        assert_eq!(record.change(3).unwrap().by, [By { id: m1, step: here(2) }]);
        // `by` at or before formation, or on a Step that is not closed, is refused.
        let mut other = record.clone();
        assert!(matches!(apply(&mut other, &mut issued, 4, "manage: { promote: [{ id: knowledge:K1, by: step:C2/S1 }] }"),
            Err(SelfError::ByNotAfter { .. })));
        assert!(matches!(apply(&mut other, &mut issued, 4, "manage: { promote: [{ id: knowledge:K1, by: step:C9/S9 }] }"),
            Err(SelfError::StepNotClosed { .. })));
        // A result went against M2: demoted with it, and a demoted item is no longer confirmed.
        apply(&mut record, &mut issued, 4, "manage: { demote: [{ id: memory:M2, by: this }] }").unwrap();
        assert_eq!(record.confirmed_by(m2), None);
        assert_eq!(record.change(4).unwrap().by, [By { id: m2, step: here(4) }]);
        // Demote and revise of one item may name one result, not two.
        let mut twice = record.clone();
        apply(&mut twice, &mut issued, 5, "manage: { promote: [memory:M2] }").unwrap();
        assert!(matches!(apply(&mut twice, &mut issued, 6,
            "manage:\n  demote: [{ id: memory:M2, by: step:C2/S3 }]\n  revise: [{ id: memory:M2, text: t, by: step:C2/S4 }]"),
            Err(SelfError::Repeated(_))));
        apply(&mut twice, &mut issued, 6,
            "manage:\n  demote: [{ id: memory:M2, by: step:C2/S4 }]\n  revise: [{ id: memory:M2, text: t, by: step:C2/S4 }]").unwrap();
    }

    /// After run 49424721813: an item already long is confirmed, not promoted again; `by` names a
    /// result (Verify, Analysis, Outcome); confirmation shows on the agent's own reflections only.
    #[test]
    fn a_long_item_is_confirmed_by_a_result_and_only_results_confirm() {
        let (mut record, mut issued) = started();
        let m2 = ItemId::parse("M2").unwrap();
        let k1 = ItemId::parse("K1").unwrap();
        // Promoting a long item points to confirm.
        assert!(matches!(apply(&mut record.clone(), &mut issued.clone(), 2, "manage: { promote: [{ id: memory:M2, by: this }] }"),
            Err(SelfError::PromoteLong(id)) if id == m2));
        // A Step that is not a result is refused as by (the test world's C2/S7 is one).
        assert!(matches!(apply(&mut record.clone(), &mut issued.clone(), 7, "manage: { confirm: [{ id: memory:M2, by: this }] }"),
            Err(SelfError::ByNotResult { .. })));
        assert!(matches!(apply(&mut record.clone(), &mut issued.clone(), 8, "manage: { promote: [{ id: memory:M1, by: step:C2/S7 }] }"),
            Err(SelfError::ByNotResult { .. })));
        // Confirm keeps the tier and records the result.
        assert_eq!(record.confirmation(m2), Some(None));
        apply(&mut record, &mut issued, 2, "manage: { confirm: [{ id: memory:M2, by: this }] }").unwrap();
        assert_eq!(record.pool()[&m2], Tier::Long);
        assert_eq!(record.confirmation(m2), Some(Some(here(2))));
        // A later confirmation is the one shown; a demote clears it.
        apply(&mut record, &mut issued, 3, "manage: { confirm: [{ id: memory:M2, by: this }] }").unwrap();
        assert_eq!(record.confirmed_by(m2), Some(here(3)));
        // Confirm on a short item, or with a demote of the same item, is refused.
        assert!(matches!(apply(&mut record.clone(), &mut issued.clone(), 4, "manage: { confirm: [{ id: knowledge:K1, by: this }] }"),
            Err(SelfError::ByWithoutDecision(_))));
        assert!(matches!(apply(&mut record.clone(), &mut issued.clone(), 4,
            "manage:\n  demote: [memory:M2]\n  confirm: [{ id: memory:M2, by: this }]"), Err(SelfError::Repeated(_))));
        // Knowledge and told claims show no confirmation, long or not.
        apply(&mut record, &mut issued, 4, "manage: { promote: [knowledge:K1, memory:M1] }").unwrap();
        assert_eq!(record.confirmation(k1), None);
        assert_eq!(record.confirmation(ItemId::parse("M1").unwrap()), None);
        apply(&mut record, &mut issued, 5, "manage: { demote: [{ id: memory:M2, by: this }] }").unwrap();
        assert_eq!(record.confirmation(m2), None);
        assert_eq!(record.confirmed_by(m2), None);
        record.check().unwrap();
    }

    #[test]
    fn restore_refuses_a_by_that_is_not_a_later_decision() {
        let (mut record, mut issued) = started();
        apply(&mut record, &mut issued, 2, "manage: { promote: [{ id: memory:M1, by: this }] }").unwrap();
        let mut forged = record.clone();
        forged.changes.get_mut(&2).unwrap().by[0].step = here(1);
        assert!(forged.check().unwrap_err().contains("rests on"));
        let mut forged = record.clone();
        forged.changes.get_mut(&2).unwrap().promote.clear();
        forged.changes.get_mut(&2).unwrap().keep.push(ItemId::parse("M1").unwrap());
        assert!(forged.check().is_err());
    }

    /// Knowledge without `snapshot` cites the world at this close.
    #[test]
    fn a_knowledge_source_without_snapshot_cites_the_world_now() {
        let (mut record, mut issued) = started();
        apply(&mut record, &mut issued, 2, "new:\n  - { kind: knowledge, text: t, source: { path: spec.json, at: L1 } }").unwrap();
        let item = record.item(ItemId::parse("K2").unwrap()).unwrap();
        assert_eq!(item.source, Source::World { snapshot: "snapshot:A3".parse().unwrap(), path: "spec.json".into(), at: Lines::parse("L1") });
    }

    #[test]
    fn lines_parse() {
        assert_eq!(Lines::parse("L4-L9"), Some(Lines { first: 4, last: 9 }));
        assert_eq!(Lines::parse("L3"), Some(Lines { first: 3, last: 3 }));
        assert_eq!(Lines::parse("L9-L4"), None);
        assert_eq!(Lines::parse("L0"), None);
        assert_eq!(Lines::parse("4-9"), None);
    }
}
