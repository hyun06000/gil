//! Project — **세계와 자기 자신이 한 파일에 함께 눕는 자리.**
//!
//! format 2 까지 저장의 뿌리는 Cycle Graph 하나였다. format 3 에서 그것은 뿌리의 **한 칸**이
//! 되고, 그 옆에 지속적 Existence 들과 「지금 누가 행동하는가」가 선다.
//!
//! ```text
//! Project
//! ├─ world                  Chain → Cycles (chain-core), or legacy Cycles
//! ├─ existences             지속적 행동 주체들  — 나는 누구인가
//! ├─ existence_states       그들의 State 객체
//! └─ current_existence_ref  지금 행동하는 존재
//! ```
//!
//! 두 축을 한 파일에 두는 것은 **원자성 때문이다**(Existence Model §4). Node 를 닫으면서
//! Journey 가 함께 확정되어야 하는데, 저장이 둘로 갈리면 그 둘을 한 번에 눕힐 수 없다.
//! 이 레포의 저장은 이미 임시 파일에 쓰고 제자리로 옮기는 꼴이라, 한 파일이면 원자성이
//! 공짜로 따라온다.
//!
//! # `gil start` 가 한 번에 만드는 것
//!
//! ```text
//! Existence X1
//! Existence State ES0        (빈 객체 · 실재해야 한다)
//! Journey revision X1@J0     (ES0 을 가리키고 나머지 head 는 null)
//! current_existence_ref      existence:X1
//! Chain C1                   chain-core에서만 생성 · Open · X1이 소유
//! └─ Cycle C1                interview · Open · X1 이 소유
//! ```
//!
//! 어느 하나만 저장된 중간 상태를 허용하지 않는다. 사용자 호칭·Relation·프로젝트 목표는
//! 여기서 받지 않는다 — 그것은 설정값이 아니라 **최초 Interview 안에서 형성되는 것**이다.

use std::collections::BTreeMap;

use crate::cycle::{Cycle, CycleError, CycleKind};
use crate::cycles::{
    CycleCloseError, CycleId, CycleRevisit, CycleRevisitError, CycleTargetError, Cycles,
    CyclesError, OpenAfterRevisitError,
};
use crate::existence::{EndResult, EndedWill, Existence, ExistenceState};
use crate::node::NodeKind;
use crate::refs::{CycleRef, ExistenceRef, JourneyRef, SnapshotRef, StateRef, StepRef, WillRef};
use crate::report::Report;
use crate::artifact::{ManifestAddress, RegistryError, SnapshotRegistry};
use crate::rules::RuleSet;
use crate::will::{ActionContract, Will};

#[cfg(feature = "tracking-policy")]
mod tracking;

/// 복원할 때 함께 붙이는 추적 정책 기록의 자리 — 형식 10/11 을 읽는 빌드에만 값이 있다.
#[cfg(feature = "tracking-policy")]
type TrackingSlot = Option<crate::artifact::TrackingState>;
#[cfg(not(feature = "tracking-policy"))]
type TrackingSlot = ();

/// 최초 Existence 의 이름.
const FIRST_EXISTENCE: u32 = 1;
/// 최초 Existence State 의 이름. 초기 State 만 0 을 쓴다.
const FIRST_STATE: u32 = 0;
/// 처음 발급될 Will 의 이름. `W0` 은 없다.
const FIRST_WILL: u32 = 1;

/// 한 프로젝트의 상태 전부.
#[derive(Debug, Clone)]
pub struct Project {
    pub(crate) visual_state: Option<crate::visual_report::project::VisualState>,
    pub(crate) world: WorldGraph,
    existences: BTreeMap<u32, Existence>,
    existence_states: BTreeMap<u32, ExistenceState>,
    current_existence: ExistenceRef,
    /// **프로젝트 전체의** Will 이름 발급기(high-water mark).
    ///
    /// Existence 별이 아니다 — 한 Journey 안에 살더라도 다른 Existence 의 Will 과 이름을
    /// 나눠 쓰지 않는다(Node Model §2.1). 그래서 Journey 가 아니라 뿌리가 발급한다.
    next_will_id: u32,
    /// 이 프로젝트가 이름 붙인 Artifact 세계들.
    ///
    /// 여기 사는 것은 **이름과 manifest 주소**뿐이다. 파일 목록도 blob 도 들어오지 않는다 —
    /// 그것들은 `.gil/artifacts/` 의 content-addressed 창고가 진다(Artifact Model §10.5).
    artifacts: SnapshotRegistry,
    /// **이 프로젝트의 Journey 가 단일 종료 이력(`ended_wills`)으로 눕는가** — 형식 8/9.
    ///
    /// 설정이 아니라 프로젝트의 꼴이다. 시작할 때 정해지고, 읽을 때는 파일이 선언한 형식에서
    /// 온다. 조회나 실행으로 바뀌지 않는다 — 형식 4–7 의 프로젝트는 끝까지 `done_wills` 로
    /// 눕고, 미달성 종료를 받지 않는다(Storage Transition Contract §3.2).
    end_history: bool,
    /// 형식 10/11 의 추적 정책 기록. 승인된 정책으로 시작한 프로젝트에만 있다.
    #[cfg(feature = "tracking-policy")]
    pub(crate) tracking: Option<crate::artifact::TrackingState>,
}

/// Legacy worlds remain unwrapped when read; only new chain-profile projects create a Chain.
#[derive(Debug, Clone)]
pub(crate) enum WorldGraph {
    Legacy(Cycles),
    Chains(Vec<crate::Chain>),
}

impl Project {
    /// 프로젝트를 연다 — 최초 Existence 와 그가 소유한 최초 Interview Cycle 을 함께.
    ///
    /// 첫 Cycle 이 Interview 인 것은 [`Cycles::start`] 가 정한다. 여기서 더하는 것은
    /// **누가 그것을 여는가**다.
    /// 프로젝트를 연다 — 최초 Existence 와 그가 소유한 최초 Interview Cycle 을 함께.
    ///
    /// `first_world` 는 **`gil start` 가 실제로 관측한** 세계의 manifest 주소다. 그것이
    /// `snapshot:A1` 이 되고, 뿌리 Cycle 의 Entry 가 된다(Artifact Model §4).
    ///
    /// 빈 세계로 시작하지 않는다. 이미 파일이 있는 폴더에서 시작하면 **그 파일들이 A1** 이다.
    ///
    /// # 주소가 실재하는지는 여기서 보지 않는다
    ///
    /// 창고를 뒤지는 것은 I/O 라 도메인의 일이 아니다. 확정과 검증은
    /// [`ProjectSession`](crate::ProjectSession) 이 이미 했고, 복원할 때 다시 잰다.
    pub fn start(rules: RuleSet, first_world: ManifestAddress) -> Project {
        let existence = ExistenceRef::new(FIRST_EXISTENCE).expect("최초 Existence 는 X1 이다");
        let state = StateRef::new(FIRST_STATE).expect("초기 State 는 ES0 이다");

        let mut artifacts = SnapshotRegistry::new();
        let first = artifacts
            .intern(first_world)
            .expect("빈 registry 의 첫 발급은 A1 이다");

        let use_chain = cfg!(feature = "chain-core") && !rules.is_benchmark();
        #[cfg_attr(not(feature = "self-model"), allow(unused_mut))]
        let mut project = Project {
            visual_state: None,
            world: {
                let rules = if use_chain { rules.for_chain() } else { rules };
                let cycles = Cycles::start(rules, existence, first);
                if use_chain {
                    WorldGraph::Chains(vec![crate::Chain::start(cycles)])
                } else { WorldGraph::Legacy(cycles) }
            },
            existences: BTreeMap::from([(
                FIRST_EXISTENCE,
                Existence::start(existence, state),
            )]),
            existence_states: BTreeMap::from([(FIRST_STATE, ExistenceState)]),
            current_existence: existence,
            next_will_id: FIRST_WILL,
            artifacts,
            // `will-end-history` 는 `chain-core` 를 포함한다 — 종료 이력은 Chain 형식에만 있다.
            end_history: use_chain && cfg!(feature = "will-end-history"),
            #[cfg(feature = "tracking-policy")]
            tracking: None,
        };
        // Format 12–15: a project started by a self-model build keeps a self pool in its Journey from J0.
        #[cfg(feature = "self-model")]
        if project.end_history {
            let x1 = project.existence_mut(existence).expect("X1 was just made");
            x1.journey_mut().set_self_record(Some(crate::self_model::SelfRecord::default()));
        }
        project
    }

    /// **승인 정책으로 시작한 프로젝트** — 형식 10(공유 계약 §5.1, 구현 순서 4번).
    ///
    /// `first_world` 는 승인된 정책으로 관측·보관한 최초 세계다. 그것이 `snapshot:A1`·뿌리 Interview 의 Entry·
    /// 첫 Chain 의 Entry 이고, 같은 값이 시작 사건 `M1` 의 기준점이다. 정책 판·사건·기준점·Chain·Entry 는 이 값
    /// 하나에서 함께 생기고 한 번의 상태 저장으로 확정된다 — 보관 대기 상태의 start 는 없다.
    #[cfg(feature = "tracking-policy")]
    pub(crate) fn start_tracked(
        rules: RuleSet,
        first_world: ManifestAddress,
        policy: crate::artifact::start_policy::PolicyRecord,
        sync_base: crate::artifact::start_policy::SyncBase,
    ) -> Result<Project, crate::artifact::TrackingError> {
        let mut project = Project::start(rules, first_world);
        let chain = project.current_chain().expect("tracking-policy 는 Chain 형식이다");
        let start = crate::artifact::StartEvent { chain: chain.id(), snapshot: chain.entry_snapshot() };
        let tracking = crate::artifact::TrackingState::started(policy, sync_base, start)?;
        tracking.check_links(project.chains(), project.artifacts())?;
        project.tracking = Some(tracking);
        Ok(project)
    }

    /// 형식 10/11 의 추적 정책 기록. 다른 형식에서는 `None`.
    #[cfg(feature = "tracking-policy")]
    pub(crate) fn tracking(&self) -> Option<&crate::artifact::TrackingState> {
        self.tracking.as_ref()
    }

    /// 이 프로젝트가 **종료 결과를 기록하는 형식**(8/9)인가.
    ///
    /// 형식 4–7 에서는 `false` 다. 그 프로젝트에서 닫힌 약속은 전부 달성이며, 그 사실은
    /// 형식이 말하므로 기록마다 적혀 있지 않다.
    pub fn records_end_results(&self) -> bool {
        self.end_history
    }

    /// Whether this project keeps a self pool (formats 12–15).
    pub fn records_self(&self) -> bool {
        #[cfg(feature = "self-model")]
        return self.current_existence().journey().self_record().is_some();
        #[cfg(not(feature = "self-model"))]
        false
    }

    /// The **candidate** of the explicit 6 → 8 / 7 → 9 transition (Storage Transition Contract
    /// §7): the same Project, now recording end results. Every ended Will of a format 6/7 record
    /// was restored as `achieved` — that is what format 6/7 meant — and keeps that result; nothing
    /// is reclassified. The caller validates the result through a full format 8/9 load and a
    /// value-preservation check before anything is written; nothing calls this on its own.
    #[cfg(feature = "will-end-history")]
    pub(crate) fn into_end_history_candidate(mut self) -> Project {
        self.end_history = true;
        self
    }

    /// 그 이름의 약속이 **이미 끝났다면** 그 기록. 진행 중이거나 없는 이름이면 `None`.
    pub fn ended_will(&self, will: WillRef) -> Option<&EndedWill> {
        self.existences
            .values()
            .flat_map(|existence| existence.journey().ended_wills())
            .find(|ended| ended.will().id() == will)
    }

    /// 그 자리를 대상으로 한 약속이 **기록된 종료 결과.**
    ///
    /// 형식 4–7 에서는 언제나 `None` 이다 — 그 형식은 결과를 기록하지 않는다(전부 달성이다).
    /// 읽기 화면이 「달성」 표시를 옛 기록에 소급해 붙이지 않게 하려는 것이다.
    pub fn recorded_end_result(&self, step: StepRef) -> Option<EndResult> {
        if !self.end_history {
            return None;
        }
        self.existences
            .values()
            .flat_map(|existence| existence.journey().ended_wills())
            .find(|ended| ended.will().target() == step)
            .map(EndedWill::result)
    }

    /// 그 Cycle 안에서 **가장 먼저 기록된 미달성 종료.** 없으면 `None`.
    ///
    /// 이것이 있는 Experiment 는 실패로만 닫힌다(계약 E8). Step 이름은 Cycle 안에서 발급
    /// 순서이므로 가장 작은 대상이 가장 먼저 열린 자리다.
    pub fn unachieved_in(&self, cycle: CycleRef) -> Option<&EndedWill> {
        self.existences
            .values()
            .flat_map(|existence| existence.journey().ended_wills())
            .filter(|ended| ended.result() == EndResult::Unachieved && ended.will().target().cycle() == cycle)
            .min_by_key(|ended| ended.will().target().step())
    }

    /// Real current container, absent in format 4/5. Serial Current is the last Chain.
    pub fn current_chain(&self) -> Option<&crate::Chain> { self.chains().last() }

    pub fn chains(&self) -> &[crate::Chain] {
        match &self.world { WorldGraph::Chains(chains) => chains, _ => &[] }
    }

