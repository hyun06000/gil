//! The self axis of the Monitor view (formats 12–15, `self-model`).
//!
//! What the Monitor shows of the self, read from the recorded pool and never judged here:
//!
//! - the current Existence's pool: long-term and short-term items with their sources, the relations,
//!   and only a count of what was forgotten or replaced (a released item is recalled on demand, never
//!   listed as a whole);
//! - the strand: every change in the order the Step closes made it, each naming its Step;
//! - per Step, the change that close made (`StepSelfV1`), so a Step node can show its self half.
use serde::{Deserialize, Serialize};

#[cfg(feature = "self-model")]
use crate::Project;
#[cfg(feature = "self-model")]
use crate::self_model::{Change, SelfItem, SelfRecord, Source, Tier};

/// The current Existence's self pool and the strand of its changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfPoolV1 {
    pub existence_ref: String,
    pub journey_ref: String,
    pub long: Vec<SelfItemV1>,
    pub short: Vec<SelfItemV1>,
    /// Forgotten or replaced items: counted, not listed.
    pub released: u32,
    pub relations: Vec<SelfRelationV1>,
    /// Every change, in the order the closes made them.
    pub strand: Vec<SelfStrandV1>,
}

/// One held item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfItemV1 {
    pub id: String,
    /// `knowledge` · `claim` · `rule` · `when`
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    pub text: String,
    /// `world` (a file of a Snapshot) · `relation` (someone said it) · `reflection` (formed here)
    pub source_kind: String,
    /// The source as recorded: `snapshot:A3 src/x.rs L4-L9`, `relation:R1 participant:U1 @ step:C1/S1`,
    /// `reflected @ step:C4/S5`.
    pub source: String,
    pub formed_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
    /// A long-term item only: the Step whose result its promote rested on (`by`), or `unconfirmed`
    /// when the promote named none. Absent on short-term items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmed_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfRelationV1 {
    pub id: String,
    pub with: String,
    pub description: String,
}

/// One change on the strand: the Journey revision it made and the Step that closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfStrandV1 {
    pub revision: u32,
    pub step_ref: String,
    pub change: StepSelfV1,
}

/// What one Step close did to the self pool, by item name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepSelfV1 {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub promote: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forget: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub demote: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recall: Vec<String>,
    /// Revised items: the new item and the one it replaces, as `M5←M2`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revise: Vec<String>,
}

#[cfg(feature = "self-model")]
fn names(ids: &[crate::self_model::ItemId]) -> Vec<String> {
    ids.iter().map(|id| id.id()).collect()
}

#[cfg(feature = "self-model")]
fn step_change(record: &SelfRecord, change: &Change) -> StepSelfV1 {
    let replacing = |id: &crate::self_model::ItemId| record.item(*id).and_then(|item| item.replaces);
    StepSelfV1 {
        new: change.new_items.iter().filter(|id| replacing(id).is_none()).map(|id| id.id()).collect(),
        promote: names(&change.promote),
        keep: names(&change.keep),
        forget: change.forget.iter().map(|f| f.id.id()).collect(),
        demote: names(&change.demote),
        recall: names(&change.recall),
        revise: change.new_items.iter()
            .filter_map(|id| replacing(id).map(|old| format!("{}←{}", id.id(), old.id())))
            .collect(),
    }
}

#[cfg(feature = "self-model")]
fn item(record: &SelfRecord, item: &SelfItem) -> SelfItemV1 {
    let (source_kind, source) = match &item.source {
        Source::World { .. } => ("world", item.source.to_string()),
        Source::Relation { relation, said_in } => {
            let with = record.relation(*relation).map_or(String::new(), |r| format!(" {}", r.with));
            ("relation", format!("{relation}{with} @ {said_in}"))
        }
        Source::Reflection { .. } => ("reflection", item.source.to_string()),
    };
    SelfItemV1 {
        id: item.id.id(),
        kind: item.form.map_or("knowledge", |form| form.as_str()).to_string(),
        when: item.when.clone(),
        text: item.text.clone(),
        source_kind: source_kind.to_string(),
        source,
        formed_at: item.formed_at.to_string(),
        replaces: item.replaces.map(|id| id.id()),
        confirmed_by: match record.pool().get(&item.id) {
            Some(Tier::Long) => Some(record.confirmed_by(item.id).map_or("unconfirmed".to_owned(), |step| step.to_string())),
            _ => None,
        },
    }
}

/// The current Existence's pool, or `None` where the project keeps no self pool.
#[cfg(feature = "self-model")]
pub(crate) fn pool(project: &Project) -> Option<SelfPoolV1> {
    let existence = project.current_existence();
    let record = existence.journey().self_record()?;
    let pool = record.pool();
    let held = |tier: Tier| pool.iter().filter(move |(_, t)| **t == tier)
        .filter_map(|(id, _)| record.item(*id)).map(|i| item(record, i)).collect::<Vec<_>>();
    Some(SelfPoolV1 {
        existence_ref: existence.id().to_string(),
        journey_ref: existence.current_journey().to_string(),
        long: held(Tier::Long),
        short: held(Tier::Short),
        released: u32::try_from(pool.values().filter(|tier| !tier.is_held()).count()).unwrap_or(u32::MAX),
        relations: record.relations().iter()
            .map(|r| SelfRelationV1 { id: r.id.to_string(), with: r.with.clone(), description: r.description.clone() })
            .collect(),
        strand: record.changes()
            .filter_map(|(revision, change)| Some(SelfStrandV1 {
                revision, step_ref: change.at?.to_string(), change: step_change(record, change),
            }))
            .collect(),
    })
}

/// The change the close of `at` made, in whichever Existence's pool recorded it.
#[cfg(feature = "self-model")]
pub(crate) fn at_step(project: &Project, at: crate::StepRef) -> Option<StepSelfV1> {
    project.existences()
        .filter_map(|existence| existence.journey().self_record())
        .find_map(|record| record.changes().find(|(_, change)| change.at == Some(at)).map(|(_, change)| step_change(record, change)))
}