    pub fn cycle_graphs(&self) -> Box<dyn Iterator<Item = &Cycles> + '_> {
        match &self.world {
            WorldGraph::Legacy(cycles) => Box::new(std::iter::once(cycles)),
            WorldGraph::Chains(chains) => Box::new(chains.iter().map(|chain| chain.cycles())),
        }
    }
    pub fn all_cycles(&self) -> impl Iterator<Item = &Cycle> {
        self.cycle_graphs().flat_map(|cycles| cycles.nodes().iter())
    }

    /// Explicit serial successor. Creation does not advance Journey or confirm a new world.
    pub fn open_child_chain(&mut self) -> Result<crate::ChainRef, crate::ChainError> {
        use crate::ChainError;
        let parent = self.current_chain().ok_or(ChainError::LegacyProject)?;
        #[cfg(feature = "tracking-policy")]
        if self.refuse_while_halted().is_err() { return Err(ChainError::Invalid("archive halt marker is present; release it in the Monitor first")); }
        if !parent.is_closed() { return Err(ChainError::ParentOpen(parent.id())); }
        let id = crate::ChainRef::new(parent.id().number().checked_add(1).ok_or(ChainError::IdExhausted)?)
            .ok_or(ChainError::IdExhausted)?;
        // A stored allocator always has room for its next value.
        id.number().checked_add(1).ok_or(ChainError::IdExhausted)?;
        let first = parent.cycles().next_name();
        first.checked_add(1).ok_or(ChainError::IdExhausted)?;
        let entry = parent.successor_entry().unwrap();
        // The world-first add-on is chosen at start and kept: a Chain that follows one that began
        // with a Survey begins with a Survey too.
        let rules = parent.cycles().rules().clone();
        #[cfg(feature = "world-cycles")]
        let rules = if parent.cycles().nodes().first().is_some_and(|c| c.kind() == CycleKind::Survey) { rules.beginning_with_survey() } else { rules };
        let cycles = Cycles::start_at(rules, self.current_existence_ref(), entry, first);
        let mut chain = crate::Chain::restore(id, self.current_existence_ref(), entry, Some(parent.id()), cycles);
        // The profile is inherited: a Chain without a ledger is followed by one without, and
        // no approval is copied. The execution contract is not inherited — it is this build's
        // contract for Chains it opens, so a closed item-queue Chain may be followed by an
        // exploration Chain while its own record keeps the meaning it was written with.
        if parent.approved_plan.is_some() { chain.approved_plan = Some(crate::approved_plan::PlanState::for_new_chain()); }
        let mut next = self.clone();
        let WorldGraph::Chains(chains) = &mut next.world else { unreachable!() };
        chains.push(chain);
        next.check_restored().map_err(|_| ChainError::Invalid("successor violates Project invariants"))?;
        *self = next;
        Ok(id)
    }

    /// Container close changes neither Will nor Journey nor the artifact registry.
    pub fn close_chain(&mut self, report: Report) -> Result<crate::ChainRef, crate::ChainError> {
        #[cfg(feature = "tracking-policy")]
        {
            if self.refuse_while_halted().is_err() {
                return Err(crate::ChainError::Invalid("archive halt marker is present; release it in the Monitor first"));
            }
            // 보관 확정 전에는 Chain 을 닫지 않는다(공유 계약 §12 O-3). 종료 Synthesis 승인에서 이미 막지만 파일이 두 번째 통로다.
            if self.waiting_event().is_some() {
                return Err(crate::ChainError::Invalid("a scope change still waits for its baseline archive"));
            }
        }
        let owner = self.current_existence_ref();
        let journey = self.current_existence().current_journey();
        let WorldGraph::Chains(chains) = &mut self.world else { return Err(crate::ChainError::LegacyProject); };
        let chain = chains.last_mut().unwrap();
        let mut next = chain.clone();
        next.close(report)?;
        next.validate_state(owner, journey)?;
        let id = next.id();
        *chain = next;
        Ok(id)
    }

    pub(crate) fn check_chains(&self) -> Result<(), crate::ChainError> {
        use crate::ChainError::Invalid;
        let mut previous: Option<&crate::Chain> = None;
        let mut ids = std::collections::BTreeSet::new();
        for (index, chain) in self.chains().iter().enumerate() {
            if chain.id().number() as usize != index + 1 || chain.parent() != previous.map(|p| p.id()) {
                return Err(Invalid("Chains must form one serial parent lineage"));
            }
            let owner = self.existence(chain.existence()).ok_or(Invalid("unknown Chain owner"))?;
            chain.validate_state(chain.existence(), owner.current_journey())?;
            if !chain.is_closed() && chain.existence() != self.current_existence_ref() {
                return Err(Invalid("open Chain must belong to Current Existence"));
            }
            if let Some(parent) = previous {
                if parent.approved_plan.is_some() != chain.approved_plan.is_some() { return Err(Invalid("Chain plan profile cannot change")); }
                // One direction only: a successor of an exploration Chain cannot fall back to
                // the item queue, which would let queue rules consume requirements again.
                if parent.approved_plan.as_ref().is_some_and(|plan| plan.exploration())
                    && !chain.approved_plan.as_ref().is_some_and(|plan| plan.exploration()) {
                    return Err(Invalid("Chain execution contract cannot return to the item queue"));
                }
                if !parent.is_closed() || parent.successor_entry() != Some(chain.entry_snapshot())
                    || chain.cycles().nodes()[0].id().raw() != parent.cycles().next_name() {
                    return Err(Invalid("successor must inherit a closed parent's Exit and global Cycle allocator"));
                }
            } else if chain.cycles().nodes()[0].id().raw() != 1 {
                return Err(Invalid("first Chain must start at Cycle C1"));
            }
            for cycle in chain.cycles().nodes() {
                if !ids.insert(cycle.id()) { return Err(Invalid("duplicate Project-wide Cycle ID")); }
                if cycle.id().raw() < chain.cycles().nodes()[0].id().raw() {
                    return Err(Invalid("Cycle ID precedes its Chain's allocation boundary"));
                }
            }
            if index + 1 == self.chains().len() && chain.is_closed()
                && chain.journey() != Some(owner.current_journey()) {
                return Err(Invalid("closed Current Chain Journey must match its owner's Current"));
            }
            previous = Some(chain);
        }
        Ok(())
    }

    /// 이 프로젝트가 이름 붙인 세계들. 읽기만 한다.
    pub(crate) fn artifacts(&self) -> &SnapshotRegistry {
        &self.artifacts
    }

    /// **지금 유효한 Artifact 세계** — 캐시가 아니라 구조에서 유도한다.
    ///
    /// 계산은 [`Cycle::world_snapshot`](crate::Cycle::world_snapshot) 한 자리에만 있다.
    /// dirty 판정·Cycle Exit·훗날의 restore 가 **같은 함수**를 쓴다 — 두 자리에 적으면
    /// 한쪽이 낡고, 그러면 「닫을 수 있다」와 「되돌아갈 곳」이 서로 다른 세계를 가리킨다.
    pub fn world_snapshot(&self) -> SnapshotRef {
        // A Chain closed with `revisit` asks for the world of the Cycle it named: the folder is
        // dirty against it until it is restored, and the next Chain starts from it.
        if let Some(world) = self.current_chain().filter(|chain| chain.declared_action() == Some("revisit")).and_then(|chain| chain.successor_entry()) {
            return world;
        }
        let cycle = self.cycles().current();
        // 닫힌 경계 T 에서 관리 사건이 기준점을 보관했으면 그 경계의 세계는 그 기준점이다 — B(T)(공유 계약 §6.1). 과거의 Exit 은
        // 그대로 두고 사건이 그 옆에 선다. 사건이 없으면 현행 그대로 T 의 Exit 이다.
        #[cfg(feature = "tracking-policy")]
        if cycle.is_closed()
            && let Some(baseline) = self.tracking.as_ref().and_then(|tracking| tracking.baseline_at(cycle.id().to_ref()))
        {
            return baseline;
        }
        cycle.world_snapshot()
    }

    /// 그 이름이 가리키는 세계의 manifest 주소. 모르는 이름이면 `None`.
    ///
    /// **사람에게 보이는 이름이 아니다.** 공개 표면은 `snapshot:A1` 하나이고, 이 주소는
    /// receipt 에 기본으로 실리지 않는다(Artifact Model §13·§15). 저장과 진단이 쓴다.
    pub fn world_manifest(&self, world: SnapshotRef) -> Option<&ManifestAddress> {
        self.artifacts.resolve(world)
    }

    /// 다음에 발급될 Snapshot 이름의 수.
    pub fn next_snapshot_id(&self) -> u32 {
        self.artifacts.next_id()
    }

    /// 이름 붙은 세계들 — 이름 오름차순.
    pub fn snapshots(&self) -> impl Iterator<Item = (SnapshotRef, &ManifestAddress)> {
        self.artifacts
            .records()
            .iter()
            .map(|record| (record.id(), record.manifest()))
    }

    /// 다음에 발급될 Will 의 이름 값.
    pub fn next_will_id(&self) -> u32 {
        self.next_will_id
    }

    /// 지금 행동하는 존재가 하려는 행동. 없으면 **GIL 은 지어내지 않는다.**
    pub fn active_will(&self) -> Option<&Will> {
        self.current_existence().active_will()
    }

    fn existence_mut(&mut self, id: ExistenceRef) -> Option<&mut Existence> {
        self.existences.get_mut(&id.number())
    }

    /// World Graph. 읽기만 한다.
    pub fn cycles(&self) -> &Cycles {
        match &self.world { WorldGraph::Legacy(cycles) => cycles, WorldGraph::Chains(chains) => chains.last().unwrap().cycles() }
    }

    /// World Graph — 고치기 위해.
    pub fn cycles_mut(&mut self) -> &mut Cycles {
        match &mut self.world { WorldGraph::Legacy(cycles) => cycles, WorldGraph::Chains(chains) => &mut chains.last_mut().unwrap().cycles }
    }

    /// 지금 행동하는 존재.
    pub fn current_existence_ref(&self) -> ExistenceRef {
        self.current_existence
    }

    /// 지금 행동하는 존재의 Journey.
    ///
    /// 복원 검사를 통과한 상태에서는 언제나 있다 — `current_existence_ref` 가 실재하는지는
    /// 파일을 세울 때 이미 쟀다.
    pub fn current_existence(&self) -> &Existence {
        self.existence(self.current_existence)
            .expect("current_existence_ref 는 언제나 실재하는 Existence 를 가리킨다")
    }

    /// 이름으로 하나를 찾는다.
    pub fn existence(&self, id: ExistenceRef) -> Option<&Existence> {
        self.existences.get(&id.number())
    }

    /// 만든 순서대로 전부.
    pub fn existences(&self) -> impl Iterator<Item = &Existence> {
        self.existences.values()
    }

    /// 그 이름의 State 가 실재하는가.
    pub fn has_state(&self, state: StateRef) -> bool {
        self.existence_states.contains_key(&state.number())
    }

    /// 이름순으로 전부.
    pub fn existence_states(&self) -> impl Iterator<Item = (StateRef, ExistenceState)> + '_ {
        self.existence_states.iter().map(|(number, state)| {
            (
                StateRef::new(*number).expect("발급된 State 이름은 reference 가 된다"),
                *state,
            )
        })
    }

    /// 지금 Cycle 이 적어 둔 다음 Cycle 을 연다 — **지금 행동하는 존재의 이름으로.**
    ///
    /// Node 를 연 Existence 와 닫는 Existence 는 같아야 하므로(Node Model §13-6), 여는
    /// 순간의 Current 를 그 Cycle 에 새긴다.
    pub fn open_child_cycle(&mut self, kind: CycleKind) -> Result<CycleId, CyclesError> {
        self.open_child_cycle_linked(kind, None)
    }

    /// Whether the current Chain began with a Survey (world-first add-on). Every rule the add-on
    /// brings is keyed on this, never on the build alone: a Chain that began with an Interview
    /// keeps the ordinary rules in a build that holds the add-on.
    pub fn world_first(&self) -> bool {
        cfg!(feature = "world-cycles")
            && self.current_chain().is_some()
            && self.cycles().nodes().first().is_some_and(|first| first.kind() == CycleKind::Survey)
    }

    /// The Cycle kinds that can be offered in the current Chain: Survey and Explore only where the
    /// Chain began with a Survey.
    pub fn offered_cycle_kinds(&self) -> Vec<CycleKind> {
        let world = self.world_first();
        CycleKind::ALL.into_iter().filter(|&kind| {
            if kind.reads_world() { return world; }
            if kind == CycleKind::Experiment && self.exploration_contract()
                && self.plan_ready().is_err() {
                return false;
            }
            self.world_read_first(kind).is_ok()
        }).collect()
    }

    /// World-first order (`world-cycles`): a Chain that began with a Survey opens no Interview and
    /// no Experiment until an Explore has closed in it. An Interview opened earlier could not
    /// close: its plan proposal would be refused for the same reason.
    fn world_read_first(&self, kind: CycleKind) -> Result<(), String> {
        let cycles = self.cycles().nodes();
        let began_with_survey = cycles.first().is_some_and(|first| first.kind() == CycleKind::Survey);
        // A Chain that began with an Interview did not choose the add-on: it opens no Survey or Explore.
        if kind.reads_world() {
            return match began_with_survey {
                true => Ok(()),
                false => Err(crate::locale::text("cycle.err.world_first_only").into()),
            };
        }
        if began_with_survey && !cycles.iter().any(|cycle| cycle.kind() == CycleKind::Explore && cycle.is_closed()) {
            return Err(crate::locale::text("plan.err.explore_first").into());
        }
        Ok(())
    }

    /// The same door with the requirement link an exploration Chain requires of an Experiment.
    /// An item-queue Chain takes none, and an Interview never carries one.
    pub fn open_child_cycle_linked(
        &mut self,
        kind: CycleKind,
        link: Option<&crate::approved_plan::ExperimentLink>,
    ) -> Result<CycleId, CyclesError> {
        let existence = self.current_existence;
        self.world_read_first(kind).map_err(CyclesError::Plan)?;
        let binding = if kind == CycleKind::Experiment { self.next_plan_execution(link).map_err(CyclesError::Plan)? } else { None };
        // 형식 10/11: Entry 는 S(N) 이고 Experiment 는 적용 정책으로 확정한 세계에서만 연다(공유 계약 §6.2). 복제본에서 연 뒤
        // load 와 같은 검사를 통과했을 때만 갈아 끼운다 — 거절하면 이름 발급기도 움직이지 않는다.
        #[cfg(feature = "tracking-policy")]
        if self.tracking.is_some() {
            let source = self.tracked_entry(kind).map_err(CyclesError::Tracking)?;
            let mut next = self.clone();
            let id = next.cycles_mut().open_child_from(kind, existence, source)?;
            if let Some(binding) = binding { next.bind_plan_execution(binding, id.to_ref().to_string()); }
            next.check_tracking_after_open().map_err(CyclesError::Tracking)?;
            *self = next;
            return Ok(id);
        }
        let id = self.cycles_mut().open_child(kind, existence)?;
        if let Some(binding) = binding { self.bind_plan_execution(binding, id.to_ref().to_string()); }
        Ok(id)
    }

    /// **되돌아온 자리에서 새 갈래를 연다** — 지금 행동하는 존재의 이름으로.
    ///
    /// [`Project::open_child_cycle`] 과 같은 provenance 규칙을 쓴다. 연 Existence 와 닫는
    /// Existence 는 같아야 하므로 여는 순간의 Current 를 새기고, 컨테이너이므로 **Will 도
    /// Journey 판도 만들지 않는다**(Will Model §5 · Existence Model §4).
    pub(crate) fn open_branch_cycle(
        &mut self,
        kind: CycleKind,
        link: Option<&crate::approved_plan::ExperimentLink>,
    ) -> Result<CycleId, OpenAfterRevisitError> {
        #[cfg(feature = "tracking-policy")]
        self.refuse_while_halted().map_err(OpenAfterRevisitError::Plan)?;
        let existence = self.current_existence;
        self.world_read_first(kind).map_err(OpenAfterRevisitError::Plan)?;
        let binding = if kind == CycleKind::Experiment {
            // The item queue keeps its one fixed sentence. A requirement link is an input the
            // Agent can correct, so the exploration contract says which part was refused.
            let exploration = self.exploration_contract();
            self.next_plan_execution(link).map_err(|why| match exploration || link.is_some() {
                true => OpenAfterRevisitError::Plan(why),
                false => OpenAfterRevisitError::PlanBinding,
            })?
        } else { None };
        let id = self.cycles_mut().open_after_revisit(kind, existence)?;
        if let Some(binding) = binding { self.bind_plan_execution(binding, id.to_ref().to_string()); }
        Ok(id)
    }

    /// **적어 둔 Cycle 계층의 되돌아감을 밟는다 — 논리적 이동 하나.**
    ///
    /// 여기서 바뀌는 것은 서 있는 자리와 pending 둘뿐이다. Will 도, Journey 판도, Snapshot
    /// 도, 새 Cycle 도 만들지 않는다 — 컨테이너 사이의 이동은 그 어느 것도 아니기 때문이다
    /// (Will Model §5 · Existence Model §4).
    ///
    /// 세계를 실제로 되돌리는 일은 이 순수 계층이 할 수 없다. 어느 세계인지만 돌려준다.
    ///
    /// **밖으로 나가는 문이 아니다.** 세계 투영과 ②→③ 순서까지 갖춘
    /// [`ProjectSession::revisit_cycle`](crate::ProjectSession::revisit_cycle) 만 공개한다 —
    /// 순수 계층만 부르면 논리는 옮겨졌는데 폴더는 옛 세계인 상태를 만들 수 있다.
    pub(crate) fn revisit_cycle(&mut self) -> Result<CycleRevisit, CycleRevisitError> {
        self.cycles_mut().revisit()
    }

    /// 되돌아온 뒤 아직 소비되지 않은 결정이 있는가 — **있으면 Graph 를 바꾸지 않는다.**
    ///
    /// Step 을 열고 닫는 두 문은 [`Cycles`] 의 메서드를 지나지 않고 지금 Cycle 을 곧장
    /// 만지므로, 그 자리에서 다시 묻는다. 지금 서 있는 자리는 닫힌 대상 조상이라 어차피
    /// 막히지만, 「이미 닫혔다」는 말은 **무엇을 해야 하는지**를 알려 주지 않는다.
    pub(crate) fn no_pending_revisit(&self) -> Result<(), ActionError> {
        match self.cycles().pending_revisit() {
            Some(from) => Err(ActionError::RevisitPending {
                from: from.to_ref(),
                target: self.cycles().current_id().to_ref(),
            }),
            None => Ok(()),
        }
    }

    /// 저장이 읽어 온 값으로 다시 세운다.
    pub(crate) fn restore(
        world: WorldGraph,
        existences: BTreeMap<u32, Existence>,
        existence_states: BTreeMap<u32, ExistenceState>,
        current_existence: ExistenceRef,
        next_will_id: u32,
        artifacts: SnapshotRegistry,
        end_history: bool,
    ) -> Result<Project, ProjectError> {
        Project::restore_with(world, existences, existence_states, current_existence, next_will_id, artifacts, end_history,
            TrackingSlot::default())
    }

    /// 형식 10/11 의 복원 — `tracking` 기록을 **불변식 검사 전에** 붙인다.
    ///
    /// 관리 사건이 기준점을 보관한 경계의 자식은 Entry 가 부모의 Exit 이 아니라 그 기준점이다(공유 계약 §6.2). 그 기록을 모르는 채로
    /// 옛 규칙 ③ 을 먼저 재면 정상 기록이 거절되므로, 추적 기록이 있는 Chain 의 Entry 는 그 기록의 검사(①·②)가 잰다. 구조 검사는
    /// 그대로 먼저 지난다.
    #[cfg(feature = "tracking-policy")]
    pub(crate) fn restore_tracked(
        world: WorldGraph,
        existences: BTreeMap<u32, Existence>,
        existence_states: BTreeMap<u32, ExistenceState>,
        current_existence: ExistenceRef,
        next_will_id: u32,
        artifacts: SnapshotRegistry,
        end_history: bool,
        tracking: crate::artifact::TrackingState,
    ) -> Result<Result<Project, crate::artifact::TrackingError>, ProjectError> {
        let project = Project::restore_with(world, existences, existence_states, current_existence, next_will_id, artifacts,
            end_history, Some(tracking))?;
        let checked = project.tracking.as_ref().expect("방금 붙였다").check_links(project.chains(), project.artifacts());
        Ok(checked.map(|()| project))
    }

    #[allow(clippy::too_many_arguments)]
    fn restore_with(
        world: WorldGraph,
        existences: BTreeMap<u32, Existence>,
        existence_states: BTreeMap<u32, ExistenceState>,
        current_existence: ExistenceRef,
        next_will_id: u32,
        artifacts: SnapshotRegistry,
        end_history: bool,
        tracking: TrackingSlot,
    ) -> Result<Project, ProjectError> {
        #[cfg(not(feature = "tracking-policy"))]
        let () = tracking;
        let project = Project {
            visual_state: None,
            world,
            existences,
            existence_states,
            current_existence,
            next_will_id,
            artifacts,
            end_history,
            #[cfg(feature = "tracking-policy")]
            tracking,
        };
        project.check_restored()?;
        Ok(project)
    }

    /// 되살아난 값이 **`gil start` 로 만들 수 있는 것**인지 판정한다.
    ///
    /// Cycle Graph 안쪽의 불변식은 [`Cycles`] 가 이미 쟀다. 여기서 재는 것은 **두 축이
    /// 서로 맞물리는가**뿐이다 — 존재와 그 판, 그리고 열린 Cycle 의 주인.
    fn check_restored(&self) -> Result<(), ProjectError> {
        self.check_chains().map_err(ProjectError::Chain)?;
        // ① 지금 행동한다는 그 존재가 실재하는가.
        let current = self
            .existence(self.current_existence)
            .ok_or(ProjectError::UnknownCurrentExistence(self.current_existence))?;

        for existence in self.existences.values() {
            let id = existence.id();
            // ② 서 있다는 그 판이 실재하는가. 그리고 제 존재의 판인가.
            let journey = existence.current_journey();
            if journey.existence() != id {
                return Err(ProjectError::JourneyOfAnotherExistence {
                    existence: id,
                    journey,
                });
            }
            let Some(revision) = existence.current_revision() else {
                return Err(ProjectError::UnknownCurrentJourney {
                    existence: id,
                    journey,
                });
            };
            // ③ 그 판이 가리키는 State 가 실재하는가. **비어 있을 수 없는 자리다.**
            let state = revision.existence_state();
            if !self.has_state(state) {
                return Err(ProjectError::UnknownExistenceState {
                    existence: id,
                    state,
                });
            }
        }

        // ④ 열린 Cycle 은 **지금 행동하는 존재**의 것이어야 한다.
        //
        // Node 를 연 Existence 와 닫는 Existence 는 같아야 하고, 열린 Node 가 있는 동안
        // 전환을 막는다. 그러므로 파일에서 이 둘이 갈렸다면 걸어서 만들 수 없는 상태다.
        for cycle in self.all_cycles() {
            if !cycle.is_closed() && cycle.existence() != current.id() {
                return Err(ProjectError::OpenCycleOfAnotherExistence {
                    cycle: cycle.id(),
                    owner: cycle.existence(),
                    current: current.id(),
                });
            }
        }

        self.check_restored_wills()?;
        self.check_restored_provenance()?;
        self.check_restored_worlds()?;
        self.check_restored_end_history()?;
        Ok(())
    }

    /// **종료 이력이 걸어서 만들 수 있는 꼴인가** — 계약의 E3·E4·E7·E8.
    ///
    /// 이름의 유일·순서(E2), 판의 머리(E6), 닫힌 자리 → 종료 기록(E5)은 위의 세 검사가 이미
    /// 쟀다. 여기서 더 재는 것은 **종료 기록 → 닫힌 자리** 방향과, 미달성 기록이 실험을
    /// 어떻게 묶는가다.
    ///
    /// 형식 4–7 에는 적용하지 않는다. 그 형식에는 미달성 기록이 없고, 기존 기록이 읽히던
    /// 조건을 이 작업으로 좁히지 않는다.
    fn check_restored_end_history(&self) -> Result<(), ProjectError> {
        if !self.end_history {
            // E3 의 형식 쪽 절반: 결과를 적지 않는 형식에 미달성이 있을 수 없다.
            for ended in self.existences.values().flat_map(|e| e.journey().ended_wills()) {
                if ended.result() == EndResult::Unachieved {
                    return Err(ProjectError::UnachievedWithoutEndHistory(ended.will().id()));
                }
            }
            return Ok(());
        }
        if self.chains().is_empty() {
            return Err(ProjectError::EndHistoryWithoutChain);
        }

        // E4: 모든 종료 기록의 대상 자리는 실재하고 닫혀 있으며, 한 자리에 기록은 하나다.
        let mut targets: Vec<(StepRef, WillRef)> = Vec::new();
        for ended in self.existences.values().flat_map(|e| e.journey().ended_wills()) {
            let (will, target) = (ended.will().id(), ended.will().target());
            let cycle = self.all_cycles().find(|cycle| cycle.id().to_ref() == target.cycle());
            let node = cycle.and_then(|cycle| cycle.steps().node(crate::walk::NodeId::from_raw(target.step())));
            let (Some(cycle), Some(node)) = (cycle, node) else {
                return Err(ProjectError::EndedWillWithoutStep { will, target });
            };
            if !node.is_closed() {
                return Err(ProjectError::EndedWillOnOpenStep { will, target });
            }
            if let Some((_, first)) = targets.iter().find(|(seen, _)| *seen == target) {
                return Err(ProjectError::TwoEndedWillsForOneStep { step: target, first: *first, second: will });
            }
            targets.push((target, will));

            // E7: 미달성 종료는 Experiment 의 자리에만 있다. Interview 에는 실패 경로가 없다.
            if ended.result() == EndResult::Unachieved && cycle.kind() != CycleKind::Experiment {
                return Err(ProjectError::UnachievedOutsideExperiment { will, target, kind: cycle.kind() });
            }
        }

        // E8: 미달성 종료가 있는 Experiment 는 실패로만 닫히고, 그 안에서 다시 시도하지 않는다.
        for cycle in self.all_cycles().filter(|cycle| cycle.kind() == CycleKind::Experiment) {
            let id = cycle.id().to_ref();
            let Some(first) = self.unachieved_in(id) else { continue };
            let (will, since) = (first.will().id(), first.will().target().step());
            for node in cycle.steps().nodes() {
                let step = cycle.step_ref(node.id);
                if node.id.raw() > since {
                    // 그 뒤에 난 실험 안 되돌아가기 갈래, 그리고 Analysis 뒤의 새 가설.
                    let after_analysis = node.kind == NodeKind::Hypothesis
                        && node.parent.and_then(|parent| cycle.steps().node(parent))
                            .is_some_and(|parent| parent.kind == NodeKind::Analysis);
                    if node.revisit_from.is_some() || after_analysis {
                        return Err(ProjectError::UnachievedExperimentRetried { cycle: id, will, step });
                    }
                }
                if node.id.raw() >= since && node.kind == NodeKind::Outcome {
                    if let Some(report) = node.report.as_ref() {
                        if !fails_and_closes(report) {
                            return Err(ProjectError::UnachievedExperimentNotFailed { cycle: id, will, at: step.to_string() });
                        }
                    }
                }
            }
            if let Some(report) = cycle.report() {
                if report.get(VERDICT) != Some(FAILURE) {
                    return Err(ProjectError::UnachievedExperimentNotFailed { cycle: id, will, at: id.to_string() });
                }
            }
        }
        Ok(())
    }

    /// format 4 의 Artifact 불변식을 다시 잰다 — **구조적 참조가 전부 실재하는가.**
    ///
    /// manifest 객체가 창고에 있는지는 여기서 보지 않는다. 그것은 I/O 라 저장 계층이
    /// 지고([`load`](crate::load)), 여기서는 **Graph 와 registry 가 서로 맞물리는가**만 잰다.
    ///
    /// 손상된 참조를 이름 순서나 지금 위치로 **추측해 고치지 않는다.** 고쳐진 Graph 는
    /// 무엇이 진짜였는지 더는 말하지 못한다.
    fn check_restored_worlds(&self) -> Result<(), ProjectError> {
        let known = |world: SnapshotRef| self.artifacts.resolve(world).is_some();
        // 형식 10/11: 최초 start 의 Chain 에서는 Entry 의 출처가 관리 사건의 기준점일 수 있다. 그 Chain 의 ③ 은 추적 기록의 검사
        // (공유 계약 §6.2 ①·②)가 사건을 읽고 잰다 — 여기서 옛 규칙으로 먼저 거절하지 않는다. 그 밖의 Chain 은 현행 그대로다.
        #[cfg(feature = "tracking-policy")]
        let start_chain = self.tracking.as_ref().map(|tracking| tracking.start().chain);
        #[cfg(not(feature = "tracking-policy"))]
        let start_chain: Option<crate::ChainRef> = None;
        let entry_by_events = |cycle: CycleRef| {
            start_chain.is_some_and(|start| self.chains().iter().any(|chain| chain.id() == start && chain.owns(cycle)))
        };

        for cycle in self.all_cycles() {
            let id = cycle.id().to_ref();

            // ① 모든 Cycle 은 Entry 를 지니고, 그 이름은 registry 에 있다.
            if !known(cycle.entry_snapshot()) {
                return Err(ProjectError::UnknownSnapshot {
                    at: WorldPlace::CycleEntry(id),
                    world: cycle.entry_snapshot(),
                });
            }

            // ② 열린 Cycle 에는 Exit 이 없고, 닫힌 Cycle 에는 반드시 있다.
            match (cycle.is_closed(), cycle.exit_snapshot()) {
                (false, Some(world)) => {
                    return Err(ProjectError::ExitOnOpenCycle { cycle: id, world });
                }
                (true, None) => return Err(ProjectError::ClosedCycleWithoutExit(id)),
                (true, Some(world)) if !known(world) => {
                    return Err(ProjectError::UnknownSnapshot {
                        at: WorldPlace::CycleExit(id),
                        world,
                    });
                }
                _ => {}
            }

            // ③ 자식의 Entry 는 **부모의 Exit** 이다. 다른 값이면 그 Cycle 은 걸어서
            //    만들 수 없다 — `open_child` 가 읽는 자리가 하나뿐이기 때문이다.
            if let Some(parent) = cycle.parent().filter(|_| !entry_by_events(id)) {
                let parent = self
                    .all_cycles()
                    .find(|candidate| candidate.id() == parent)
                    .expect("Cycles::restore 가 부모의 실재를 이미 쟀다");
                let inherited = parent.exit_snapshot();
                if inherited != Some(cycle.entry_snapshot()) {
                    return Err(ProjectError::EntryDoesNotFollowParent {
                        cycle: id,
                        parent: parent.id().to_ref(),
                        entry: cycle.entry_snapshot(),
                        parent_exit: inherited,
                    });
                }
            }

            // ④ 세계를 확정할 권한은 Verify 에만 있고, 닫힌 Verify 는 반드시 썼다.
            for node in cycle.steps().nodes() {
                let step = cycle.step_ref(node.id);
                match (node.kind == NodeKind::Verify, node.is_closed(), node.snapshot) {
                    (true, true, None) => {
                        return Err(ProjectError::ClosedVerifyWithoutSnapshot(step));
                    }
                    (true, false, Some(world)) => {
                        return Err(ProjectError::SnapshotOnOpenVerify { step, world });
                    }
                    (false, _, Some(world)) => {
                        return Err(ProjectError::SnapshotOnNonVerify {
                            step,
                            kind: node.kind,
                            world,
                        });
                    }
                    (true, true, Some(world)) if !known(world) => {
                        return Err(ProjectError::UnknownSnapshot {
                            at: WorldPlace::Verify(step),
                            world,
                        });
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Will 들이 **걸어서 만들 수 있는 꼴**인가.
    ///
    /// 여기서 재는 것에 시각은 하나도 없다. 이름의 발급 순서, `done_wills` 의 append 순서와
    /// reference 만으로 잰다 — 시각을 저장하지 않기로 했으므로 그것을 근거로 삼는 검사를
    /// 만들지 않는다.
    fn check_restored_wills(&self) -> Result<(), ProjectError> {
        if self.next_will_id < FIRST_WILL {
            return Err(ProjectError::WillAllocatorTooSmall {
                next_will_id: self.next_will_id,
                used: FIRST_WILL,
            });
        }

        let mut seen: Vec<WillRef> = Vec::new();
        let mut actives: Vec<WillRef> = Vec::new();

        for existence in self.existences.values() {
            let owner = existence.id();
            let journey = existence.journey();

            // ① 이름은 프로젝트 전체에서 유일하고, 발급기보다 앞서 있어야 한다.
            //    ② 그리고 같은 이름이 register 와 Done 목록에 동시에 있을 수 없다.
            let mut last_done: Option<WillRef> = None;
            for will in journey.ended_wills().iter().map(EndedWill::will).chain(journey.active_will()) {
                let id = will.id();
                if seen.contains(&id) {
                    return Err(ProjectError::DuplicateWill(id));
                }
                if id.number() >= self.next_will_id {
                    return Err(ProjectError::WillAllocatorTooSmall {
                        next_will_id: self.next_will_id,
                        used: id.number(),
                    });
                }
                seen.push(id);
                // ③ Will 은 그 Journey 를 가진 존재의 것이다.
                if will.existence() != owner {
                    return Err(ProjectError::WillOfAnotherExistence {
                        will: id,
                        owner: will.existence(),
                        journey: owner,
                    });
                }
            }

            // ④ Done 목록은 append-only 다. 한 존재는 한 번에 하나씩만 걸고 끝내므로
            //    끝낸 순서는 곧 발급 순서다 — 이름이 오름차순이 아니면 순서가 위조됐다.
            for will in journey.ended_wills().iter().map(EndedWill::will) {
                if let Some(previous) = last_done
                    && previous.number() >= will.id().number()
                {
                    return Err(ProjectError::DoneWillsOutOfOrder {
                        existence: owner,
                        previous,
                        found: will.id(),
                    });
                }
                last_done = Some(will.id());
            }

            if let Some(active) = journey.active_will() {
                actives.push(active.id());
            }

            self.check_restored_revisions(existence)?;
        }

        // ⑤ 하려는 행동은 프로젝트 전체에서 하나다 — 열린 Node 가 있는 동안 존재를
        //    바꿀 수 없으므로 둘이 동시에 걸린 상태는 걸어서 만들 수 없다.
        if actives.len() > 1 {
            return Err(ProjectError::TwoActiveWills(actives));
        }

        // ⑥ 걸린 행동은 **지금 행동하는 존재**의 것이고, ⑦ 지금 열려 있는 가장 깊은
        //    실행형 자리를 향해야 한다. 그리고 그 둘은 함께 있거나 함께 없어야 한다.
        let active = self.current_existence().active_will();
        let open_step = self.deepest_open_action_step();
        match (active, open_step) {
            (None, None) => {}
            (Some(will), None) => {
                return Err(ProjectError::ActiveWillWithoutOpenStep {
                    will: will.id(),
                    target: will.target(),
                });
            }
            (None, Some(step)) => return Err(ProjectError::OpenStepWithoutActiveWill(step)),
            (Some(will), Some(step)) => {
                if will.target() != step {
                    return Err(ProjectError::ActiveWillTargetsElsewhere {
                        will: will.id(),
                        target: will.target(),
                        open: step,
                    });
                }
            }
        }
        // 다른 존재가 행동을 걸어 둔 채 지금 행동하는 것이 바뀐 상태도 없다.
        if let Some(other) = actives
            .iter()
            .find(|id| active.is_none_or(|will| will.id() != **id))
        {
            return Err(ProjectError::ActiveWillOfAnotherExistence {
                will: *other,
                current: self.current_existence,
            });
        }
        Ok(())
    }

    /// 판들의 `will_head_ref` 가 Done 목록과 맞물리는가.
    fn check_restored_revisions(&self, existence: &Existence) -> Result<(), ProjectError> {
        let owner = existence.id();
        let journey = existence.journey();
        let index_of = |head: WillRef| {
            journey
                .ended_wills()
                .iter()
                .position(|ended| ended.will().id() == head)
        };

        // 판 번호가 오르면 Will 머리도 뒤로 가지 않는다. 앞선 판이 나중의 Done 을
        // 가리키면 그 판은 제 시점보다 뒤를 본 것이다 — 시각 없이 append 순서로 잰다.
        let mut floor: Option<usize> = None;
        for (number, revision) in journey.revisions() {
            let Some(head) = revision.will_head() else {
                continue;
            };
            let Some(at) = index_of(head) else {
                return Err(ProjectError::UnknownWillHead {
                    existence: owner,
                    revision: JourneyRef::new(owner, number),
                    head,
                });
            };
            if floor.is_some_and(|previous| at < previous) {
                return Err(ProjectError::WillHeadWentBackwards {
                    existence: owner,
                    revision: JourneyRef::new(owner, number),
                    head,
                });
            }
            floor = Some(at);
        }

        // 그리고 지금 서 있는 판의 머리는 **지금까지 마지막 Done** 이다.
        let current = existence
            .current_revision()
            .expect("서 있는 판이 실재하는지는 앞에서 이미 쟀다");
        let last = journey.last_ended_will().map(|ended| ended.will().id());
        if current.will_head() != last {
            return Err(ProjectError::CurrentWillHeadIsNotTheLast {
                existence: owner,
                head: current.will_head(),
                last,
            });
        }
        Ok(())
    }

    /// 닫힌 Node 의 provenance 가 실재하는 판을 가리키고, 그 판이 그 행동을 확정했는가.
    fn check_restored_provenance(&self) -> Result<(), ProjectError> {
        for cycle in self.all_cycles() {
            if let Some(journey) = cycle.journey() {
                self.must_have_revision(journey, cycle.existence())?;
            }
            if cycle.is_closed() && cycle.journey().is_none() {
                return Err(ProjectError::ClosedCycleWithoutJourney(cycle.id().to_ref()));
            }
            if !cycle.is_closed() && cycle.journey().is_some() {
                return Err(ProjectError::JourneyOnOpenCycle(cycle.id().to_ref()));
            }

            for node in cycle.steps().nodes() {
                let Some(journey) = node.journey else {
                    continue; // 열린 자리다 — 걷기가 이미 짝을 쟀다.
                };
                let step = cycle.step_ref(node.id);
                self.must_have_revision(journey, node.existence)?;

                // **닫힌 실행형 Node 의 판은 그 Node 의 행동을 확정한 판이다.**
                // 통합 Close 가 새 판의 머리를 방금 끝낸 Will 로 두므로, 그 둘은 같다.
                let existence = self
                    .existence(node.existence)
                    .expect("방금 실재를 확인했다");
                let head = existence
                    .journey()
                    .revision(journey.revision())
                    .and_then(|revision| revision.will_head());
                // 결과 값과 무관하다(E5) — 미달성으로 끝난 행동도 그 자리를 닫은 판의 머리다.
                let done = existence
                    .journey()
                    .ended_wills()
                    .iter()
                    .find(|ended| ended.will().target() == step)
                    .map(|ended| ended.will().id());
                if head.is_none() || head != done {
                    return Err(ProjectError::JourneyDoesNotHoldItsWill {
                        step,
                        journey,
                        head,
                        expected: done,
                    });
                }
            }
        }
        Ok(())
    }

    fn must_have_revision(
        &self,
        journey: JourneyRef,
        owner: ExistenceRef,
    ) -> Result<(), ProjectError> {
        if journey.existence() != owner {
            return Err(ProjectError::ProvenanceOfAnotherExistence { journey, owner });
        }
        match self
            .existence(owner)
            .and_then(|existence| existence.journey().revision(journey.revision()))
        {
            Some(_) => Ok(()),
            None => Err(ProjectError::UnknownProvenanceJourney(journey)),
        }
    }

    /// 지금 실제 행동을 수행하는 **가장 깊은 실행형 Open Node.**
    ///
    /// 한 번에 열린 Cycle 은 하나이고 그 안에 열린 Step 도 하나다. 컨테이너가 열려 있다는
    /// 이유만으로 가상의 자리를 만들지 않는다(Will Model §5).
    fn deepest_open_action_step(&self) -> Option<StepRef> {
        let cycle = self.cycles().current();
        if cycle.is_closed() {
            return None;
        }
        cycle.step_now_open().map(|at| cycle.step_ref(at))
    }

    /// 저장이 적어 갈 값들.
    pub(crate) fn parts(
        &self,
    ) -> (
        &Cycles,
        &BTreeMap<u32, Existence>,
        &BTreeMap<u32, ExistenceState>,
        ExistenceRef,
    ) {
        (
            self.cycles(),
            &self.existences,
            &self.existence_states,
            self.current_existence,
        )
    }
}

/// 지금 Cycle 안에서 다음에 할 수 있는 것들 — 편의를 위해 한 층 위로 올린다.
impl Project {
    pub fn current_cycle(&self) -> &Cycle {
        self.cycles().current()
    }
}

/// 방금 연 실행형 자리와 그와 함께 걸린 행동.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    pub step: StepRef,
    pub kind: NodeKind,
    pub will: WillRef,
}

/// 방금 닫은 실행형 자리 — 그 행동이 끝났고, 그것을 확정한 판이 하나 늘었다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closed {
    pub step: StepRef,
    pub kind: NodeKind,
    pub will: WillRef,
    pub journey: JourneyRef,
    /// 그 행동이 어떻게 끝났는가. 표시 없이 닫으면 언제나 달성이다.
    pub result: EndResult,
}

/// 방금 닫은 Cycle — **판은 늘지 않는다.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedCycle {
    pub cycle: CycleRef,
    pub kind: CycleKind,
    pub journey: JourneyRef,
}

/// **한 번에 눕는 것들.** 세계와 존재가 한 파일에 함께 사는 까닭이 여기 있다.
///
/// 실행형 Node 의 Open 과 Close 는 두 축을 동시에 움직인다 — Step 이 나고 Will 이 걸리고,
/// Step 이 닫히고 Will 이 끝나고 판이 하나 는다. 어느 하나만 저장된 중간 상태를 허용하지
/// 않으므로(Existence Model §4), 이 문들은 **통째로 복제해 두고 전부 성공했을 때만
/// 갈아 끼운다.** 중간에 어디서 실패하든 복제본을 버리면 그만이라, 되돌리는 코드를
/// 따로 짜지 않는다 — 되돌리는 코드는 언젠가 한 줄을 빠뜨린다.
impl Project {
    /// 실행형 Step 하나와 그것을 target 으로 한 Active Will 을 **함께** 연다.
    ///
    /// 계약 세 칸은 Agent 가 적는다. GIL 은 Node Kind 만 보고 그 내용을 지어내지 않는다
    /// (Will Model §7) — `question` 이라는 이름은 *무엇을* 물을지 모른다.
    pub fn open_action_step(
        &mut self,
        kind: NodeKind,
        contract: ActionContract,
    ) -> Result<Opened, ActionError> {
        self.no_pending_revisit()?;
        #[cfg(feature = "tracking-policy")]
        self.refuse_while_halted().map_err(ActionError::Tracking)?;
        let mut next = self.clone();
        let owner = next.current_existence;

        // ② 하려는 행동은 하나다. 걸린 것이 있으면 새로 열지 않는다.
        if let Some(active) = next.current_existence().active_will() {
            return Err(ActionError::WillAlreadyActive {
                will: active.id(),
                target: active.target(),
            });
        }

        self.check_step_history(kind)?;

        // ③④ 문법 판정이 먼저다 — 거절되면 이름도 Will 도 나지 않는다.
        let cycle = next.cycles_mut().current_mut();
        cycle.open_step(kind)?;
        let opened = cycle.steps().current().expect("방금 열었다");
        let target = cycle.step_ref(opened);

        // ⑤ 이름을 발급하고 ⑦ 그 자리에 못 박는다.
        let id = WillRef::new(next.next_will_id).expect("next_will_id 는 언제나 1 이상이다");
        next.next_will_id += 1;
        let will = contract.into_will(id, owner, target);
        next.existence_mut(owner)
            .expect("current_existence_ref 는 실재한다")
            .journey_mut()
            .set_active_will(will);

        // ⑧⑨⑩ 여기까지 왔으면 전부 성공이다.
        *self = next;
        Ok(Opened {
            step: target,
            kind,
            will: id,
        })
    }

    /// 실행형 Step 을 닫으며 **그 행동을 끝내고 판을 하나 올린다.**
    ///
    /// Will 의 `done` 은 행동을 수행했다는 뜻이지 가설이 성공했다는 뜻이 아니다
    /// (Will Model §6) — 실패를 관측하고 닫는 Verify 도 제 행동은 끝낸 것이다.
    pub fn close_action_step(&mut self, report: Report) -> Result<Closed, ActionError> {
        self.close_step_with(report, None, None, None, None)
    }

    /// 실행형 Step 을 닫으며 **지목한 약속을 미달성으로 끝낸다.**
    ///
    /// 닫기의 조건은 달성 닫기와 하나도 다르지 않다 — Report 문법·승인 계획·소유가 그대로
    /// 적용되고, 한 번의 교체로 Step·Report·종료 이력·Journey 판이 함께 바뀐다. 더해지는
    /// 것은 셋이다: 형식이 종료 결과를 기록하는가, 지목한 약속이 지금 걸린 그 약속인가,
    /// 그 자리가 Experiment 의 자리인가(Storage Transition Contract §4.4).
    ///
    /// Verify 는 이 문으로 닫히지 않는다 — [`Project::close_step_ending`] 이 세계와 함께 받는다.
    pub fn close_action_step_unachieved(&mut self, report: Report, will: WillRef) -> Result<Closed, ActionError> {
        self.close_step_with(report, None, None, None, Some(will))
    }

    /// 달성·미달성과 Verify 여부를 한 문으로 받는 닫기. `world` 는 열린 Verify 에서만 준다.
    pub fn close_step_ending(
        &mut self,
        report: Report,
        world: Option<ManifestAddress>,
        unachieved: Option<WillRef>,
    ) -> Result<Closed, ActionError> {
        self.close_step_with(report, world, None, None, unachieved)
    }

    /// **Verify 를 닫으며 관측한 세계를 확정한다.**
    ///
    /// 세계를 확정할 권한은 Verify 에만 있다(Artifact Model §5). 여기서 하는 일은 셋이다 —
    /// manifest 에 이름을 주고, 그 이름을 Verify 에 새기고, 나머지는 보통의 Close 와 똑같이
    /// 한 transaction 으로 묶는다.
    ///
    /// ```text
    /// 이미 아는 세계   기존 SnapshotRef 를 그대로 쓴다 — 새 이름을 만들지 않는다
    /// 처음 보는 세계   새 SnapshotRef 를 발급한다
    /// ```
    ///
    /// **Verify 에는 verdict 가 없다.** 파일이 바뀌었는지와 가설이 맞았는지는 다른 물음이고,
    /// 이 저층 도메인 API는 과거의 변화 없는 Verify도 표현한다. 새 사용자 쓰기는
    /// `ProjectSession`에서 실제 새/변경 증거 파일을 검사한 뒤 이 함수를 부른다.
    pub fn close_verify_step(
        &mut self,
        report: Report,
        world: ManifestAddress,
    ) -> Result<Closed, ActionError> {
        self.close_step_with(report, Some(world), None, None, None)
    }

    /// typed 시각 선언/기존 참조를 같은 도메인 close에 포함한다. 이미지 생성 등록은 아직 미노출.
    pub fn close_step_with_visuals(
        &mut self,
        report: Report,
        world: Option<ManifestAddress>,
        visuals: crate::visual_report::registry::ReportVisuals,
    ) -> Result<Closed, ActionError> {
        self.close_step_with(report, world, Some(visuals), None, None)
    }

    /// The same typed close, ending the named Will as unachieved when one is given.
    #[cfg_attr(not(feature = "visual-authoring"), allow(dead_code))]
    pub(crate) fn close_step_with_visuals_ending(
        &mut self,
        report: Report,
        world: Option<ManifestAddress>,
        visuals: crate::visual_report::registry::ReportVisuals,
        unachieved: Option<WillRef>,
        self_close: SelfClose<'_>,
    ) -> Result<Closed, ActionError> {
        self.close_step_with_inner(report, world, Some(visuals), None, unachieved, self_close)
    }

    pub(crate) fn close_verify_with_registry(
        &mut self, report: Report, world: ManifestAddress,
        registry: crate::visual_report::registry::VisualRegistry,
        unachieved: Option<WillRef>,
        self_close: SelfClose<'_>,
    ) -> Result<Closed, ActionError> {
        self.close_step_with_inner(report, Some(world), None, Some(registry), unachieved, self_close)
    }

    /// **미달성 표시가 지금 이 프로젝트에서 받아들여질 수 있는가** — 닫기 전에 묻는다.
    ///
    /// 세 가지를 차례로 본다. 어느 것이든 거절하면 아무것도 바뀌지 않는다.
    ///
    /// ```text
    /// ① 형식이 종료 결과를 기록하는가     4–7 이면 명시적 전환이 필요하다고 말하고 거절
    /// ② 지목한 약속이 이미 끝났는가       끝난 자리와 결과를 알려 주며 거절 (재전송)
    /// ③ 지목한 약속이 지금 걸린 약속인가   아니면 거절 — 그사이 열린 다른 자리를 닫지 않는다
    /// ```
    ///
    /// ②를 「닫을 자리가 없다」보다 먼저 묻는 까닭은, 응답을 잃고 같은 요청을 다시 보낸 쪽이
    /// 알아야 하는 것이 **그 종료가 이미 확정됐다**는 사실이기 때문이다.
    pub fn check_unachieved_request(&self, asked: WillRef) -> Result<(), ActionError> {
        if !self.end_history {
            return Err(ActionError::EndHistoryUnsupported { format: crate::store::format_of(self) });
        }
        if let Some(ended) = self.ended_will(asked) {
            return Err(ActionError::WillAlreadyEnded {
                will: asked,
                target: ended.will().target(),
                result: ended.result(),
            });
        }
        match self.active_will() {
            Some(active) if active.id() == asked => Ok(()),
            active => Err(ActionError::UnachievedWillMismatch {
                asked,
                active: active.map(|will| (will.id(), will.target())),
            }),
        }
    }

    /// 미달성 종료가 기록된 Experiment 에서 **같은 실험 안의 새 가설**을 여는가(계약 E8).
    ///
    /// 막는 것은 `analysis → hypothesis` 하나다. 문법이 요구하는 다음 자리(예: 미달성으로
    /// 닫힌 Hypothesis 뒤의 Verify)는 그대로 열린다 — 단계를 건너뛰지 않는다.
    fn retry_refused(&self, kind: NodeKind) -> Option<ActionError> {
        if kind != NodeKind::Hypothesis {
            return None;
        }
        let cycle = self.current_cycle();
        if cycle.kind() != CycleKind::Experiment || cycle.is_closed() {
            return None;
        }
        let here = cycle.steps().current().and_then(|id| cycle.steps().node(id))?;
        if here.kind != NodeKind::Analysis || !here.is_closed() {
            return None;
        }
        let ended = self.unachieved_in(cycle.id().to_ref())?;
        Some(ActionError::UnachievedExperimentNoRetry {
            cycle: cycle.id().to_ref(),
            will: ended.will().id(),
            step: ended.will().target(),
        })
    }

    // 안내와 실제 열기가 같은 종료 이력과 탐험 보고를 검사한다.
    fn check_step_history(&self, kind: NodeKind) -> Result<(), ActionError> {
        // 미달성 종료가 기록된 실험 안에서는 다시 시도하지 않는다(계약 E8).
        if let Some(refused) = self.retry_refused(kind) {
            return Err(refused);
        }

        // An Explore does not judge itself done while its last reading names a kind of real input
        // it has not seen and has a way to see: the next step is another Verify. Whether a kind
        // can be seen here at all is the model's judgment, written in cannot_be_seen. With an
        // empty folder an Explore listed the files, ran nothing and closed in twenty seconds, and
        // the kind the work was judged on was first measured fifty minutes later (2026-12-07).
        if kind == NodeKind::Outcome && self.current_cycle().kind() == CycleKind::Explore {
            let last = self.current_cycle().steps().nodes().iter().rev().find(|node| node.kind == NodeKind::Analysis).and_then(|node| node.report.as_ref());
            let left = last.and_then(|report| report.get("not_seen")).map(str::trim).unwrap_or("");
            let none = crate::approved_plan::said_none(left).is_some();
            if !left.is_empty() && !none {
                return Err(ActionError::Plan(crate::tr!("explore.err.not_seen", left = left)));
            }
            // A line that says "not seen" in input_kinds or by_answer is a kind left, whatever
            // not_seen says, unless cannot_be_seen gives a reason. One reading listed its unseen
            // kinds and still closed; another folded the pairs that answer yes and the pairs that
            // answer no into one line, and the work was judged on the answer it had not run
            // (2026-12-07).
            let said = |field: &str| last.and_then(|report| report.get(field)).map(str::trim).unwrap_or("");
            let unseen = missing_observations(said("input_kinds"), said("by_answer"), said("cannot_be_seen"));
            if !unseen.is_empty() {
                return Err(ActionError::Plan(crate::tr!("explore.err.not_seen", left = unseen.join("\n"))));
            }
        }

        Ok(())
    }

    /// 현재 Cycle 문법과 프로젝트 이력이 모두 허용하는 Step 종류.
    pub fn openable_here(&self) -> Vec<NodeKind> {
        self.current_cycle()
            .openable_here()
            .into_iter()
            .filter(|kind| self.check_step_history(*kind).is_ok())
            .collect()
    }

    /// Closes the open Step carrying a self update (formats 12–15). `check_world` answers whether a
    /// Knowledge source's path is in its Snapshot and whether its line range fits the file; the
    /// session reads the object store for it, a domain caller may accept every path.
    ///
    /// Everything else is the ordinary close: Report, Will end, Journey revision and the self pool's
    /// change are one transaction. A refusal changes nothing.
    #[cfg(feature = "self-model")]
    pub fn close_step_with_self(
        &mut self,
        report: Report,
        world: Option<ManifestAddress>,
        unachieved: Option<WillRef>,
        update: &crate::self_model::SelfUpdate,
        check_world: &crate::self_model::WorldCheck<'_>,
    ) -> Result<Closed, ActionError> {
        self.close_step_with_inner(report, world, None, None, unachieved, Some((update, check_world)))
    }

    fn close_step_with(
        &mut self,
        report: Report,
        world: Option<ManifestAddress>,
        visuals: Option<crate::visual_report::registry::ReportVisuals>,
        prepared: Option<crate::visual_report::registry::VisualRegistry>,
        unachieved: Option<WillRef>,
    ) -> Result<Closed, ActionError> {
        self.close_step_with_inner(report, world, visuals, prepared, unachieved, None)
    }

    fn close_step_with_inner(
        &mut self,
        report: Report,
        world: Option<ManifestAddress>,
        visuals: Option<crate::visual_report::registry::ReportVisuals>,
        prepared: Option<crate::visual_report::registry::VisualRegistry>,
        unachieved: Option<WillRef>,
        self_update: SelfClose<'_>,
    ) -> Result<Closed, ActionError> {
        #[cfg(not(feature = "self-model"))]
        let _ = self_update;
        // 지목 확인이 가장 먼저다 — 이미 끝난 약속의 재전송은 「닫을 자리가 없다」가 아니라
        // 그 종료 사실로 답한다.
        if let Some(asked) = unachieved {
            self.check_unachieved_request(asked)?;
        }
        self.no_pending_revisit()?;
        let mut next = self.clone();
        let owner = next.current_existence;

        let cycle = next.cycles().current();
        let Some(at) = cycle.step_now_open() else {
            return Err(ActionError::NothingOpen);
        };
        let node = cycle.steps().node(at).expect("방금 자리를 받아 왔다");
        let (kind, target) = (node.kind, cycle.step_ref(at));
        let (cycle_kind, cycle_ref) = (cycle.kind(), cycle.id().to_ref());
        // The Synthesis Report gets the approval fields it left out before anything reads it; a
        // plan-state refusal still comes after the tracking ones, as it always did.
        let completed = self.complete_plan_close(kind, report.clone());
        // 형식 10/11: 중단 표식이 있으면 닫지 않고(T12), 기준점 보관을 기다리는 동안에는 종료 Synthesis 승인으로 나아가지 않는다(O-3).
        #[cfg(feature = "tracking-policy")]
        {
            self.refuse_while_halted().map_err(ActionError::Tracking)?;
            self.refuse_closing_approval_while_waiting(kind, completed.as_ref().unwrap_or(&report)).map_err(ActionError::Tracking)?;
        }
        let report = completed.map_err(ActionError::Plan)?;
        let result = match unachieved {
            Some(_) => EndResult::Unachieved,
            None => EndResult::Achieved,
        };

        // ① 연 존재와 닫는 존재는 같아야 한다(Node Model §2).
        if node.existence != owner {
            return Err(ActionError::NotTheOwner {
                target,
                owner: node.existence,
                current: owner,
            });
        }

        // ②③④ 걸린 행동이 있고, 그것이 **이 자리의** 행동인가.
        let existence = next.existence(owner).expect("current_existence_ref 는 실재한다");
        let Some(active) = existence.active_will() else {
            return Err(ActionError::NoActiveWill { target });
        };
        if active.existence() != owner {
            return Err(ActionError::WillOfAnotherExistence {
                will: active.id(),
                owner: active.existence(),
                current: owner,
            });
        }
        if active.target() != target {
            return Err(ActionError::WillTargetsElsewhere {
                will: active.id(),
                target: active.target(),
                here: target,
            });
        }
        // E7: 미달성 종료는 Experiment 의 실행 약속에만 있다. Interview 의 응답 대기는 실패가
        // 아니므로 미달성으로 끝낼 경로가 없다 — 열린 채 남는다.
        if result == EndResult::Unachieved && cycle_kind != CycleKind::Experiment {
            return Err(ActionError::UnachievedOutsideExperiment {
                will: active.id(),
                target,
                kind: cycle_kind,
            });
        }
        // E8 의 닫는 쪽: 미달성 종료가 있는(또는 지금 생기는) Experiment 의 Outcome 은
        // `failure` · `close_cycle` 로만 닫힌다. Report 문법 판정 뒤에 본다 — 칸이 빠진
        // Report 는 문법의 말로 먼저 거절된다.
        let must_fail = match (kind, cycle_kind) {
            (NodeKind::Outcome, CycleKind::Experiment) => match result {
                EndResult::Unachieved => Some(active.id()),
                EndResult::Achieved => self.unachieved_in(cycle_ref).map(|ended| ended.will().id()),
            },
            _ => None,
        };
        let fails = fails_and_closes(&report);

        // ⑧ 판의 번호를 먼저 정한다 — Node 에 적을 값이라 Report 검증보다 앞선다.
        //    아직 아무것도 바꾸지 않았다.
        let number = existence.journey().next_revision();
        let journey = JourneyRef::new(owner, number);

        let visual_candidate = match prepared {
            Some(candidate) => Some(candidate),
            None => self.prepare_visual_close(
                crate::visual_report::registry::ReportOwner::Step(target), visuals,
            )?,
        };

        // ⑨ 세계에 이름을 준다 — **복제본 위에서.** 거절되면 이름도 나지 않는다.
        //    같은 세계면 이미 있는 이름을 그대로 돌려받는다(Artifact Model §13).
        let confirmed = match world {
            None => None,
            Some(address) => Some(next.artifacts.intern(address).map_err(ActionError::Registry)?),
        };

        // ⑤⑫ Report 를 재고 Node 를 닫는다. 거절되면 복제본째 버린다.
        next.cycles_mut()
            .current_mut()
            .close_step_into(report, journey, confirmed)?;
        if let Some(will) = must_fail.filter(|_| !fails) {
            return Err(ActionError::UnachievedExperimentMustFail { cycle: cycle_ref, will, step: target });
        }

        // ⑥⑦ 같은 객체를 종료 이력 끝으로 **옮긴다** — 베끼지 않고, 약속은 고치지 않는다.
        let existence = next.existence_mut(owner).expect("방금 읽은 존재다");
        let base = existence
            .current_revision()
            .expect("서 있는 판은 언제나 실재한다")
            .clone();
        let will = existence
            .journey_mut()
            .end_active_will(result)
            .expect("방금 걸려 있는 것을 봤다");

        // ⑨ 이전 머리들을 그대로 물려받고 Will 머리만 옮긴다.
        #[cfg_attr(not(feature = "self-model"), allow(unused_mut))]
        let mut revision = base.with_will_head(will);
        // Formats 12–15: the self pool changes in the same transaction, and the heads follow it.
        #[cfg(feature = "self-model")]
        {
            let empty = crate::self_model::SelfUpdate::default();
            let accept_all: &crate::self_model::WorldCheck<'_> = &|_, _, _, _| Ok(());
            let (update, check) = self_update.unwrap_or((&empty, accept_all));
            if next.records_self() {
                let (k, m, r) = next.apply_self(owner, target, number, update, check)?;
                revision = revision.with_self_heads(k, m, r);
            } else if self_update.is_some() {
                return Err(ActionError::SelfModel(
                    crate::self_model::SelfError::NotThisFormat { format: crate::store::format_of(self) }.to_string()));
            }
        }
        let existence = next.existence_mut(owner).expect("방금 읽은 존재다");
        let pushed = existence.journey_mut().push_revision(revision);
        debug_assert_eq!(pushed, number, "판 번호를 먼저 정한 값과 실제가 갈렸다");
        // ⑩ 그리고 그 판으로 옮겨 선다.
        existence.stand_at(journey);

        next.apply_visual_close(visual_candidate)?;
        *self = next;
        Ok(Closed {
            step: target,
            kind,
            will,
            journey,
            result,
        })
    }

    /// 컨테이너인 Cycle 을 닫는다 — **Will 도 판도 만들지 않는다.**
    ///
    /// Cycle 은 내부 Graph 를 담는 그릇이라 장기 Active Will 을 점유하지 않는다
    /// (Will Model §5). 그래서 닫힐 때 확정할 새 Journey 내용이 없고, 지금 서 있는 판을
    /// 그대로 provenance 로 적는다(Existence Model §4).
    pub fn close_cycle(&mut self, report: Report) -> Result<ClosedCycle, ActionError> {
        self.close_cycle_with_visuals(report, vec![])
    }

    pub fn close_cycle_with_visuals(
        &mut self,
        report: Report,
        uses: Vec<crate::visual_report::VisualUse>,
    ) -> Result<ClosedCycle, ActionError> {
        #[cfg(feature = "tracking-policy")]
        self.refuse_while_halted().map_err(ActionError::Tracking)?;
        let mut next = self.clone();
        let owner = next.current_existence;
        let cycle = next.cycles().current();
        let (id, kind) = (cycle.id().to_ref(), cycle.kind());

        if cycle.existence() != owner {
            return Err(ActionError::CycleNotOwned {
                cycle: id,
                owner: cycle.existence(),
                current: owner,
            });
        }
        // 안에 열린 자리가 있으면 닫지 않는다. `at_exit` 도 이것을 막지만, 여기서
        // 이유를 따로 말한다 — 사람이 할 일이 다르기 때문이다(그 자리를 먼저 닫아라).
        if let Some(at) = cycle.step_now_open() {
            return Err(ActionError::InnerStepStillOpen {
                cycle: id,
                step: cycle.step_ref(at),
            });
        }
        if let Some(active) = next.current_existence().active_will() {
            return Err(ActionError::WillStillActive {
                will: active.id(),
                target: active.target(),
            });
        }

        let journey = next.current_existence().current_journey();
        let visuals = if self.visual_state.is_some() || !uses.is_empty() {
            Some(crate::visual_report::registry::ReportVisuals::References(uses))
        } else {
            None
        };
        let visual_candidate = self.prepare_visual_close(
            crate::visual_report::registry::ReportOwner::Cycle(id), visuals,
        )?;
        // **어느 종류의 Cycle 이 거절했는지 함께 말한다.** 성공하면 `ClosedCycle` 이 kind 를
        // 알려 주는데 거절할 때만 잃을 이유가 없다 — 그리고 Interview 와 Experiment 는
        // 사람이 할 일이 다르다.
        // 다른 Chain 의 Cycle 을 되돌아갈 곳으로 적었다면 「이 Graph 에 없다」가 아니라 **그 사실**을
        // 말한다. 판정은 그대로다 — 현재 Chain 의 Graph 에 없는 대상은 어느 쪽이든 거절된다.
        let other_chain = |target: crate::CycleRef| self.chains().iter()
            .find(|chain| Some(chain.id()) != self.current_chain().map(|current| current.id()) && chain.owns(target))
            .map(|chain| chain.id());
        next.cycles_mut()
            .close_current(report, journey)
            .map_err(|err| match err {
                CycleCloseError::NextDirection(CycleTargetError::UnknownTarget(target)) => {
                    let source = match other_chain(target) {
                        Some(chain) => CycleTargetError::TargetInOtherChain { target, chain },
                        None => CycleTargetError::UnknownTarget(target),
                    };
                    ActionError::CycleDirection { kind, source }
                }
                CycleCloseError::NextDirection(source) => {
                    ActionError::CycleDirection { kind, source }
                }
                CycleCloseError::Cycle(source) => ActionError::CycleReport { kind, source },
                CycleCloseError::RevisitPending { from, target } => {
                    ActionError::RevisitPending { from, target }
                }
            })?;

        next.apply_visual_close(visual_candidate)?;
        *self = next;
        Ok(ClosedCycle {
            cycle: id,
            kind,
            journey,
        })
    }
}

/// The self update a close carries, where the build has one.
#[cfg(feature = "self-model")]
pub(crate) type SelfClose<'a> = Option<(&'a crate::self_model::SelfUpdate, &'a crate::self_model::WorldCheck<'a>)>;
#[cfg(not(feature = "self-model"))]
pub(crate) type SelfClose<'a> = Option<&'a ()>;

/// The Project graph answering the self pool's questions about Snapshots and Steps.
#[cfg(feature = "self-model")]
struct GraphLookup<'a> {
    project: &'a Project,
    check_world: &'a crate::self_model::WorldCheck<'a>,
}

#[cfg(feature = "self-model")]
impl GraphLookup<'_> {
    fn closed(&self, step: StepRef) -> Option<NodeKind> {
        let cycle = self.project.all_cycles().find(|cycle| cycle.id().to_ref() == step.cycle())?;
        let node = cycle.steps().nodes().iter().find(|node| cycle.step_ref(node.id) == step)?;
        (node.status == crate::NodeStatus::Closed && !matches!(node.kind, NodeKind::CycleEntry | NodeKind::CycleExit))
            .then_some(node.kind)
    }
}

#[cfg(feature = "self-model")]
impl crate::self_model::Lookup for GraphLookup<'_> {
    fn snapshot_exists(&self, snapshot: crate::SnapshotRef) -> bool {
        self.project.world_manifest(snapshot).is_some()
    }
    /// Runs after the Step is closed on the clone: a Verify's own Snapshot is already the world here.
    fn world_now(&self) -> crate::SnapshotRef {
        self.project.world_snapshot()
    }
    fn step_closed(&self, step: StepRef) -> bool {
        self.closed(step).is_some()
    }
    fn is_question(&self, step: StepRef) -> bool {
        self.closed(step) == Some(NodeKind::Question)
    }
    fn is_result(&self, step: StepRef) -> bool {
        matches!(self.closed(step), Some(NodeKind::Verify | NodeKind::Analysis | NodeKind::Outcome))
    }
    fn check_world(&self, snapshot: crate::SnapshotRef, path: &str, at: Option<crate::self_model::Lines>)
        -> Result<(), crate::self_model::SelfError> {
        let address = self.project.world_manifest(snapshot).ok_or(crate::self_model::SelfError::UnknownSnapshot(snapshot))?;
        (self.check_world)(snapshot, address, path, at)
    }
}

#[cfg(feature = "self-model")]
impl Project {
    /// Highest Knowledge, Memory and Relation numbers issued in this project, every Existence included.
    fn self_issued(&self) -> crate::self_model::Issued {
        let mut issued = crate::self_model::Issued::default();
        for existence in self.existences.values() {
            if let Some(record) = existence.journey().self_record() {
                let (k, m, r) = record.highest();
                issued.knowledge = issued.knowledge.max(k);
                issued.memory = issued.memory.max(m);
                issued.relation = issued.relation.max(r);
            }
        }
        issued
    }

    /// Applies the close's self update to the owner's pool, on this (already cloned) project.
    /// Runs after the Step is closed, so `this` and the closed Step read as closed.
    fn apply_self(
        &mut self,
        owner: ExistenceRef,
        here: StepRef,
        revision: u32,
        update: &crate::self_model::SelfUpdate,
        check_world: &crate::self_model::WorldCheck<'_>,
    ) -> Result<(Option<crate::KnowledgeRef>, Option<crate::MemoryRef>, Option<crate::RelationRef>), ActionError> {
        let mut issued = self.self_issued();
        let mut record = self.existence(owner).and_then(|x| x.journey().self_record()).cloned()
            .expect("a format 12–15 Journey keeps a self pool");
        {
            let lookup = GraphLookup { project: self, check_world };
            record.apply(update, here, revision, &mut issued, &lookup)
                .map_err(|err| ActionError::SelfModel(err.to_string()))?;
        }
        let heads = record.heads();
        self.existence_mut(owner).expect("the owner exists").journey_mut().set_self_record(Some(record));
        Ok(heads)
    }
}

/// 통합 transaction 이 거절한 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionError {
    Plan(String),
    /// The self update was refused (formats 12–15): the pool's rules, a source, or a format without a pool.
    SelfModel(String),
    /// 추적 정책 기록(형식 10/11)이 이 전이를 거절했다 — 보관 중단 표식, 보관 대기 중의 종료 Synthesis 승인.
    Tracking(String),
    Chain(crate::ChainError),
    Visual(String),
    /// 닫을 실행형 자리가 없다.
    NothingOpen,
    /// Snapshot registry 가 이름을 주지 못했다.
    Registry(RegistryError),
    /// 이미 걸린 행동이 있다 — 하려는 행동은 하나다.
    WillAlreadyActive { will: WillRef, target: StepRef },
    /// 열린 자리는 있는데 걸린 행동이 없다.
    NoActiveWill { target: StepRef },
    /// 걸린 행동이 다른 자리를 향한다.
    WillTargetsElsewhere {
        will: WillRef,
        target: StepRef,
        here: StepRef,
    },
    /// 걸린 행동의 주인이 지금 행동하는 존재가 아니다.
    WillOfAnotherExistence {
        will: WillRef,
        owner: ExistenceRef,
        current: ExistenceRef,
    },
    /// 이 자리를 연 존재가 지금 행동하는 존재가 아니다.
    NotTheOwner {
        target: StepRef,
        owner: ExistenceRef,
        current: ExistenceRef,
    },
    /// 이 Cycle 을 연 존재가 지금 행동하는 존재가 아니다.
    CycleNotOwned {
        cycle: CycleRef,
        owner: ExistenceRef,
        current: ExistenceRef,
    },
    /// Cycle 안에 아직 열린 자리가 있다.
    InnerStepStillOpen { cycle: CycleRef, step: StepRef },
    /// Cycle 을 닫으려는데 아직 걸린 행동이 있다.
    WillStillActive { will: WillRef, target: StepRef },
    /// 세계 쪽이 거절했다 — 문법·전이·Report.
    Cycle(CycleError),
    /// **Cycle 자체를 닫으려다** 거절됐다. 어느 종류의 Cycle 인지 함께 말한다.
    CycleReport {
        kind: CycleKind,
        source: CycleError,
    },
    /// 되돌아왔고 아직 새 Cycle 을 열지 않았다 — 그 자리에서는 Graph 를 바꿀 수 없다.
    RevisitPending { from: CycleRef, target: CycleRef },
    /// Cycle Report 가 적어 둔 **다음 방향**이 이 Cycle Graph 에서 성립하지 않는다.
    ///
    /// `CycleReport` 와 가르는 까닭은 판정한 계층이 다르기 때문이다 — 이것은 Cycle 하나가
    /// 아니라 Graph 가 거절한 것이고, 사람이 고칠 자리도 Report 의 다른 칸이다.
    CycleDirection {
        kind: CycleKind,
        source: CycleTargetError,
    },

    // ── 미달성 종료 (Storage Transition Contract §4) ──────────────────────
    /// 이 프로젝트의 저장 형식은 종료 결과를 기록하지 않는다 — 명시적 전환이 필요하다.
    EndHistoryUnsupported { format: u32 },
    /// 지목한 약속이 지금 걸린 약속이 아니다. `active` 는 지금 걸린 약속과 그 자리다.
    UnachievedWillMismatch {
        asked: WillRef,
        active: Option<(WillRef, StepRef)>,
    },
    /// 지목한 약속은 이미 끝났다 — 결과는 바뀌지 않는다.
    WillAlreadyEnded {
        will: WillRef,
        target: StepRef,
        result: EndResult,
    },
    /// 미달성 종료는 Experiment 의 자리에만 쓴다.
    UnachievedOutsideExperiment {
        will: WillRef,
        target: StepRef,
        kind: CycleKind,
    },
    /// 미달성 종료가 있는 Experiment 의 Outcome 이 `failure` · `close_cycle` 이 아니다.
    UnachievedExperimentMustFail {
        cycle: CycleRef,
        will: WillRef,
        step: StepRef,
    },
    /// 미달성 종료가 있는 Experiment 안에서 새 가설을 열려 했다.
    UnachievedExperimentNoRetry {
        cycle: CycleRef,
        will: WillRef,
        step: StepRef,
    },
}

/// Outcome Report 가 `failure` · `close_cycle` 인가 — E8 이 닫을 때와 읽을 때 함께 쓰는 판정.
fn fails_and_closes(report: &Report) -> bool {
    report.get(VERDICT) == Some(FAILURE) && report.get(NEXT_ACTION) == Some(CLOSE_CYCLE)
}

const VERDICT: &str = "verdict";
const FAILURE: &str = "failure";
const NEXT_ACTION: &str = "next_direction.action";
const CLOSE_CYCLE: &str = "close_cycle";

impl From<CycleError> for ActionError {
    fn from(err: CycleError) -> Self {
        ActionError::Cycle(err)
    }
}

impl std::fmt::Display for ActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActionError::Plan(reason) | ActionError::Tracking(reason) | ActionError::SelfModel(reason) => write!(f, "{reason}"),
            ActionError::Chain(reason) => write!(f, "{reason}"),
            ActionError::Visual(reason) => f.write_str(&crate::tr!("action.visual_failed", reason = reason)),
            ActionError::Registry(source) => write!(f, "{source}"),
            ActionError::NothingOpen => f.write_str(crate::locale::text("action.nothing_open")),
            ActionError::WillAlreadyActive { will, target } => f.write_str(&crate::tr!("action.will_active", will = will, target = target)),
            ActionError::NoActiveWill { target } => f.write_str(&crate::tr!("action.no_active_will", target = target)),
            ActionError::WillTargetsElsewhere { will, target, here } => f.write_str(&crate::tr!("action.will_elsewhere", will = will, target = target, here = here)),
            ActionError::WillOfAnotherExistence {
                will,
                owner,
                current,
            } => f.write_str(&crate::tr!("action.will_other_existence", will = will, owner = owner, current = current)),
            ActionError::NotTheOwner {
                target,
                owner,
                current,
            } => f.write_str(&crate::tr!("action.not_owner", target = target, owner = owner, current = current)),
            ActionError::CycleNotOwned {
                cycle,
                owner,
                current,
            } => f.write_str(&crate::tr!("action.cycle_not_owned", cycle = cycle, owner = owner, current = current)),
            ActionError::InnerStepStillOpen { cycle, step } => f.write_str(&crate::tr!("action.inner_step_open", cycle = cycle, step = step)),
            ActionError::WillStillActive { will, target } => f.write_str(&crate::tr!("action.will_still_active", will = will, target = target)),
            ActionError::Cycle(err) => write!(f, "{err}"),
            ActionError::CycleReport { source, .. } => write!(f, "{source}"),
            ActionError::CycleDirection { source, .. } => write!(f, "{source}"),
            ActionError::RevisitPending { from, target } => f.write_str(&crate::tr!("action.revisit_pending", from = from, target = target)),
            // A build that has the explicit transition names it — only for the formats it converts;
            // every other build and format keeps the notice that no conversion is available.
            ActionError::EndHistoryUnsupported { format } => match crate::store::transition_target(*format) {
                Some(target) => f.write_str(&crate::tr!("action.unachieved_needs_transition", format = format, target = target)),
                None => f.write_str(&crate::tr!("action.unachieved_needs_conversion", format = format)),
            },
            ActionError::UnachievedWillMismatch { asked, active: Some((will, target)) } => f.write_str(&crate::tr!("action.unachieved_mismatch", asked = asked, will = will, target = target)),
            ActionError::UnachievedWillMismatch { asked, active: None } => f.write_str(&crate::tr!("action.unachieved_no_active", asked = asked)),
            ActionError::WillAlreadyEnded { will, target, result } => f.write_str(&crate::tr!("action.will_already_ended", will = will, target = target, result = result)),
            ActionError::UnachievedOutsideExperiment { will, target, kind } => f.write_str(&crate::tr!("action.unachieved_not_experiment", will = will, target = target, kind = kind)),
            ActionError::UnachievedExperimentMustFail { cycle, will, step } => f.write_str(&crate::tr!("action.unachieved_must_fail", cycle = cycle, will = will, step = step)),
            ActionError::UnachievedExperimentNoRetry { cycle, will, step } => f.write_str(&crate::tr!("action.unachieved_no_retry", cycle = cycle, will = will, step = step)),
        }
    }
}

impl std::error::Error for ActionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ActionError::Cycle(err) | ActionError::CycleReport { source: err, .. } => Some(err),
            _ => None,
        }
    }
}

/// 두 축이 서로 맞물리지 않는 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectError {
    Chain(crate::ChainError),
    /// 지금 행동한다는 존재가 이 프로젝트에 없다.
    UnknownCurrentExistence(ExistenceRef),
    /// 서 있다는 판이 그 Journey 에 없다.
    UnknownCurrentJourney {
        existence: ExistenceRef,
        journey: crate::refs::JourneyRef,
    },
    /// 다른 Existence 의 판을 제 것이라 한다.
    JourneyOfAnotherExistence {
        existence: ExistenceRef,
        journey: crate::refs::JourneyRef,
    },
    /// 그 판이 가리키는 State 가 없다.
    UnknownExistenceState {
        existence: ExistenceRef,
        state: StateRef,
    },
    /// 열린 Cycle 의 주인이 지금 행동하는 존재가 아니다.
    OpenCycleOfAnotherExistence {
        cycle: CycleId,
        owner: ExistenceRef,
        current: ExistenceRef,
    },

    // ── Will ──────────────────────────────────────────────────────────────
    /// 발급기가 이미 쓰인 이름보다 뒤에 있다 — 다음 Will 이 남의 이름을 받게 된다.
    WillAllocatorTooSmall { next_will_id: u32, used: u32 },
    /// 같은 Will 이름이 두 번 실렸다.
    DuplicateWill(WillRef),
    /// Will 의 주인이 그 Journey 를 가진 존재가 아니다.
    WillOfAnotherExistence {
        will: WillRef,
        owner: ExistenceRef,
        journey: ExistenceRef,
    },
    /// Done 목록의 순서가 발급 순서와 어긋난다.
    DoneWillsOutOfOrder {
        existence: ExistenceRef,
        previous: WillRef,
        found: WillRef,
    },
    /// 하려는 행동이 둘 이상 걸려 있다.
    TwoActiveWills(Vec<WillRef>),
    /// 걸린 행동은 있는데 열린 실행형 자리가 없다.
    ActiveWillWithoutOpenStep { will: WillRef, target: StepRef },
    /// 열린 실행형 자리는 있는데 걸린 행동이 없다.
    OpenStepWithoutActiveWill(StepRef),
    /// 걸린 행동이 지금 열린 자리가 아닌 곳을 향한다.
    ActiveWillTargetsElsewhere {
        will: WillRef,
        target: StepRef,
        open: StepRef,
    },
    /// 지금 행동하지 않는 존재가 행동을 걸어 두고 있다.
    ActiveWillOfAnotherExistence {
        will: WillRef,
        current: ExistenceRef,
    },
    /// 판이 실재하지 않는 Done Will 을 머리로 가리킨다.
    UnknownWillHead {
        existence: ExistenceRef,
        revision: JourneyRef,
        head: WillRef,
    },
    /// 앞선 판이 나중의 Done Will 을 가리킨다 — 제 시점보다 뒤를 봤다.
    WillHeadWentBackwards {
        existence: ExistenceRef,
        revision: JourneyRef,
        head: WillRef,
    },
    /// 지금 서 있는 판의 머리가 마지막 Done Will 이 아니다.
    CurrentWillHeadIsNotTheLast {
        existence: ExistenceRef,
        head: Option<WillRef>,
        last: Option<WillRef>,
    },

    // ── Node provenance ───────────────────────────────────────────────────
    /// 닫힌 Cycle 에 닫은 판이 없다.
    ClosedCycleWithoutJourney(CycleRef),
    /// 아직 열린 Cycle 에 닫은 판이 적혀 있다.
    JourneyOnOpenCycle(CycleRef),
    /// provenance 가 다른 존재의 판을 가리킨다.
    ProvenanceOfAnotherExistence {
        journey: JourneyRef,
        owner: ExistenceRef,
    },
    /// provenance 가 실재하지 않는 판을 가리킨다.
    UnknownProvenanceJourney(JourneyRef),
    /// 닫힌 자리의 판이 그 자리의 Done Will 을 확정한 판이 아니다.
    JourneyDoesNotHoldItsWill {
        step: StepRef,
        journey: JourneyRef,
        head: Option<WillRef>,
        expected: Option<WillRef>,
    },

    // ── 종료 이력 (형식 8 이상) ───────────────────────────────────────────
    /// 종료 결과를 기록하지 않는 형식에 미달성 기록이 있다.
    UnachievedWithoutEndHistory(WillRef),
    /// 종료 이력 형식인데 Chain 이 없다.
    EndHistoryWithoutChain,
    /// 종료 기록의 대상 자리가 없다.
    EndedWillWithoutStep { will: WillRef, target: StepRef },
    /// 종료 기록의 대상 자리가 아직 열려 있다.
    EndedWillOnOpenStep { will: WillRef, target: StepRef },
    /// 한 자리를 대상으로 한 종료 기록이 둘이다.
    TwoEndedWillsForOneStep {
        step: StepRef,
        first: WillRef,
        second: WillRef,
    },
    /// 미달성 종료가 Experiment 가 아닌 Cycle 의 자리를 향한다.
    UnachievedOutsideExperiment {
        will: WillRef,
        target: StepRef,
        kind: CycleKind,
    },
    /// 미달성 종료 뒤에 같은 실험 안에서 다시 시도한 자리가 있다.
    UnachievedExperimentRetried {
        cycle: CycleRef,
        will: WillRef,
        step: StepRef,
    },
    /// 미달성 종료가 있는 실험의 Outcome 또는 Cycle 판정이 실패가 아니다.
    UnachievedExperimentNotFailed {
        cycle: CycleRef,
        will: WillRef,
        at: String,
    },

    // ── Artifact 세계 ─────────────────────────────────────────────────────
    /// 구조가 가리키는 Snapshot 이 registry 에 없다.
    UnknownSnapshot { at: WorldPlace, world: SnapshotRef },
    /// 아직 열린 Cycle 이 Exit 세계를 지니고 있다.
    ExitOnOpenCycle { cycle: CycleRef, world: SnapshotRef },
    /// 닫힌 Cycle 에 Exit 세계가 없다.
    ClosedCycleWithoutExit(CycleRef),
    /// 자식의 Entry 가 부모의 Exit 이 아니다.
    EntryDoesNotFollowParent {
        cycle: CycleRef,
        parent: CycleRef,
        entry: SnapshotRef,
        parent_exit: Option<SnapshotRef>,
    },
    /// 닫힌 Verify 에 확정한 세계가 없다.
    ClosedVerifyWithoutSnapshot(StepRef),
    /// 아직 열린 Verify 가 세계를 지니고 있다.
    SnapshotOnOpenVerify { step: StepRef, world: SnapshotRef },
    /// Verify 가 아닌 자리가 세계를 지니고 있다.
    SnapshotOnNonVerify {
        step: StepRef,
        kind: NodeKind,
        world: SnapshotRef,
    },
}

/// 구조적 SnapshotRef 가 적혀 있던 자리 — 거절할 때 **어디인지** 말하기 위해.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldPlace {
    CycleEntry(CycleRef),
    CycleExit(CycleRef),
    Verify(StepRef),
}

impl std::fmt::Display for WorldPlace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorldPlace::CycleEntry(cycle) => write!(f, "{cycle} 의 entry_snapshot_ref"),
            WorldPlace::CycleExit(cycle) => write!(f, "{cycle} 의 exit_snapshot_ref"),
            WorldPlace::Verify(step) => write!(f, "{step} 의 snapshot_ref"),
        }
    }
}

/// 없는 것도 사람이 읽는 꼴로.
fn or_none(will: Option<WillRef>) -> String {
    match will {
        Some(will) => will.to_string(),
        None => "없음".to_string(),
    }
}

impl std::fmt::Display for ProjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectError::Chain(error) => write!(f, "{error}"),
            ProjectError::UnknownCurrentExistence(id) => {
                write!(f, "{id} 은(는) 이 프로젝트에 없다 — 지금 누가 행동하는지 알 수 없다")
            }
            ProjectError::UnknownCurrentJourney { existence, journey } => write!(
                f,
                "{existence} 이(가) {journey} 에 서 있다는데 그 판이 없다"
            ),
            ProjectError::JourneyOfAnotherExistence { existence, journey } => write!(
                f,
                "{existence} 이(가) {journey} 를 제 판이라 한다 — Journey 는 제 존재의 것이다"
            ),
            ProjectError::UnknownExistenceState { existence, state } => write!(
                f,
                "{existence} 의 판이 {state} 를 가리키는데 그런 State 가 없다 — \
                 Existence 가 있는데 State 가 없는 상태는 없다"
            ),
            ProjectError::OpenCycleOfAnotherExistence {
                cycle,
                owner,
                current,
            } => write!(
                f,
                "{cycle} 이(가) 열려 있는데 그 주인은 {owner} 이고 지금 행동하는 것은 \
                 {current} 다 — 열린 Node 가 있는 동안 존재를 바꾸지 않는다"
            ),

            ProjectError::WillAllocatorTooSmall { next_will_id, used } => write!(
                f,
                "next_will_id 가 {next_will_id} 인데 W{used} 가 이미 쓰였다 — \
                 다음 Will 이 남의 이름을 받게 된다"
            ),
            ProjectError::DuplicateWill(will) => write!(
                f,
                "{will} 이(가) 두 번 실렸다 — Will 이름은 프로젝트 전체에서 유일하다"
            ),
            ProjectError::WillOfAnotherExistence {
                will,
                owner,
                journey,
            } => write!(
                f,
                "{will} 의 주인은 {owner} 인데 {journey} 의 Journey 에 실려 있다 — \
                 Will 은 제 존재의 Journey 에 산다"
            ),
            ProjectError::DoneWillsOutOfOrder {
                existence,
                previous,
                found,
            } => write!(
                f,
                "{existence} 의 done_wills 에서 {previous} 다음에 {found} 이(가) 온다 — \
                 한 존재는 한 번에 하나씩 걸고 끝내므로 끝낸 순서는 발급 순서다"
            ),
            ProjectError::TwoActiveWills(wills) => write!(
                f,
                "하려는 행동이 둘 이상 걸려 있다 ({}) — 현재 Will 은 하나다",
                wills
                    .iter()
                    .map(WillRef::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            ProjectError::ActiveWillWithoutOpenStep { will, target } => write!(
                f,
                "{will} 이(가) {target} 에 걸려 있는데 그 자리가 열려 있지 않다 — \
                 실행형 Node 와 Active Will 은 함께 열리고 함께 끝난다"
            ),
            ProjectError::OpenStepWithoutActiveWill(step) => write!(
                f,
                "{step} 이(가) 열려 있는데 걸린 행동이 없다 — 무엇을 하려고 연 자리인지 \
                 파일이 말하지 못한다"
            ),
            ProjectError::ActiveWillTargetsElsewhere { will, target, open } => write!(
                f,
                "{will} 은(는) {target} 을(를) 향하는데 지금 열려 있는 자리는 {open} 다 — \
                 Current Will 은 가장 깊은 실행형 Open Node 하나에 대응한다"
            ),
            ProjectError::ActiveWillOfAnotherExistence { will, current } => write!(
                f,
                "{will} 이(가) 걸려 있는데 그 주인은 지금 행동하는 {current} 가 아니다 — \
                 열린 Node 가 있는 동안 존재를 바꾸지 않는다"
            ),
            ProjectError::UnknownWillHead {
                existence,
                revision,
                head,
            } => write!(
                f,
                "{existence} 의 {revision} 이(가) {head} 를 머리로 가리키는데 그런 \
                 Done Will 이 없다"
            ),
            ProjectError::WillHeadWentBackwards {
                existence,
                revision,
                head,
            } => write!(
                f,
                "{existence} 의 {revision} 이(가) {head} 를 가리키는데 그것은 뒤 판이 \
                 가리키는 것보다 나중에 끝난 행동이다 — 판은 제 시점보다 뒤를 보지 않는다"
            ),
            ProjectError::CurrentWillHeadIsNotTheLast {
                existence,
                head,
                last,
            } => write!(
                f,
                "{existence} 이(가) 서 있는 판의 머리는 {} 인데 마지막으로 끝낸 행동은 \
                 {} 다",
                or_none(*head),
                or_none(*last)
            ),

            ProjectError::ClosedCycleWithoutJourney(cycle) => write!(
                f,
                "{cycle} 이(가) 닫혔다는데 어느 판에서 닫았는지가 없다"
            ),
            ProjectError::JourneyOnOpenCycle(cycle) => write!(
                f,
                "{cycle} 이(가) 아직 열려 있는데 닫은 판이 적혀 있다"
            ),
            ProjectError::ProvenanceOfAnotherExistence { journey, owner } => write!(
                f,
                "{owner} 이(가) 연 Node 가 {journey} 에서 닫혔다고 적혀 있다 — \
                 닫은 판은 그 Node 를 연 존재의 판이다"
            ),
            ProjectError::UnknownProvenanceJourney(journey) => {
                write!(f, "{journey} 라는 판이 없다")
            }
            ProjectError::JourneyDoesNotHoldItsWill {
                step,
                journey,
                head,
                expected,
            } => write!(
                f,
                "{step} 이(가) {journey} 에서 닫혔다는데 그 판의 머리는 {} 이고 이 자리의 \
                 행동은 {} 다 — 실행형 Close 는 방금 끝낸 행동을 그 판의 머리로 둔다",
                or_none(*head),
                or_none(*expected)
            ),

            ProjectError::UnachievedWithoutEndHistory(will) => write!(
                f,
                "{will} 이(가) 미달성으로 적혀 있는데 이 저장 형식은 종료 결과를 기록하지 않는다"
            ),
            ProjectError::EndHistoryWithoutChain => write!(
                f,
                "종료 이력 형식인데 Chain 이 없다 — 종료 이력은 Chain 형식에만 있다"
            ),
            ProjectError::EndedWillWithoutStep { will, target } => write!(
                f,
                "종료 기록 {will} 의 대상 {target} 이(가) 없다 — 종료 기록은 닫힌 자리 하나를 가리킨다"
            ),
            ProjectError::EndedWillOnOpenStep { will, target } => write!(
                f,
                "종료 기록 {will} 의 대상 {target} 이(가) 아직 열려 있다 — 약속은 그 자리가 닫히면서 끝난다"
            ),
            ProjectError::TwoEndedWillsForOneStep { step, first, second } => write!(
                f,
                "{step} 을(를) 대상으로 한 종료 기록이 둘이다 ({first}, {second}) — 한 자리의 약속은 한 번 끝난다"
            ),
            ProjectError::UnachievedOutsideExperiment { will, target, kind } => write!(
                f,
                "{will} 이(가) {target} 에서 미달성으로 끝났다는데 그 Cycle 은 {kind} 다 — \
                 미달성 종료는 Experiment 의 자리에만 있다"
            ),
            ProjectError::UnachievedExperimentRetried { cycle, will, step } => write!(
                f,
                "{cycle} 에는 미달성 종료({will})가 있는데 그 뒤에 {step} 이(가) 같은 실험 안의 \
                 새 시도로 열렸다 — 미달성 종료가 있는 실험은 그 안에서 다시 시도하지 않는다"
            ),
            ProjectError::UnachievedExperimentNotFailed { cycle, will, at } => write!(
                f,
                "{cycle} 에는 미달성 종료({will})가 있는데 {at} 의 판정이 failure · close_cycle 이 \
                 아니다 — 미달성 종료가 있는 실험은 실패로만 닫힌다"
            ),

            ProjectError::UnknownSnapshot { at, world } => write!(
                f,
                "{at} 이(가) {world} 를 가리키는데 그 이름이 registry 에 없다 — \
                 이름 순서나 지금 위치로 추측해 고치지 않는다"
            ),
            ProjectError::ExitOnOpenCycle { cycle, world } => write!(
                f,
                "{cycle} 이(가) 아직 열려 있는데 {world} 를 확정했다고 적혀 있다 — \
                 Exit 은 닫히면서 정해진다"
            ),
            ProjectError::ClosedCycleWithoutExit(cycle) => write!(
                f,
                "{cycle} 이(가) 닫혔다는데 확정한 Artifact 세계가 없다"
            ),
            ProjectError::EntryDoesNotFollowParent {
                cycle,
                parent,
                entry,
                parent_exit,
            } => write!(
                f,
                "{cycle} 의 Entry 가 {entry} 인데 부모 {parent} 이(가) 떠난 세계는 {} 다 — \
                 자식이 출발하는 세계는 부모가 도착한 세계 하나뿐이다",
                match parent_exit {
                    Some(world) => world.to_string(),
                    None => "없음".to_string(),
                }
            ),
            ProjectError::ClosedVerifyWithoutSnapshot(step) => write!(
                f,
                "{step} 은(는) 닫힌 verify 인데 확정한 세계가 없다 — \
                 세계를 확정하지 않은 Verify 는 닫힌 것이 아니다"
            ),
            ProjectError::SnapshotOnOpenVerify { step, world } => write!(
                f,
                "{step} 이(가) 아직 열려 있는데 {world} 를 확정했다고 적혀 있다"
            ),
            ProjectError::SnapshotOnNonVerify { step, kind, world } => write!(
                f,
                "{step} 은(는) {kind} 인데 {world} 를 확정했다고 적혀 있다 — \
                 Artifact 세계를 확정하는 것은 verify 뿐이다"
            ),
        }
    }
}

impl std::error::Error for ProjectError {}

#[cfg(test)]
#[test]
fn observation_exceptions_are_local_to_the_named_kind() {
    let unseen = "A — not seen; B — not seen";
    assert_eq!(missing_observations(unseen, "", "A — no input"), ["B — not seen"]);
    assert!(missing_observations(unseen, "", "- A — no input\n- B — hidden").is_empty());
    assert_eq!(missing_observations("", "- A — not seen", "AA — hidden"), ["A — not seen"]);
    assert_eq!(missing_observations("A — not seen", "", "A — none"), ["A — not seen"]);
    assert!(missing_observations("A — seen in file; this phrase was not seen previously", "", "none").is_empty());
}

// Only the explicit status in the report grammar is a gate. A named
// exception cannot cover another kind, even when the labels share a prefix.
fn missing_observations<'a>(inputs: &'a str, answers: &'a str, exceptions: &str) -> Vec<&'a str> {
    fn entries(text: &str) -> impl Iterator<Item = &str> {
        text.split(['\n', ';']).map(str::trim).map(|line| {
            line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")).unwrap_or(line).trim()
        })
    }
    let reasons = entries(exceptions).filter_map(|line| line.split_once(" — "))
        .filter(|(_, why)| !why.trim().is_empty() && crate::approved_plan::said_none(why).is_none())
        .map(|(label, _)| label.trim()).collect::<std::collections::BTreeSet<_>>();
    entries(inputs).chain(entries(answers)).filter(|line| {
        let (label, status) = line.rsplit_once(" — ").unwrap_or(("", *line));
        let status = status.trim();
        let pending = status.eq_ignore_ascii_case("not seen") || status.to_ascii_lowercase().starts_with("not seen:");
        pending && (label.is_empty() || !reasons.contains(label.trim()))
    }).collect()
}
