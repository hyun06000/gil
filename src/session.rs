//! 프로젝트 트랜잭션 — **한 GIL 명령이 프로젝트를 쥐고 있는 동안.**
//!
//! ```text
//! 프로젝트 루트와 .gil 자리를 정한다
//! → 잠금을 잡는다                    ← 여기서 실패하면 아무것도 읽지 않았다
//! → state.yaml 을 읽고 복원·검증한다
//! → 명령을 수행한다
//! → state.yaml 을 저장한다
//! → 값이 떨어지며 잠금이 풀린다
//! ```
//!
//! **읽은 뒤에 잠그지 않는다.** 읽고 나서 잠그면 그 사이에 다른 명령이 끝나 버려, 이미
//! 낡은 상태를 손에 쥔 채 잠금을 얻는다. 그것은 잠금이 없는 것과 같다.
//!
//! # 왜 이 타입이 공개인가
//!
//! 잠금 guard 자체([`ProjectLock`])는 내보내지 않는다. 밖으로 나가는 것은 **잠금을 이미
//! 쥔 트랜잭션** 하나다 — 그래야 「잠그는 것을 잊는다」는 상태가 타입에 존재하지 않는다.
//! 이 값을 손에 넣었다는 것이 곧 잠갔다는 뜻이고, 이 값이 떨어졌다는 것이 곧 풀렸다는
//! 뜻이다.
//!
//! # 이 보장이 미치지 않는 곳
//!
//! [`load`](crate::load)·[`save`](crate::save) 는 여전히 잠금 없이 부를 수 있는 저층
//! 함수다. 라이브러리를 직접 쓰는 코드가 그 길로 가면 이 직렬화는 적용되지 않는다.
//! CLI 는 전부 이 트랜잭션을 지나므로 **GIL 명령끼리는** 보장된다(Artifact Model §10.6).

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::artifact::{self, Manifest, ObjectStore};
use crate::cycle::CycleKind;
use crate::cycles::{CycleId, CycleRevisit, CycleRevisitError, CyclesError, OpenAfterRevisitError};
use crate::lock::{LOCK_FILE, LockError, ProjectLock};
use crate::node::NodeKind;
use crate::project::{ActionError, Closed, ClosedCycle, Opened, Project};
use crate::refs::{SnapshotRef, WillRef};
use crate::report::Report;
use crate::restore::{self, RestoreFailure, Restored};
use crate::rules::RuleSet;
use crate::store::{self, LEGACY_WALK_PATH, StoreError};
use crate::will::ActionContract;

/// The self update a session close carries, where the build has one.
#[cfg(feature = "self-model")]
pub(crate) type SessionSelf<'a> = Option<&'a crate::self_model::SelfUpdate>;
#[cfg(not(feature = "self-model"))]
pub(crate) type SessionSelf<'a> = Option<&'a ()>;

mod evidence;
// Implementation order 1b: the explicit 6 → 8 / 7 → 9 transition (development profile only).
#[cfg(feature = "will-end-history")]
pub(crate) mod format_transition;
#[cfg(feature = "product-safety")]
mod revisit_recovery;
// Read-only: a closed Verify's declared evidence from its own Snapshot (exploration profile).
#[cfg(feature = "exploration-flow")]
mod stored_evidence;
#[cfg(feature = "exploration-flow")]
pub(crate) use stored_evidence::{DeclaredEvidence, EvidenceChunk, EvidenceIndex, StoredEvidenceError};

#[cfg(feature = "visual-authoring")]
#[path = "visual_start.rs"]
mod visual_start;

/// `.gil/` 안에서 **초기화를 막지 않는** 이름들.
///
/// 이전에 중단된 `gil start` 나 미참조 객체가 남긴 내부 흔적이다. 이것들만 있는 `.gil` 은
/// 「아직 아무 논리 상태도 없는 자리」이므로 다시 시도할 수 있다.
#[cfg(not(all(feature = "tracking-policy", unix)))]
const INTERNAL_ONLY: &[&str] = &[LOCK_FILE, "artifacts", "restore"];
/// `start/` 는 정식 시작 전의 **시작 준비 기록**이다(구현 순서 4번). 이 빌드만 그것을 알아보고 같은 준비를
/// 이어 간다 — 잔해로 지우거나 초기화하지 않는다. 이 이름을 모르는 빌드는 기존대로 `NotEmpty` 로 거절한다.
#[cfg(all(feature = "tracking-policy", unix))]
const INTERNAL_ONLY: &[&str] = &[LOCK_FILE, "artifacts", "restore", crate::start_prep::PREP_DIR];

/// 정식 시작 전 준비·확정이 쥐는 잠금과 자리 — 구현 순서 4번. `.gil/` 의 잠금을 쥔 채로만 존재한다.
#[cfg(all(feature = "tracking-policy", unix))]
pub(crate) struct StartGate {
    lock: ProjectLock,
    pub(crate) store: ObjectStore,
    pub(crate) root: PathBuf,
    pub(crate) gil: PathBuf,
    pub(crate) state_path: PathBuf,
}

#[cfg(all(feature = "tracking-policy", unix))]
impl StartGate {
    /// 잠근 **뒤에** 상태 파일이 있는지 본다. 있으면 이미 정식 시작이 확정됐다.
    pub(crate) fn started(&self) -> bool {
        self.state_path.exists()
    }

    /// 기존 시작과 같은 「처음부터 시작해도 되는가」 — 상태 파일·옛 형식·모르는 항목을 거절한다.
    pub(crate) fn initializable(&self) -> Result<(), SessionError> {
        initializable(&self.gil, &self.state_path)?;
        check_object_store(&self.store)
    }

    /// 잠금을 쥔 채로 이 프로젝트를 정식으로 세운다 — 저장은 [`ProjectSession::commit`] 이 한 번 한다.
    pub(crate) fn into_session(self, project: Project) -> ProjectSession {
        ProjectSession { project, project_root: self.root, state_path: self.state_path, _lock: self.lock }
    }

    pub(crate) fn lock(&self) -> &ProjectLock {
        &self.lock
    }
}

#[cfg(all(feature = "tracking-policy", unix))]
impl ProjectSession {
    /// 시작 준비·확정의 입구. `create` 이면 `.gil/` 을 만들며 잠근다(`gil start` 와 같은 bootstrap), 아니면 있는
    /// `.gil/` 만 잠근다. 잠근 뒤 중단된 복원 흔적을 기존 규칙대로 처리하고 미완 임시 객체를 거둔다.
    pub(crate) fn start_gate(project_root: &Path, create: bool) -> Result<StartGate, SessionError> {
        Self::start_gate_with(project_root, create, |_| Ok(()))
    }

    /// [`start_gate`](Self::start_gate) with one more question, asked **under the lock and before recovery or
    /// reaping touches anything**: may this caller work in this `.gil` at all? `admit` only reads; when it
    /// refuses, the lock is released and nothing in the folder was recovered, reaped or written.
    pub(crate) fn start_gate_with(
        project_root: &Path, create: bool, admit: impl FnOnce(&Path) -> Result<(), SessionError>,
    ) -> Result<StartGate, SessionError> {
        let root = project_root.to_path_buf();
        let gil = root.join(crate::artifact::GIL_DIR);
        let state_path = root.join(crate::STATE_PATH);
        let lock = if create { ProjectLock::bootstrap(&gil) } else { ProjectLock::acquire(&gil) }
            .map_err(SessionError::from)?;
        admit(&gil)?;
        let store = ObjectStore::at(&gil);
        restore::recover(&root, &gil).map_err(SessionError::Restore)?;
        reap_tmp(&store)?;
        Ok(StartGate { lock, store, root, gil, state_path })
    }
}

/// 한 GIL 명령이 이 프로젝트를 쥐고 있는 동안 사는 값.
pub struct ProjectSession {
    project: Project,
    /// The user's working tree. This is deliberately independent from `state_path`: product
    /// surfaces may keep private GIL records outside a synchronized working folder.
    project_root: PathBuf,
    state_path: PathBuf,
    /// **맨 뒤에 선언한다.** Rust 는 필드를 선언 차례로 떨어뜨리므로, 잠금이 마지막에
    /// 풀린다. 위의 것들이 떨어질 때까지 프로젝트는 여전히 잠겨 있다.
    _lock: ProjectLock,
}

impl ProjectSession {
    /// Narrow metadata adapter: acquire and validate as read-only (no recovery/reaping),
    /// then retain that same lock for the explicitly requested plan mutation.
    #[cfg(feature = "approved-plan")]
    pub(crate) fn open_plan_editor(root: &Path, state: &Path) -> Result<Self, SessionError> {
        Ok(Self::open_read_only_at(RuleSet::builtin().expect("embedded grammar"), root, state)?.0)
    }

    /// 이미 있는 프로젝트를 연다 — **잠근 다음에 읽는다.**
    ///
    /// `state_path` 는 `<루트>/.gil/state.yaml` 이다. 그 자리를 찾는 일은 부르는 쪽의
    /// 몫이다 — 어디서부터 거슬러 올라 찾을지는 표면마다 다르다.
    pub fn open(rules: RuleSet, state_path: impl AsRef<Path>) -> Result<Self, SessionError> {
        let state_path = state_path.as_ref().to_path_buf();
        let gil = gil_dir(&state_path)?;
        let project_root = project_root(&gil)?;
        Self::open_at(rules, project_root, state_path)
    }

    /// Open records stored separately from the user's working tree.
    pub(crate) fn open_at(
        rules: RuleSet,
        project_root: impl AsRef<Path>,
        state_path: impl AsRef<Path>,
    ) -> Result<Self, SessionError> {
        let project_root = project_root.as_ref().to_path_buf();
        let state_path = state_path.as_ref().to_path_buf();
        let gil = gil_dir(&state_path)?;

        // Windows image Projects: the storage ACL is verified **before** the lock file may be
        // created and before any recovery or reaping (contract §4 W4 5).
        let declared = private_storage_before_lock(&gil, &state_path)?;
        let lock = ProjectLock::acquire(&gil).map_err(SessionError::from)?;
        private_storage_after_lock(&gil, &state_path, declared)?;

        preflight_state(&state_path)?;

        // **잠금 → 복구 → 잔해 회수 → state 읽기.** 순서가 전부다.
        //
        // 미완의 복원이 남긴 파일 위에서 상태를 읽으면, 그 상태는 **아무도 확정한 적 없는
        // 세계**를 설명하게 된다. 그래서 파일을 먼저 제자리로 돌린 뒤에 읽는다.
        // 복구가 실패하면 원래 명령을 실행하지 않는다.
        restore::recover(&project_root, &gil).map_err(SessionError::Restore)?;
        reap_tmp(&ObjectStore::at(&gil))?;

        let project = store::load_within(&lock, rules, &state_path).map_err(SessionError::Store)?;
        private_visual_storage(&gil, &project)?;

        #[cfg_attr(not(all(feature = "tracking-policy", unix)), allow(unused_mut))]
        let mut session = ProjectSession {
            project,
            project_root,
            state_path,
            _lock: lock,
        };
        // Monitor 가 보낸 즉시 보관 중단 요청을 받았지만 아직 적용하지 못했으면, 잠금을 쥔 지금 표식으로 적용한다 — 그 뒤 이 명령의
        // 전이는 표식이 거절한다. 적용을 확인하지 못하면 이 명령을 실행하지 않는다(읽기 전용 열기는 이 길을 지나지 않는다).
        #[cfg(all(feature = "tracking-policy", unix))]
        crate::scope_change::absorb_halt_request(&mut session)
            .map_err(|said| SessionError::Action(ActionError::Tracking(said)))?;
        Ok(session)
    }

    /// 이미 있는 프로젝트를 **읽기만 하려고** 연다.
    ///
    /// # [`open`](Self::open) 과 무엇이 다른가
    ///
    /// ```text
    ///                       open        open_read_only
    ///   잠근다               ○           ○   ← 읽는 동안 남이 바꾸지 못하게
    ///   미완의 복원을 되돌린다  ○           ×   ← 있으면 그 사실을 거절로 말한다
    ///   tmp 잔해를 치운다      ○           ×   ← 그냥 둔다. 참조되지 않는 것들이다
    ///   state 를 읽고 검증한다  ○           ○
    ///   저장한다              commit 으로   **불가능**
    /// ```
    ///
    /// 복구와 잔해 회수는 **파일을 옮기고 지우는 일**이다. 관찰하는 표면이 그것을 하면,
    /// 「보기만 했는데 프로젝트가 달라졌다」가 된다. 그래서 여기서는 하지 않고, 복구가
    /// 필요한 상태를 만나면 [`SessionError::NeedsRecovery`] 로 돌려준다.
    ///
    /// 돌려주는 [`ReadOnlySession`] 에는 `commit` 도 `project_mut` 도 없다 — **타입이
    /// 쓰기를 막는다.** 규율로 지키면 언젠가 한 줄이 새어 나간다.
    pub fn open_read_only(
        rules: RuleSet,
        state_path: impl AsRef<Path>,
    ) -> Result<ReadOnlySession, SessionError> {
        let state_path = state_path.as_ref().to_path_buf();
        let gil = gil_dir(&state_path)?;
        let project_root = project_root(&gil)?;
        Self::open_read_only_at(rules, project_root, state_path)
    }

    /// Read records stored separately from the user's working tree.
    pub(crate) fn open_read_only_at(
        rules: RuleSet,
        project_root: impl AsRef<Path>,
        state_path: impl AsRef<Path>,
    ) -> Result<ReadOnlySession, SessionError> {
        let project_root = project_root.as_ref().to_path_buf();
        let state_path = state_path.as_ref().to_path_buf();
        let gil = gil_dir(&state_path)?;

        // 잠금은 여기서도 먼저다. 읽는 도중에 남이 상태를 갈아 끼우면, 읽어 낸 것은
        // 아무 시점의 사실도 아니게 된다. (Windows 이미지 Project: 그 전에 ACL 을 읽기만으로 검증.)
        let declared = private_storage_before_lock(&gil, &state_path)?;
        let lock = ProjectLock::acquire(&gil).map_err(SessionError::from)?;
        private_storage_after_lock(&gil, &state_path, declared)?;

        preflight_state(&state_path)?;

        // **되돌리지 않는다. 있다는 사실만 말한다.**
        if let Some(found) =
            restore::left_behind(&gil).map_err(SessionError::Restore)?
        {
            return Err(SessionError::NeedsRecovery {
                path: project_root.display().to_string(),
                found,
            });
        }
        // tmp 잔해는 **치우지 않는다.** 아무도 참조하지 않는 것들이라 읽기를 해치지 않고,
        // 지우는 것은 쓰기다.

        let project = store::load_within(&lock, rules, &state_path).map_err(SessionError::Store)?;
        private_visual_storage(&gil, &project)?;

        Ok(ReadOnlySession(ProjectSession {
            project,
            project_root,
            state_path,
            _lock: lock,
        }))
    }

    /// 새 프로젝트를 세운다 — **잠근 다음에 무엇이 이미 있는지 본다.**
    ///
    /// 잠그기 전에 보면 두 `gil start` 가 나란히 「비어 있다」를 읽고 각자 다른 최초 상태를
    /// 세운다. 그래서 순서가 뒤집히면 안 된다.
    ///
    /// 아직 저장하지는 않는다. [`commit`](Self::commit) 이 그것을 한다 — 둘 다 같은 잠금
    /// 안에 있다.
    pub fn start(rules: RuleSet, state_path: impl AsRef<Path>) -> Result<Self, SessionError> {
        let state_path = state_path.as_ref().to_path_buf();
        let gil = gil_dir(&state_path)?;
        let project_root = project_root(&gil)?;
        Self::start_at(rules, project_root, state_path)
    }

    /// Start with private records stored separately from the user's working tree.
    pub(crate) fn start_at(
        rules: RuleSet,
        project_root: impl AsRef<Path>,
        state_path: impl AsRef<Path>,
    ) -> Result<Self, SessionError> {
        Self::start_at_internal(rules, project_root.as_ref(), state_path.as_ref(), false)
    }

    pub(crate) fn start_guided(rules: RuleSet, state_path: &Path) -> Result<Self, SessionError> {
        let root = project_root(&gil_dir(state_path)?)?;
        Self::start_at_internal(rules, &root, state_path, true)
    }

    fn start_at_internal(rules: RuleSet, project_root: &Path, state_path: &Path, guidance: bool) -> Result<Self, SessionError> {
        let project_root = project_root.to_path_buf();
        let state_path = state_path.to_path_buf();
        let gil = gil_dir(&state_path)?;

        // `.gil/` 을 만들며 잠근다. 초기화가 실패해 잠금 파일 하나가 남는 것은 손상이
        // 아니다 — 파일의 존재는 초기화 완료도 잠금 보유도 뜻하지 않는다.
        let lock = ProjectLock::bootstrap(&gil).map_err(SessionError::from)?;
        let store = ObjectStore::at(&gil);
        restore::recover(&project_root, &gil).map_err(SessionError::Restore)?;
        reap_tmp(&store)?;
        initializable(&gil, &state_path)?;
        check_object_store(&store)?;

        // **최초 세계는 지금 여기 있는 파일들이다.** 빈 세계로 만들지 않는다 — 그러면
        // 첫 Verify 가 「전부 새로 생겼다」로 보이고, 그것은 일어난 일이 아니다(§4).
        if guidance { crate::project_resume::ensure(&project_root); }
        let world = capture(&project_root, &store)?;

        Ok(ProjectSession {
            project: Project::start(rules, world),
            project_root,
            state_path,
            _lock: lock,
        })
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn project_mut(&mut self) -> &mut Project {
        &mut self.project
    }

    /// 읽어 온 **그 파일**. 읽은 자리와 쓰는 자리가 갈리면 적은 것이 다른 데로 간다.
    pub fn state_path(&self) -> &Path {
        &self.state_path
    }

    /// 지금 상태를 눕힌다 — **아직 잠금을 쥔 채로.**
    ///
    /// 여기 닿았을 때는 이미 필요한 blob·manifest 가 전부 확정되고 재검증까지 끝나 있다.
    /// 순서가 뒤집히면 `state.yaml` 이 아직 없는 객체를 가리키는 순간이 생긴다(§10).
    pub fn commit(&self) -> Result<(), SessionError> {
        // 진행 중에 받은 중단 요청은 이 명령의 마지막 저장도 멈춘다 — 객체가 이미 놓였더라도 논리 상태는 바뀌지 않는다(미참조 객체로 남는다).
        self.refuse_archive_while_halted()?;
        store::save_within(&self._lock, &self.project, &self.state_path).map_err(SessionError::Store)
    }

    /// 이 프로젝트의 루트 — Artifact 세계가 사는 자리.
    pub fn root(&self) -> Result<PathBuf, SessionError> {
        Ok(self.project_root.clone())
    }

    /// Experimental Report-scoped image read. The caller must separately establish Host scope
    /// authorization. No arbitrary file path/digest is accepted and no state is changed.
    /// Unix only until equivalent Windows handle checks are verified.
    pub fn read_report_image(
        &self,
        owner: crate::visual_report::registry::ReportOwner,
        asset: crate::visual_report::VisualAssetId,
    ) -> Result<crate::visual_report::image::VerifiedImage, SessionError> {
        let error = |message| SessionError::Action(ActionError::Visual(message));
        let metadata = self.project.visual_state()
            .and_then(|state| state.registry().asset_for_report(owner, asset))
            .ok_or_else(|| error(crate::locale::text("session.visual.not_this_report").into()))?
            .metadata();
        let storage_root = project_root(&gil_dir(&self.state_path)?)?;
        crate::visual_report::file::read_stored(&storage_root, metadata, true).map_err(error)
    }

    fn store(&self) -> Result<ObjectStore, SessionError> {
        Ok(ObjectStore::for_project(&gil_dir(&self.state_path)?, &self.project))
    }
}

/// **한 GIL 명령 = 한 transaction.** 세계를 만지는 문은 전부 여기 있다.
///
/// 도메인([`Project`])은 순수해서 파일을 볼 수 없다. 그래서 「지금 폴더가 기준 세계와
/// 같은가」를 묻는 일은 여기서만 할 수 있고, 그 물음을 지나지 않는 Close 는 CLI 에 없다.
impl ProjectSession {
    pub fn open_action_step(
        &mut self,
        kind: NodeKind,
        contract: ActionContract,
    ) -> Result<Opened, SessionError> {
        self.project
            .open_action_step(kind, contract)
            .map_err(SessionError::Action)
    }

    pub fn open_child_cycle(&mut self, kind: CycleKind) -> Result<CycleId, SessionError> {
        self.project.open_child_cycle(kind).map_err(SessionError::Cycles)
    }

    /// Opens the declared next Cycle with the requirement link an exploration Chain requires of
    /// an Experiment. Item-queue Chains and Interviews take `None`, as before.
    pub fn open_child_cycle_linked(
        &mut self,
        kind: CycleKind,
        link: Option<&crate::approved_plan::ExperimentLink>,
    ) -> Result<CycleId, SessionError> {
        self.project.open_child_cycle_linked(kind, link).map_err(SessionError::Cycles)
    }

    /// **되돌아온 자리에서 새 갈래를 연다.**
    ///
    /// Cycle container 를 여는 것이라 Artifact 를 관측하지 않고 Snapshot 도 확정하지 않는다.
    /// 새 Cycle 의 Entry 는 **저장된 대상의 Exit** 을 읽는다 — 지금 폴더를 다시 재지 않는다.
    pub fn open_branch_cycle(&mut self, kind: CycleKind) -> Result<CycleId, SessionError> {
        self.open_branch_cycle_linked(kind, None)
    }

    /// The branch after a revisit, with the requirement link of an exploration Chain. The new
    /// small question may serve the same requirement as the failure it left, or another one.
    pub fn open_branch_cycle_linked(
        &mut self,
        kind: CycleKind,
        link: Option<&crate::approved_plan::ExperimentLink>,
    ) -> Result<CycleId, SessionError> {
        self.project.open_branch_cycle(kind, link).map_err(SessionError::Branch)
    }

    /// **Cycle 계층의 되돌아감을 밟는다 — 논리 상태를 먼저 확정하고 세계를 뒤따르게 한다.**
    ///
    /// 이 문은 아직 **어느 명령에도 걸려 있지 않다.** pending 을 소비해 새 Cycle 을 여는
    /// 동작이 서기 전에 공개하면 사용자가 빠져나올 수 없는 자리가 생긴다(M4-D 가 잇는다).
    /// 지금 공개된 까닭은 하나뿐이다 — 이 순서를 바깥에서 재현해 검증하기 위해서다.
    ///
    /// # 순서가 전부다
    ///
    /// ```text
    /// 1. 사전 검사   clean 인가 · 밟을 것이 적혀 있는가 · 그 세계가 창고에 있는가
    /// 2. ② state    옮긴 논리 상태를 원자적으로 교체한다
    /// 3. ③ 작업 폴더 기존 restore transaction 으로 대상의 Exit 세계를 투영한다
    /// ```
    ///
    /// **②보다 먼저 폴더를 만지지 않는다.** 작업 폴더는 논리 상태에서 유도되는 투영이므로,
    /// 먼저 옮겨 두면 「폴더는 대상의 세계인데 상태는 아직 실패 Cycle」이라는, 스스로의
    /// clean 전제에 자기가 걸리는 자리가 생긴다.
    ///
    /// **③이 실패해도 ②를 되돌리지 않는다.** 논리 이동은 이미 확정됐고, 그 사실을 숨기면
    /// 다음 명령이 무엇을 해야 하는지 알 수 없게 된다. 남는 상태는 하나뿐이다 —
    /// 「상태는 대상, 폴더는 아직」 — 그리고 그 처방은 이미 지어진 멱등 `gil restore` 다.
    /// 그것이 유도하는 목표가 바로 이 대상의 Exit 세계이므로 한 번에 수렴한다.
    pub fn revisit_cycle(&mut self) -> Result<CycleRevisited, SessionError> {
        // ── 사전 검사 ─────────────────────────────────────────────────────
        //
        // 여기서 거절하면 state·작업 폴더·창고·Journey·Will 어느 것도 바뀌지 않는다.
        self.refuse_on_tracking("session.tracking_unsupported.revisit")?;
        let before = self.world_state()?;
        if let WorldState::Dirty { world, changes } = before {
            return Err(SessionError::RevisitNeedsCleanWorld { world, changes });
        }
        if let WorldState::Unknown { said, .. } = before {
            return Err(SessionError::Observe { said });
        }

        // 논리 이동은 **복사본 위에서** 계산한다. 저장이 서기 전까지 이 세션이 쥔 상태는
        // 한 글자도 바뀌지 않는다.
        let mut next = self.project.clone();
        let moved = next.revisit_cycle().map_err(SessionError::Revisit)?;

        // 되돌아갈 세계가 창고에 실제로 있는지 **저장 전에** 묻는다. 뒤에 물으면 논리만
        // 옮겨 놓고 돌아갈 곳이 없다는 사실을 그때 알게 된다.
        let address = next
            .world_manifest(moved.target_world)
            .ok_or(SessionError::UnknownWorld {
                world: moved.target_world,
            })?
            .clone();
        let store = self.store()?;
        let target = store
            .read_manifest(&address)
            .map_err(|source| SessionError::Manifest {
                world: moved.target_world,
                said: source.to_string(),
            })?;
        let root = self.root()?;
        let gil = gil_dir(&self.state_path)?;

        // ── ② 논리 상태 ───────────────────────────────────────────────────
        //
        // 저장이 실패하면 ③ 을 **시작하지 않는다.** 그리고 이 세션이 쥔 상태도 옮기지
        // 않는다 — 확정되지 않은 이동을 확정된 척 들고 있지 않는다.
        failpoint::fail_at("before-state-save")?;
        store::save_within(&self._lock, &next, &self.state_path).map_err(SessionError::Store)?;
        self.project = next;
        failpoint::crash_at("after-state-save");
        failpoint::fail_at("after-state-save")?;

        // ── ③ 작업 폴더 ───────────────────────────────────────────────────
        let world = restore::run(&root, &gil, &store, moved.target_world, &target).map_err(
            |source| SessionError::RevisitWorldIncomplete {
                moved,
                source: Box::new(source),
            },
        )?;
        Ok(CycleRevisited { moved, world })
    }

    pub fn revisit_step(&mut self) -> Result<(), SessionError> {
        self.project
            .cycles_mut()
            .current_mut()
            .revisit_step()
            .map_err(|source| SessionError::Action(source.into()))
    }

    /// 열려 있는 자리를 닫는다 — **Verify 인지 아닌지는 여기서 가른다.**
    ///
    /// ```text
    /// verify      관측 → 객체 확정 → 이름 발급 → 닫는다
    /// 그 밖       세계가 기준과 같은지 먼저 묻고, 같을 때만 닫는다
    /// ```
    pub fn close_step(&mut self, report: Report) -> Result<Closed, SessionError> {
        self.close_step_ending(report, None)
    }

    /// 열려 있는 자리를 닫으며 **지목한 약속을 미달성으로 끝낸다.**
    ///
    /// 닫기의 조건은 [`close_step`](Self::close_step) 과 같다 — Verify 면 관측·객체 확정·증거
    /// 검사를 그대로 거치고, 그 밖이면 세계가 기준과 같아야 한다. 미달성이라는 이유로
    /// 면제되는 검사는 없다. 시도 기록 자체가 증거이고, 증거를 남길 수 없으면 닫지 않는다.
    ///
    /// 지목한 약속이 지금 걸린 약속이 아니면 아무것도 바꾸지 않고 거절한다. 이미 끝난
    /// 약속이면 끝난 자리와 결과를 알려 준다 — 응답을 잃고 다시 보낸 요청이 그사이 열린 다른
    /// 자리를 닫지 않게 하는 것이 이 확인의 전부다.
    pub fn close_step_unachieved(&mut self, report: Report, will: WillRef) -> Result<Closed, SessionError> {
        self.close_step_ending(report, Some(will))
    }

    /// 미달성 표시가 지금 받아들여질 수 있는가 — **Report 를 읽기도 전에** 묻는 문.
    pub fn check_unachieved_request(&self, will: WillRef) -> Result<(), SessionError> {
        self.project.check_unachieved_request(will).map_err(SessionError::Action)
    }

    /// Closes the open Step carrying the agent's self update (formats 12–15).
    ///
    /// The same close as [`close_step`](Self::close_step) — Verify observes and checks evidence, any
    /// other Step needs the world unchanged — plus the self pool's change in the same transaction.
    /// Knowledge sources are checked against the object store: the path is in that Snapshot, and a
    /// text file is cited with a line range inside it while an image or binary file is cited whole.
    #[cfg(feature = "self-model")]
    pub fn close_step_with_self(
        &mut self,
        report: Report,
        unachieved: Option<WillRef>,
        update: &crate::self_model::SelfUpdate,
    ) -> Result<Closed, SessionError> {
        self.close_step_ending_self(report, unachieved, Some(update))
    }

    /// Whether a Knowledge source names a file of that Snapshot, cited the way its content allows.
    #[cfg(feature = "self-model")]
    fn check_knowledge_source(
        project: &Project,
        store: &ObjectStore,
        snapshot: SnapshotRef,
        path: &str,
        at: Option<crate::self_model::Lines>,
    ) -> Result<(), crate::self_model::SelfError> {
        use crate::self_model::SelfError;
        let missing = || SelfError::PathNotInSnapshot { snapshot, path: path.to_owned() };
        let address = project.world_manifest(snapshot).ok_or(SelfError::UnknownSnapshot(snapshot))?;
        let manifest = store.read_manifest(address).map_err(|_| missing())?;
        let entry = artifact::EntryPath::parse(path).ok_or_else(missing)?;
        let digest = manifest.get(&entry).ok_or_else(missing)?;
        let mut bytes = Vec::new();
        store.read_blob(digest, &mut bytes).map_err(|_| missing())?;
        match (std::str::from_utf8(&bytes), at) {
            (Err(_), None) => Ok(()),
            (Err(_), Some(_)) => Err(SelfError::LinesForBinary { snapshot, path: path.to_owned() }),
            (Ok(_), None) => Err(SelfError::LinesMissing { snapshot, path: path.to_owned() }),
            (Ok(text), Some(lines)) => {
                let count = text.lines().count() as u32;
                match lines.last <= count {
                    true => Ok(()),
                    false => Err(SelfError::LinesBeyondFile { snapshot, path: path.to_owned(), lines: count }),
                }
            }
        }
    }

    /// The Knowledge source check over this session's object store, for a close on a clone.
    #[cfg(feature = "self-model")]
    fn knowledge_check(&self) -> Result<Box<crate::self_model::WorldCheck<'_>>, SessionError> {
        let store = self.store()?;
        let held = &self.project;
        Ok(Box::new(move |snapshot, path: &str, at| Self::check_knowledge_source(held, &store, snapshot, path, at)))
    }

    fn close_step_ending(&mut self, report: Report, unachieved: Option<WillRef>) -> Result<Closed, SessionError> {
        self.close_step_ending_self(report, unachieved, None)
    }

    fn close_step_ending_self(
        &mut self,
        report: Report,
        unachieved: Option<WillRef>,
        self_update: SessionSelf<'_>,
    ) -> Result<Closed, SessionError> {
        if let Some(will) = unachieved {
            self.check_unachieved_request(will)?;
        }
        // **pending 을 먼저 묻는다.** 되돌아온 자리에는 열린 Step 이 없으므로 그냥 두면
        // 「닫을 자리가 없다」로 거절되는데, 그 말은 사실이지만 무엇을 해야 하는지
        // 알려 주지 않는다. 판정은 `Project` 의 그 함수 하나가 한다.
        self.project.no_pending_revisit().map_err(SessionError::Action)?;
        let report = self.link_learning(report)?;
        let cycle = self.project.cycles().current();
        let opened = cycle
            .step_now_open()
            .ok_or(SessionError::Action(ActionError::NothingOpen))?;
        let kind = cycle
            .steps()
            .node(opened)
            .expect("방금 자리를 받아 왔다")
            .kind;

        match self.can_confirm_artifact() {
            true => self.close_verify(report, unachieved, self_update),
            false => {
                self.require_clean(Gate::Step(cycle.step_ref(opened), kind))?;
                // `Project` 가 복제본 위에서 닫고 성공했을 때만 갈아 끼운다 — 거절되면 그대로다.
                #[cfg(feature = "self-model")]
                if let Some(update) = self_update {
                    let store = self.store()?;
                    let mut next = self.project.clone();
                    let held = &self.project;
                    let check = |snapshot, path: &str, at| Self::check_knowledge_source(held, &store, snapshot, path, at);
                    let closed = next.close_step_with_self(report, None, unachieved, update, &check)
                        .map_err(SessionError::Action)?;
                    self.project = next;
                    return Ok(closed);
                }
                #[cfg(not(feature = "self-model"))]
                let _ = self_update;
                self.project
                    .close_step_ending(report, None, unachieved)
                    .map_err(SessionError::Action)
            }
        }
    }

    /// Verify 를 닫으며 지금 세계를 확정한다.
    ///
    /// 객체를 먼저 눕히고 그 다음에 도메인을 움직인다. 객체 확정 뒤에 도메인이나 저장이
    /// 실패하면 **객체는 미참조로 남을 수 있지만** 논리 상태의 부분 변경은 남지 않는다
    /// (Artifact Model §3.5·§10).
    fn close_verify(&mut self, report: Report, unachieved: Option<WillRef>, self_update: SessionSelf<'_>) -> Result<Closed, SessionError> {
        let world = self.capture_world(&self.root()?, &self.store()?)?;
        let mut next = self.project.clone();
        #[cfg(feature = "self-model")]
        let closing = match self_update {
            Some(update) => {
                let store = self.store()?;
                let held = &self.project;
                let check = |snapshot, path: &str, at| Self::check_knowledge_source(held, &store, snapshot, path, at);
                next.close_step_with_self(report.clone(), Some(world.clone()), unachieved, update, &check)
            }
            None => next.close_step_ending(report.clone(), Some(world.clone()), unachieved),
        };
        #[cfg(not(feature = "self-model"))]
        let closing = { let _ = self_update; next.close_step_ending(report.clone(), Some(world.clone()), unachieved) };
        let closed = closing.map_err(SessionError::Action)?;
        self.require_verify_evidence(&report, &world)?;
        self.project = next;
        Ok(closed)
    }

    /// Experimental format-5 entry point. The opt-in visual-authoring MCP uses it;
    /// the default CLI/MCP surface does not expose attachment writes.
    /// Unlike close_step, this method commits before returning a successful receipt.
    /// A failed commit can leave unreferenced blobs, never a partially closed Report.
    pub fn close_verify_with_images_and_commit(
        &mut self,
        report: Report,
        attachments: Vec<crate::visual_report::image::VisualAttachment>,
        declaration: impl FnOnce(&[crate::visual_report::VisualAssetId]) -> crate::visual_report::VisualDeclaration,
    ) -> Result<Closed, SessionError> {
        self.close_verify_with_images_ending_and_commit(report, attachments, declaration, None, None)
    }

    /// The same typed Verify close, ending the named Will as unachieved when one is given.
    /// Every visual, evidence and world check is the same; the designation is checked first.
    pub fn close_verify_with_images_ending_and_commit(
        &mut self,
        report: Report,
        attachments: Vec<crate::visual_report::image::VisualAttachment>,
        declaration: impl FnOnce(&[crate::visual_report::VisualAssetId]) -> crate::visual_report::VisualDeclaration,
        unachieved: Option<WillRef>,
        self_update: SessionSelf<'_>,
    ) -> Result<Closed, SessionError> {
        use crate::visual_report::{file::AttachmentFile, project::ProjectVisualGraph};
        use crate::visual_report::registry::{ReportOwner, ReportVisuals};
        let error = |reason: String| SessionError::Action(ActionError::Visual(reason));
        if let Some(will) = unachieved {
            self.check_unachieved_request(will)?;
        }
        self.project.no_pending_revisit().map_err(SessionError::Action)?;
        if !self.can_confirm_artifact() {
            return Err(error(crate::locale::text("session.visual.only_verify").into()));
        }
        let state = self.project.visual_state().ok_or_else(|| error(crate::locale::text("session.visual.needs_migration").into()))?;
        if attachments.len() > crate::visual_report::image::MAX_ATTACHMENTS { return Err(error(crate::locale::text("session.visual.max_attachments").into())); }
        let root = self.root()?;
        let mut files = Vec::new();
        let mut metadata = Vec::new();
        let mut paths = std::collections::BTreeSet::new();
        let mut total = 0usize;
        for (index, input) in attachments.iter().enumerate() {
            if !paths.insert(input.path.clone()) { return Err(error(crate::locale::text("session.visual.duplicate_path").into())); }
            let file = AttachmentFile::read(&root, &input.path).map_err(|reason| error(format!("$.visuals.attachments[{index}].path: {reason}")))?;
            total += file.image.bytes().len();
            if total > crate::visual_report::image::MAX_ATTACHMENT_BYTES { return Err(error(crate::locale::text("session.visual.too_large").into())); }
            metadata.push(file.image.metadata(input.source_kind, input.source_description.clone()).map_err(|e| error(e.to_string()))?);
            files.push(file);
        }
        let cycle = self.project.current_cycle();
        let owner = ReportOwner::Step(cycle.step_ref(cycle.step_now_open().expect("Verify is open")));
        let graph = ProjectVisualGraph::new(&self.project, &state.boundary).map_err(|e| error(format!("{e:?}")))?;
        let registry = graph.prepare_close(&state.registry, owner, metadata.clone(), |ids| ReportVisuals::Verify(declaration(ids)))
            .map_err(|e| error(e.to_string()))?;
        for file in &mut files { file.revalidate().map_err(error)?; }
        // New writes only: a one-word or boilerplate reason says nothing about what replaces the image.
        if let Some(ReportVisuals::Verify(declaration)) = registry.report(owner) {
            declaration.check_reason_substance().map_err(|e| error(
                crate::visual_report::registry::RegistryError::InvalidReport(e).to_string(),
            ))?;
        }
        // A Verify that saved an image as evidence cannot declare images unnecessary.
        if let Some(ReportVisuals::Verify(crate::visual_report::VisualDeclaration::NotNeeded { .. })) = registry.report(owner) {
            if let Some(path) = crate::visual_report::image_evidence_path(report.get("evidence_files").unwrap_or("")) {
                return Err(error(crate::tr!("session.visual.declaration_conflict", path = path)));
            }
        }
        let objects = self.store()?;
        let world = self.capture_world(&root, &objects)?;
        let manifest = objects.read_manifest(&world).map_err(|_| error(crate::locale::text("session.visual.world_unreadable").into()))?;
        for ((file, input), meta) in files.iter_mut().zip(&attachments).zip(&metadata) {
            file.revalidate().map_err(error)?;
            let path = crate::visual_report::file::relative(&input.path).map_err(error)?;
            // Tracked files must agree with this Verify's world. Attachment is not scope expansion.
            if let Some(digest) = manifest.get(&path) {
                if *digest != artifact::digest_from_raw(meta.digest) { return Err(error(crate::locale::text("session.visual.content_mismatch").into())); }
            }
        }
        let mut next = self.project.clone();
        let receipt = {
            #[cfg(feature = "self-model")]
            let check = self.knowledge_check()?;
            #[cfg(feature = "self-model")]
            let self_close = self_update.map(|update| (update, &*check));
            #[cfg(not(feature = "self-model"))]
            let self_close = self_update;
            next.close_verify_with_registry(report.clone(), world.clone(), registry, unachieved, self_close)
        }.map_err(SessionError::Action)?;
        self.require_verify_evidence(&report, &world)?;
        for file in &files { objects.put_visual(&file.image).map_err(|e| error(e.to_string()))?; }
        for file in &mut files { file.revalidate().map_err(error)?; }
        // 이미지 Verify 는 제 손으로 저장한다 — 같은 경계를 다시 묻는다.
        self.refuse_archive_while_halted()?;
        store::save_within(&self._lock, &next, &self.state_path).map_err(SessionError::Store)?;
        self.project = next;
        Ok(receipt)
    }

    /// Close a non-Verify Report with existing references, preserving the dirty gate.
    /// Work on a candidate so a failed save does not publish an in-memory partial close.
    #[cfg(feature = "visual-authoring")]
    pub(crate) fn close_references_and_commit(
        &mut self, report: Report, uses: Vec<crate::visual_report::VisualUse>,
        unachieved: Option<WillRef>,
        self_update: SessionSelf<'_>,
    ) -> Result<(), SessionError> {
        use crate::visual_report::registry::ReportVisuals;
        if let Some(will) = unachieved {
            self.check_unachieved_request(will)?;
        }
        self.project.no_pending_revisit().map_err(SessionError::Action)?;
        let report = self.link_learning(report)?;
        let cycle = self.project.current_cycle();
        let mut next = self.project.clone();
        if let Some(opened) = cycle.step_now_open() {
            let kind = cycle.steps().node(opened).expect("open node").kind;
            if kind == crate::NodeKind::Verify {
                return Err(SessionError::Action(ActionError::Visual(crate::locale::text("session.visual.verify_needs_declaration").into())));
            }
            self.require_clean(Gate::Step(cycle.step_ref(opened), kind))?;
            {
                #[cfg(feature = "self-model")]
                let check = self.knowledge_check()?;
                #[cfg(feature = "self-model")]
                let self_close = self_update.map(|update| (update, &*check));
                #[cfg(not(feature = "self-model"))]
                let self_close = self_update;
                next.close_step_with_visuals_ending(report, None, ReportVisuals::References(uses), unachieved, self_close)
            }.map_err(SessionError::Action)?;
        } else {
            // Only a Step close carries a self update; a Cycle Report takes none.
            if self_update.is_some() {
                return Err(SessionError::Action(ActionError::SelfModel(crate::locale::text("cmd.self.not_a_step").into())));
            }
            // The marker names a Step's Will. A Cycle Report never ends one.
            if let Some(asked) = unachieved {
                return Err(SessionError::Action(ActionError::UnachievedWillMismatch { asked, active: None }));
            }
            self.require_clean(Gate::Cycle(cycle.id().to_ref()))?;
            next.close_cycle_with_visuals(report, uses).map_err(SessionError::Action)?;
        }
        store::save_within(&self._lock, &next, &self.state_path).map_err(SessionError::Store)?;
        self.project = next;
        Ok(())
    }

    /// 다음 Chain의 Entry는 이전 Exit이다. 관측되지 않은 변경을 묵시적으로 인수하지 않는다.
    pub fn open_child_chain(&mut self) -> Result<crate::ChainRef, SessionError> {
        self.require_clean(Gate::OpenChain)?;
        self.project.open_child_chain().map_err(|err| SessionError::Action(ActionError::Chain(err)))
    }

    pub fn close_chain(&mut self, report: Report) -> Result<crate::ChainRef, SessionError> {
        self.require_clean(Gate::Cycle(self.project.current_cycle().id().to_ref()))?;
        self.project.close_chain(report).map_err(|err| SessionError::Action(ActionError::Chain(err)))
    }

    /// Cycle 을 닫는다. 새 세계를 만들지 않고 이미 확정된 Exit과 현재 폴더를 비교한다.
    pub fn close_cycle(&mut self, report: Report) -> Result<ClosedCycle, SessionError> {
        let cycle = self.project.cycles().current();
        self.require_clean(Gate::Cycle(cycle.id().to_ref()))?;
        // Exploration contract: an Experiment's Cycle Report and the Chain Report are one form.
        // Beside the verdict and the direction each says what was and was not established
        // (analysis) and why it went that way (reflection).
        #[cfg(feature = "approved-plan")]
        if self.project.exploration_contract() && cycle.kind() == crate::CycleKind::Experiment {
            for field in crate::chain::REFLECTIVE {
                if report.get(field).is_none_or(|value| value.trim().is_empty()) {
                    return Err(SessionError::Evidence(crate::tr!("evidence.report_field", field = field)));
                }
            }
        }
        self.project
            .close_cycle(report)
            .map_err(SessionError::Action)
    }

    /// **지금 자리에서 Artifact 변경을 확정할 수 있는가 — 판정은 여기 한 자리다.**
    ///
    /// 세계를 확정할 권한은 열린 Verify 에만 있다(Artifact Model §5). `gil close` 의 갈림,
    /// `gil status` 의 안내, `gil help` 의 Topic 선택이 **같은 이 함수**를 부른다 — 셋이
    /// 각자 재면 언젠가 갈리고, 그러면 화면과 실행이 서로 다른 말을 한다.
    pub fn can_confirm_artifact(&self) -> bool {
        self.open_step_kind() == Some(NodeKind::Verify)
    }

    /// 지금 **열려 있는** 자리의 Kind. 닫혀 있거나 Cycle 경계면 `None`.
    fn open_step_kind(&self) -> Option<NodeKind> {
        let cycle = self.project.cycles().current();
        cycle
            .step_now_open()
            .and_then(|at| cycle.steps().node(at))
            .map(|node| node.kind)
    }

    /// **작업 폴더를 지금 위치가 요구하는 세계로 되돌린다.**
    ///
    /// 목표는 고르는 것이 아니라 [`Project::world_snapshot`](crate::Project::world_snapshot)
    /// 이 유도한다 — dirty 판정·Cycle Exit·복원이 **같은 함수 하나**를 쓴다. 두 자리에
    /// 적으면 한쪽이 낡고, 그러면 「닫을 수 있다」와 「되돌아갈 곳」이 서로 다른 세계를
    /// 가리킨다.
    ///
    /// 논리 상태는 하나도 바뀌지 않는다. `state.yaml` 도 저장하지 않는다.
    pub fn restore(&self) -> Result<Restored, SessionError> {
        // 형식 10/11: 적용 정책의 범위 안에서만 되돌린다. 그 길이 없는 플랫폼에서는 실행 전에 거절한다.
        #[cfg(all(feature = "tracking-policy", unix))]
        if self.project.tracking().is_some() {
            return self.restore_tracked();
        }
        self.refuse_on_tracking("session.tracking_unsupported.restore")?;
        let world = self.project.world_snapshot();
        let address = self
            .project
            .world_manifest(world)
            .ok_or(SessionError::UnknownWorld { world })?
            .clone();
        let store = self.store()?;
        let target = store
            .read_manifest(&address)
            .map_err(|source| SessionError::Manifest {
                world,
                said: source.to_string(),
            })?;

        let root = self.root()?;
        let gil = gil_dir(&self.state_path)?;
        let now = artifact::observe(&root).map_err(|e| SessionError::Observe { said: e.to_string() })?;
        let kept = keep_discarded(&root, &gil, world, &target, &now)?;
        restore::run(&root, &gil, &store, world, &target)
            .map(|done| Restored { kept: if done.no_op { None } else { kept }, ..done })
            .map_err(SessionError::Restore)
    }

    /// 승인된 추적 범위 안의 파일만 기준 세계로 되돌린다. 제외한 경로와 루트 `.gilignore` 는 만들지도 바꾸지도 지우지도 않는다.
    ///
    /// 세계를 고칠 수 있는 곳은 Verify 뿐이다. 그 밖에서 바뀐 세계는 이 복원으로 되돌리고, 열린 Verify 안에서 부르면 그 Verify 가
    /// 아직 확정하지 않은 변경을 버린다. 승인도 사람도 거치지 않는다 — 부르는 것이 복원 의사다. 버린 내용은 보존하지 않는다.
    /// 기준 세계가 적용 정책으로 확정된 것일 때만 한다: 기준점 보관을 기다리는 중이거나 범위가 바뀐 뒤 아직 확정된 세계가 없으면
    /// 무엇이 「추적 파일의 기준 내용」인지 정해지지 않았으므로 아무것도 바꾸기 전에 거절한다.
    #[cfg(all(feature = "tracking-policy", unix))]
    fn restore_tracked(&self) -> Result<Restored, SessionError> {
        let refuse = |said: String| SessionError::TrackingUnsupported { said };
        self.project.refuse_while_halted().map_err(refuse)?;
        if self.project.cycles().pending_revisit().is_some() {
            return Err(refuse(crate::locale::text("session.tracked_restore.pending_revisit").into()));
        }
        let standing = self.project.tracking_standing().expect("추적 정책 기록이 있다").map_err(|e| refuse(e.to_string()))?;
        let agrees = standing.confirmed.as_ref().is_some_and(|confirmed| confirmed.policy == standing.applied.policy);
        if standing.waiting.is_some() || !agrees {
            return Err(refuse(crate::locale::text("session.tracked_restore.no_basis").into()));
        }
        let policy = self.approved_policy()?.expect("추적 정책 기록이 있다");
        let world = self.project.world_snapshot();
        let address = self.project.world_manifest(world).ok_or(SessionError::UnknownWorld { world })?.clone();
        let store = self.store()?;
        let target = store.read_manifest(&address).map_err(|source| SessionError::Manifest { world, said: source.to_string() })?;
        let root = self.root()?;
        let gil = gil_dir(&self.state_path)?;
        let now = artifact::observe_scoped(&root, &policy).map_err(|e| SessionError::Observe { said: e.to_string() })?.manifest;
        let kept = keep_discarded(&root, &gil, world, &target, &now)?;
        restore::run_observed(&root, &gil, &store, world, &target, None,
            &|root| artifact::observe_scoped(root, &policy).map(|seen| seen.manifest).map_err(|e| e.to_string()))
            .map(|done| Restored { kept: if done.no_op { None } else { kept }, ..done })
            .map_err(SessionError::Restore)
    }

    /// 지금 폴더가 **구조적으로 유도한 기준 세계**와 같은가.
    ///
    /// 세계를 확정할 권한은 Verify 에만 있다(§5). 그래서 그 밖의 Close 는 세계를 바꾸지
    /// 않았을 때만 지날 수 있다 — 바뀐 채로 닫으면 그 변경은 **어느 Snapshot 에도 속하지
    /// 않는 사실**이 되고, 나중에 되돌아갈 곳을 잃는다.
    fn require_clean(&self, gate: Gate) -> Result<(), SessionError> {
        match self.world_state()? {
            WorldState::Clean { .. } => Ok(()),
            WorldState::Dirty { .. } if cfg!(feature = "product-safety") && self.project.cycles().pending_revisit().is_some() => {
                Err(SessionError::Evidence(crate::locale::text("session.revisit_restore_pending").into()))
            }
            WorldState::Dirty { world, changes } => Err(SessionError::Dirty {
                gate,
                world,
                changes,
            }),
            // 판정하지 못한 것은 dirty 가 **아니다.** 모르는 것을 안다고 말하지 않는다.
            WorldState::Unknown { said, .. } => Err(SessionError::Observe { said }),
        }
    }

    /// **지금 폴더가 기준 세계와 어떤 관계인가 — 하나뿐인 읽기 경로.**
    ///
    /// dirty gate([`close_step`](Self::close_step)·[`close_cycle`](Self::close_cycle))도,
    /// [`restore`](Self::restore)도, `gil status` 도 전부 이 함수를 지난다. 세 자리가 각자
    /// 재면 언젠가 갈리고, 그러면 「닫을 수 있다」와 「되돌아갈 곳」과 「지금 상태」가
    /// 서로 다른 세계를 말하게 된다.
    ///
    /// 기준 세계 자체도 새로 계산하지 않는다 —
    /// [`Project::world_snapshot`](crate::Project::world_snapshot) 이 유도한 것을 그대로 쓴다.
    ///
    /// **아무것도 쓰지 않는다.** 저장하지 않고 관측하므로 창고도 커지지 않는다.
    /// 지금 폴더의 관측 — 형식 10/11 이면 **승인된 정책 P1 으로**, 그 밖이면 기존 전체 관측. 아무것도 쓰지 않는다.
    fn observe_world(&self) -> Result<Manifest, String> {
        #[cfg(all(feature = "tracking-policy", unix))]
        if let Some(policy) = self.approved_policy().map_err(|e| e.to_string())? {
            return artifact::observe_scoped(&self.root().map_err(|e| e.to_string())?, &policy)
                .map(|world| world.manifest).map_err(|e| e.to_string());
        }
        artifact::observe(&self.root().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }

    /// 지금 세계를 객체로 확정한다 — 형식 10/11 이면 같은 승인 정책으로. 이름 발급·상태 저장은 부르는 쪽의 일이다.
    fn capture_world(&self, root: &Path, store: &ObjectStore) -> Result<crate::ManifestAddress, SessionError> {
        // 중단 중에는 객체를 하나도 쓰지 않는다 — blob·manifest 보관 **전에** 거절한다(일반 Verify 와 이미지 Verify 가 모두 이 문을 지난다).
        self.refuse_archive_while_halted()?;
        #[cfg(all(feature = "tracking-policy", unix))]
        if let Some(policy) = self.approved_policy()? {
            let world = artifact::capture_scoped(root, &policy, store)
                .map_err(|source| SessionError::Observe { said: source.to_string() })?;
            return store.put_manifest(&world.manifest).map_err(|source| SessionError::Object { said: source.to_string() });
        }
        capture(root, store)
    }

    /// What is in the project folder now and left out of the record by the approved `.gilignore`
    /// (GIL's own system entries aside): a directory as `name/`, its inside not looked at, nothing
    /// read. It is delivered with the folder and never restored. A trial's `.venv` left there made
    /// the grader refuse the whole submission, and GIL had not seen it (2026-11-29). Empty without a
    /// tracking policy or when the folder cannot be evaluated.
    pub fn outside_record(&self) -> Vec<String> {
        #[cfg(all(feature = "tracking-policy", unix))]
        if let (Ok(Some(policy)), Ok(root)) = (self.approved_policy(), self.root())
            && let Ok(evaluation) = artifact::evaluate_scope(&root, &policy) {
            use crate::artifact::start_policy::ExclusionReason;
            // Regenerated caches and OS metadata are left out: listed, each trial took a
            // `__pycache__/` for something to remove and opened a second closing round (2026-11-30).
            let harmless: Vec<String> = crate::artifact::start_policy::catalog().into_iter()
                .filter(|rec| matches!(rec.category.code(), "cache" | "os_metadata")).flat_map(|rec| rec.rules).collect();
            return evaluation.excluded().iter()
                .filter(|entry| matches!(&entry.reason, ExclusionReason::Rule(rule) if !harmless.contains(&rule.pattern)))
                .map(|entry| format!("{}{}", entry.path.as_str(), if entry.kind.code() == "directory" { "/" } else { "" }))
                .collect();
        }
        Vec::new()
    }

    /// 형식 10/11 의 적용 정책을 원문 객체에서 다시 해석한다(load 가 이미 검사한 같은 판). 다른 형식은 `None`.
    #[cfg(all(feature = "tracking-policy", unix))]
    pub(crate) fn approved_policy(&self) -> Result<Option<crate::artifact::start_policy::ApprovedPolicy>, SessionError> {
        let Some(tracking) = self.project.tracking() else { return Ok(None) };
        let record = tracking.applied();
        crate::artifact::load_policy(&self.store()?, record.engine(), record.rules())
            .map(Some).map_err(|e| SessionError::Observe { said: e.to_string() })
    }

    /// **확정 정책 ≠ 적용 정책**(보관 대기)일 때의 변경 검사 — 공유 계약 §5.4·§6.3.
    ///
    /// 비교 근거는 마지막 확정 세계와 그 확정 정책이다. 적용 정책으로 관측하고, 확정 정책부터 적용 정책까지 **모든 판**의 범위에 속한
    /// 경로(계속 추적한 경로)만 내용을 견준다. 새로 추적할 경로는 아직 기준이 없어 판정하지 않고, 적용된 판이 한 번이라도 제외한 경로는
    /// 보지 않는다. 기준이 일치하면(`None`) 현행 비교 그대로다.
    #[cfg(all(feature = "tracking-policy", unix))]
    fn world_state_between_policies(&self) -> Result<Option<WorldState>, SessionError> {
        use crate::artifact::tracking::scope_delta_over;
        let Some(standing) = self.project.tracking_standing() else { return Ok(None) };
        let standing = standing.map_err(|e| SessionError::Observe { said: e.to_string() })?;
        let Some(confirmed) = standing.confirmed else { return Ok(None) };
        if confirmed.policy == standing.applied.policy {
            return Ok(None);
        }
        let tracking = self.project.tracking().expect("자리의 읽기가 있으므로 기록이 있다");
        let world = confirmed.world;
        let store = self.store()?;
        let address = self.project.world_manifest(world).ok_or(SessionError::UnknownWorld { world })?.clone();
        let base = store.read_manifest(&address).map_err(|source| SessionError::Manifest { world, said: source.to_string() })?;
        let mut policies = Vec::new();
        for record in tracking.ledger().policies().iter().filter(|record| record.name() >= confirmed.policy) {
            let policy = crate::artifact::load_policy(&store, record.engine(), record.rules())
                .map_err(|e| SessionError::Observe { said: e.to_string() })?;
            policies.push((record.name(), policy));
        }
        let applied = &policies.last().expect("확정 정책 뒤에 적용 정책이 있다").1;
        let found = match artifact::observe_scoped(&self.root()?, applied) {
            Ok(seen) => seen.manifest,
            // 관측할 수 없는 상태는 변경 없음이 아니다.
            Err(e) => return Ok(Some(WorldState::Unknown { world, said: e.to_string() })),
        };
        let delta = scope_delta_over(tracking.ledger(), confirmed.policy, &policies, &base, &found)
            .map_err(|e| SessionError::Observe { said: format!("{e:?}") })?;
        Ok(Some(match delta.differences().is_empty() {
            true => WorldState::Clean { world },
            false => WorldState::Dirty {
                world,
                changes: delta.differences().iter().map(|found| format!("{:?} {}", found.kind, found.path)).collect(),
            },
        }))
    }

    /// 잠금을 쥔 채로 저장된 기록을 **새로 읽는다** — load 의 검사 전체를 다시 지난다. 메모리의 값을 바꾸지 않는다.
    #[cfg(all(feature = "tracking-policy", unix))]
    pub(crate) fn reload(&self) -> Result<Project, SessionError> {
        store::load_within(&self._lock, self.project.cycles().rules().clone(), &self.state_path).map_err(SessionError::Store)
    }

    /// 잠금을 쥔 채로 `next` 를 저장한다. 메모리의 값은 부르는 쪽이 저장 결과를 확인한 뒤 갈아 끼운다.
    #[cfg(all(feature = "tracking-policy", unix))]
    pub(crate) fn save_project(&self, next: &Project) -> Result<(), SessionError> {
        store::save_within(&self._lock, next, &self.state_path).map_err(SessionError::Store)
    }

    #[cfg(all(feature = "tracking-policy", unix))]
    pub(crate) fn project_lock(&self) -> &ProjectLock {
        &self._lock
    }

    #[cfg(all(feature = "tracking-policy", unix))]
    pub(crate) fn gil(&self) -> Result<PathBuf, SessionError> {
        gil_dir(&self.state_path)
    }

    #[cfg(all(feature = "tracking-policy", unix))]
    pub(crate) fn object_store(&self) -> Result<ObjectStore, SessionError> {
        self.store()
    }

    /// **즉시 보관 중단의 공통 실행 경계**(공유 계약 §5.6·T12, O-2) — 세계를 관측해 객체로 확정하기 전과 상태를 저장하기 전에 묻는다.
    ///
    /// 저장된 표식(`archive_halt`)이 있거나, Monitor 가 보낸 중단 요청을 받았지만 아직 표식으로 적용하지 못했으면 거절한다. 뒤의 경우는
    /// 이 명령이 잠금을 쥐고 진행하던 중에 요청이 들어온 것이다: 이미 끝난 저장은 되돌리지 않고, 이 뒤의 보관·저장만 하지 않는다. 표식은
    /// 다음 쓰기 열기가 적용한다. 순수 계층의 마지막 전이 검사(`Project::refuse_while_halted`)는 그대로 있다 — 이 문은 그보다 앞에 선다.
    /// 추적 정책 기록이 없는 형식에서는 아무것도 묻지 않는다.
    fn refuse_archive_while_halted(&self) -> Result<(), SessionError> {
        #[cfg(all(feature = "tracking-policy", unix))]
        if self.project.tracking().is_some() {
            self.project.refuse_while_halted().map_err(|said| SessionError::Action(ActionError::Tracking(said)))?;
            if crate::scope_change::halt_requested(&gil_dir(&self.state_path)?) {
                return Err(SessionError::Action(ActionError::Tracking(crate::locale::text("tracking.halt_requested").into())));
            }
        }
        Ok(())
    }

    /// 형식 10/11 에서 아직 없는 경로를 실행 전에 거절한다.
    fn refuse_on_tracking(&self, what: &str) -> Result<(), SessionError> {
        #[cfg(feature = "tracking-policy")]
        if self.project.tracking().is_some() {
            return Err(SessionError::TrackingUnsupported { said: crate::locale::text(what).into() });
        }
        let _ = what;
        Ok(())
    }

    pub fn world_state(&self) -> Result<WorldState, SessionError> {
        // 형식 10/11 의 보관 대기: 확정 정책과 적용 정책이 다르다. 계속 추적한 경로만 마지막 확정 세계와 견준다(공유 계약 §6.3).
        #[cfg(all(feature = "tracking-policy", unix))]
        if let Some(state) = self.world_state_between_policies()? {
            return Ok(state);
        }
        let world = self.project.world_snapshot();
        let address = self
            .project
            .world_manifest(world)
            .ok_or(SessionError::UnknownWorld { world })?
            .clone();
        let store = self.store()?;
        let expected = store
            .read_manifest(&address)
            .map_err(|source| SessionError::Manifest {
                world,
                said: source.to_string(),
            })?;

        // 관측이 실패하면 **모른다고 말한다.** 심볼릭 링크나 중첩 GIL 을 만나 못 본 것을
        // 「바뀌었다」로 옮기면, 사람은 바꾼 적 없는 것을 되돌리려 한다.
        let found = match self.observe_world() {
            Ok(found) => found,
            Err(said) => {
                return Ok(WorldState::Unknown { world, said });
            }
        };

        Ok(match found == expected {
            true => WorldState::Clean { world },
            false => WorldState::Dirty {
                world,
                changes: differences(&expected, &found),
            },
        })
    }
}

/// **되돌아감이 끝난 뒤 손에 남는 것** — 논리 이동과 세계 투영, 둘 다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CycleRevisited {
    /// 어디서 갈라져 어디에 섰고, 어느 세계를 목표로 삼았는가.
    pub moved: CycleRevisit,
    /// 그 세계를 실제로 투영한 결과. 이미 같은 세계였다면 `no_op` 이다.
    pub world: Restored,
}

/// 되돌아감의 두 경계를 바깥에서 끊어 보기 위한 자리.
///
/// ②와 ③ 사이는 프로세스가 죽는 그 순간에만 존재한다 — 밖에서는 만들 수 없다.
/// `restore` 쪽 failpoint 와 같은 규율을 쓰고, **release 빌드에는 없다.**
#[cfg(debug_assertions)]
mod failpoint {
    use super::SessionError;

    const CRASH: &str = "GIL_REVISIT_CRASH";
    const FAIL: &str = "GIL_REVISIT_FAIL";

    fn armed(key: &str, point: &str) -> bool {
        std::env::var(key).is_ok_and(|value| value == point)
    }

    pub(super) fn crash_at(point: &str) {
        if armed(CRASH, point) {
            // `abort` 다 — Drop 이 돌지 않으므로 잠금도 운영체제가 거둔다.
            std::process::abort();
        }
    }

    pub(super) fn fail_at(point: &str) -> Result<(), SessionError> {
        match armed(FAIL, point) {
            true => Err(SessionError::Injected { point: point.to_string() }),
            false => Ok(()),
        }
    }
}

#[cfg(not(debug_assertions))]
mod failpoint {
    use super::SessionError;

    pub(super) fn crash_at(_point: &str) {}

    pub(super) fn fail_at(_point: &str) -> Result<(), SessionError> {
        Ok(())
    }
}

/// 작업 폴더와 기준 세계의 관계. **읽기만 해서 얻는 값이다.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldState {
    /// 폴더가 기준 세계와 같다.
    Clean { world: SnapshotRef },
    /// 다르다. `changes` 는 사람이 읽을 만큼만 잘린 요약이다 — 전체 목록이 아니다.
    Dirty {
        world: SnapshotRef,
        changes: Vec<String>,
    },
    /// **판정하지 못했다.** dirty 가 아니라 모른다는 뜻이다.
    Unknown { world: SnapshotRef, said: String },
}

impl WorldState {
    /// 어느 세계를 기준으로 삼았는가. 셋 다 이것은 안다.
    pub fn world(&self) -> SnapshotRef {
        match self {
            WorldState::Clean { world }
            | WorldState::Dirty { world, .. }
            | WorldState::Unknown { world, .. } => *world,
        }
    }
}

/// dirty 판정이 걸린 자리 — 사람이 할 일이 다르므로 구분해 말한다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gate {
    OpenChain,
    Step(crate::refs::StepRef, NodeKind),
    Cycle(crate::refs::CycleRef),
}

/// product-safety 빌드의 dirty 복구 — `gil restore` 가 거부되는 빌드에서 **실제로 할 수 있는 일**만 적는다.
///
/// 위 변경 목록(새로 생김 · 바뀜 · 사라짐)이 이 글의 대상이다. GIL 은 파일을 지우거나 되돌리지 않는다.
pub fn dirty_recovery_without_restore() -> &'static str { crate::locale::text("session.dirty_recovery_without_restore") }

/// 두 세계가 어떻게 다른가 — **사람이 읽을 만큼만.**
const SHOWN: usize = 12;

fn differences(expected: &Manifest, found: &Manifest) -> Vec<String> {
    let mut out = Vec::new();
    for entry in found.entries() {
        match expected.get(&entry.path) {
            None => out.push(crate::tr!("session.diff.added", path = entry.path.as_str())),
            Some(before) if before != &entry.content => {
                out.push(crate::tr!("session.diff.changed", path = entry.path.as_str()))
            }
            Some(_) => {}
        }
    }
    for entry in expected.entries() {
        if found.get(&entry.path).is_none() {
            out.push(crate::tr!("session.diff.removed", path = entry.path.as_str()));
        }
    }
    // 잘라 낼 때는 **잘랐다고 말한다.** 조용히 줄이면 목록이 전부인 줄 안다.
    if out.len() > SHOWN {
        let hidden = out.len() - SHOWN;
        out.truncate(SHOWN);
        out.push(crate::tr!("session.diff.more", hidden = hidden));
    }
    out
}

/// `.gil/` 이 사는 프로젝트 루트.
fn project_root(gil: &Path) -> Result<PathBuf, SessionError> {
    gil.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .ok_or_else(|| SessionError::NoProjectDir {
            path: gil.display().to_string(),
        })
}

/// 지금 폴더를 관측해 blob 과 manifest 를 확정하고 **그 세계의 주소**를 돌려준다.
///
/// 여기서 돌아온 시점에 객체는 전부 눕고 재검증까지 끝나 있다. `state.yaml` 이 그 주소를
/// 가리키는 것은 그 다음이다.
fn capture(root: &Path, store: &ObjectStore) -> Result<crate::ManifestAddress, SessionError> {
    let manifest = artifact::capture(root, store)
        .map_err(|source| SessionError::Observe { said: source.to_string() })?;
    store
        .put_manifest(&manifest)
        .map_err(|source| SessionError::Object {
            said: source.to_string(),
        })
}

/// `.gil/artifacts/tmp/` 의 잔해를 거둔다 — **GIL 이 만든 이름만.**
///
/// ```text
/// <pid>-<표> 인 일반 파일   지운다
/// 그 밖의 이름              거절한다
/// 디렉터리·심볼릭 링크      거절한다
/// tmp 가 없음               정상
/// ```
///
/// 모르는 것을 지우지 않는다. 그리고 **살아 있는 다른 GIL 프로세스의 임시 파일을 지울 수
/// 없다** — 이 함수는 프로젝트 잠금을 쥔 채로만 불리고, 잠금을 쥔 명령은 한 번에 하나다.
/// Test-only observation point between the pre-lock classification and the lock (Windows).
#[cfg(all(test, windows))]
pub(crate) mod open_hooks {
    use std::cell::Cell;
    use std::path::Path;
    thread_local! {
        pub static BETWEEN_CLASSIFY_AND_LOCK: Cell<Option<fn(&Path)>> = const { Cell::new(None) };
    }
}

/// Windows: the state file's **declared** format, read through the no-follow control-file handle
/// and classified exactly like the loader (`store::declared_format`). Absent, unreadable,
/// undeclared, previous or unknown formats are errors, never "format 4": the caller refuses
/// before any recovery or reaping and preserves everything (Windows contract §4 W4 5).
#[cfg(windows)]
fn declared_format_now(state_path: &Path) -> Result<u32, SessionError> {
    let text = crate::windows_fs::read_state(state_path).map_err(|source| match source.kind() {
        std::io::ErrorKind::NotFound => SessionError::Store(StoreError::NotFound { path: store::said_path(state_path) }),
        _ => SessionError::Store(StoreError::Read { path: store::said_path(state_path), source }),
    })?;
    store::declared_format(&text, state_path).map_err(SessionError::Store)
}

/// Windows, before the lock: classify the declared format (read only; nothing is created) and,
/// for format 5, verify the whole storage ACL tree read-only. Returns the classified format.
/// "No modification" here means: no entry under `.gil` is created, deleted, renamed or written
/// before this passes. The only entry the lock may then create is `project.lock` when absent;
/// it inherits the verified `.gil` DACL and is checked again after the lock.
fn private_storage_before_lock(gil: &Path, state_path: &Path) -> Result<u32, SessionError> {
    #[cfg(windows)]
    {
        let format = declared_format_now(state_path)?;
        if crate::is_visual_format(format) {
            crate::windows_fs::verify_storage_tree(gil).map_err(|source| SessionError::Store(StoreError::Read {
                path: store::said_path(gil), source,
            }))?;
        }
        #[cfg(test)]
        if let Some(act) = open_hooks::BETWEEN_CLASSIFY_AND_LOCK.with(|c| c.get()) {
            act(state_path);
        }
        Ok(format)
    }
    #[cfg(not(windows))]
    {
        let _ = (gil, state_path);
        Ok(crate::FORMAT)
    }
}

/// Windows, after the lock and still before recovery/reaping: classify the declared format
/// again under the lock — it must equal the pre-lock classification — and for format 5 run the
/// same read-only verification again (covers `project.lock`, which the lock may have just
/// created, and any change in between). A failure releases the lock and touches nothing else.
fn private_storage_after_lock(gil: &Path, state_path: &Path, before: u32) -> Result<(), SessionError> {
    #[cfg(windows)]
    {
        let after = declared_format_now(state_path)?;
        if after != before {
            return Err(SessionError::Store(StoreError::Read {
                path: store::said_path(state_path),
                source: std::io::Error::other(format!(
                    "저장 파일의 선언 형식이 잠금 전({before})과 잠금 후({after})로 다르다. 복구·정리 없이 기록을 보존하고 거절한다"
                )),
            }));
        }
        if crate::is_visual_format(after) {
            crate::windows_fs::verify_storage_tree(gil).map_err(|source| SessionError::Store(StoreError::Read {
                path: store::said_path(gil), source,
            }))?;
        }
    }
    #[cfg(not(windows))]
    let _ = (gil, state_path, before);
    Ok(())
}

/// Windows: final gate after loading. The declared format was already classified before and
/// after the lock and the ACL tree verified for format 5; this re-checks the tree against the
/// Project the loader actually produced, so the contract never depends on the pre-load
/// classification alone. Never repaired here; format-4 Projects and other platforms are not checked.
fn private_visual_storage(gil: &Path, project: &Project) -> Result<(), SessionError> {
    #[cfg(windows)]
    if project.visual_state().is_some() {
        crate::windows_fs::verify_storage_tree(gil).map_err(|source| SessionError::Store(StoreError::Read {
            path: store::said_path(gil), source,
        }))?;
    }
    #[cfg(not(windows))]
    let _ = (gil, project);
    Ok(())
}

/// Refuse linked/special control files before recovery or temporary-object cleanup.
/// Absence remains the responsibility of the existing recovery/load protocol.
fn preflight_state(path: &Path) -> Result<(), SessionError> {
    #[cfg(unix)]
    match crate::internal_fs::file(path, false) {
        Ok(_) => (),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(source) => return Err(SessionError::Store(StoreError::Read {
            path: store::said_path(path), source,
        })),
    }
    #[cfg(windows)]
    match crate::windows_fs::control_file(path, false) {
        Ok(_) => (),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(source) => return Err(SessionError::Store(StoreError::Read {
            path: store::said_path(path), source,
        })),
    }
    #[cfg(not(any(unix, windows)))] let _ = path;
    Ok(())
}

#[cfg(unix)]
fn reap_tmp(store: &ObjectStore) -> Result<(), SessionError> {
    use crate::internal_fs as guarded;
    let tmp = store.tmp();
    let error = |source: std::io::Error| SessionError::Unreadable {
        path: tmp.display().to_string(), source: source.to_string(),
    };
    let gil = store.root().parent().expect("Artifact store has a .gil parent");
    let dir = guarded::directory(gil, false).map_err(error)?;
    let opened = guarded::child_dir(&dir, c"artifacts")
        .and_then(|at| guarded::child_dir(&at, c"tmp"));
    let dir = match opened {
        Ok(dir) => dir,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(error(e)),
    };
    let names = guarded::names(&dir).map_err(error)?;
    let mut files = Vec::new();
    // Validate all entries before deleting any. Unknown names and special files are preserved.
    for name in names {
        let text = name.to_str().map_err(|_| SessionError::StrangeTemp { path: tmp.display().to_string() })?;
        let strange = || SessionError::StrangeTemp { path: tmp.join(text).display().to_string() };
        if !ObjectStore::is_temp_name(text) { return Err(strange()); }
        let file = guarded::regular_at(&dir, &name).map_err(|_| strange())?;
        files.push((name, file));
    }
    for (name, held) in files {
        let now = guarded::regular_at(&dir, &name).map_err(error)?;
        if !guarded::same(&held, &now).map_err(error)? {
            return Err(error(std::io::Error::other("temporary object identity changed")));
        }
        guarded::unlink_at(&dir, &name).map_err(error)?;
    }
    dir.sync_all().map_err(error)
}

#[cfg(not(unix))]
fn reap_tmp(store: &ObjectStore) -> Result<(), SessionError> {
    let tmp = store.tmp();
    let entries = match fs::read_dir(&tmp) {
        Ok(entries) => entries,
        // 아직 아무도 확정한 적이 없다. 정상이다.
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            return Err(SessionError::Unreadable {
                path: tmp.display().to_string(),
                source: source.to_string(),
            });
        }
    };

    for entry in entries {
        let entry = entry.map_err(|source| SessionError::Unreadable {
            path: tmp.display().to_string(),
            source: source.to_string(),
        })?;
        let name = entry.file_name();
        let name = name.to_string_lossy().into_owned();
        let path = entry.path();

        // `symlink_metadata` 다 — 따라가면 링크가 가리키는 것을 보고 「일반 파일」이라
        // 답하고, 그러면 링크를 지우면서 남의 파일을 지웠다고 믿게 된다.
        let kind = fs::symlink_metadata(&path)
            .map_err(|source| SessionError::Unreadable {
                path: path.display().to_string(),
                source: source.to_string(),
            })?
            .file_type();

        if !kind.is_file() || !ObjectStore::is_temp_name(&name) {
            return Err(SessionError::StrangeTemp {
                path: path.display().to_string(),
            });
        }
        fs::remove_file(&path).map_err(|source| SessionError::Unreadable {
            path: path.display().to_string(),
            source: source.to_string(),
        })?;
    }
    Ok(())
}

/// 창고 최상위에 GIL 이 모르는 것이 있는가 — `gil start` 를 다시 시도하기 전에.
///
/// 조용히 무시하지도, 지우지도 않는다. 무엇인지 모르는 것 위에 새 프로젝트를 세우는 것은
/// 되돌릴 수 없다.
fn check_object_store(store: &ObjectStore) -> Result<(), SessionError> {
    let entries = match fs::read_dir(store.root()) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            return Err(SessionError::Unreadable {
                path: store.root().display().to_string(),
                source: source.to_string(),
            });
        }
    };
    for entry in entries {
        let entry = entry.map_err(|source| SessionError::Unreadable {
            path: store.root().display().to_string(),
            source: source.to_string(),
        })?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !ObjectStore::TOP_LEVEL.contains(&name.as_ref()) {
            return Err(SessionError::StrangeObjectStore {
                path: store.root().display().to_string(),
                found: name.into_owned(),
            });
        }
    }
    Ok(())
}

impl fmt::Debug for ProjectSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProjectSession")
            .field("state_path", &self.state_path)
            .finish_non_exhaustive()
    }
}

/// `state.yaml` 이 눕는 `.gil/` 자리.
/// Copies what a restore is about to take away — every file of `now` the target world does not
/// hold as it is — into `.gil/discarded/`, and says where. The world still goes back; only the
/// record keeps the bytes. Work written outside a Verify was otherwise lost when the agent
/// restored as told (2026-11-30). If the copy cannot be made, nothing is restored.
fn keep_discarded(root: &Path, gil: &Path, world: SnapshotRef, target: &Manifest, now: &Manifest) -> Result<Option<PathBuf>, SessionError> {
    let held: std::collections::HashMap<&str, _> = target.entries().iter().map(|entry| (entry.path.as_str(), &entry.content)).collect();
    let taken: Vec<&str> = now.entries().iter()
        .filter(|entry| held.get(entry.path.as_str()) != Some(&&entry.content))
        .map(|entry| entry.path.as_str()).collect();
    if taken.is_empty() { return Ok(None); }
    let failed = |at: &Path, e: std::io::Error| SessionError::Unreadable { path: at.display().to_string(), source: e.to_string() };
    let base = gil.join("discarded");
    let name = world.to_string().replace(':', "-");
    let mut place = base.join(&name);
    let mut n = 1;
    while place.exists() { n += 1; place = base.join(format!("{name}-{n}")); }
    for path in taken {
        let from = root.join(path);
        let to = place.join(path);
        if let Some(parent) = to.parent() { fs::create_dir_all(parent).map_err(|e| failed(parent, e))?; }
        fs::copy(&from, &to).map_err(|e| failed(&from, e))?;
    }
    Ok(Some(place))
}

fn gil_dir(state_path: &Path) -> Result<PathBuf, SessionError> {
    state_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .ok_or_else(|| SessionError::NoProjectDir {
            path: state_path.display().to_string(),
        })
}

/// 이 `.gil/` 에서 처음부터 시작해도 되는가 — **잠금을 쥔 채로 다시 본다.**
///
/// 안에 있는 것이 GIL 의 내부 흔적뿐이면 이전에 중단된 초기화로 보고 다시 시도한다.
/// 논리 상태나 모르는 파일이 있으면 **건드리지 않고 거절한다** — 무엇인지 모르는 것을
/// 새 프로젝트로 덮어쓰는 것은 되돌릴 수 없다.
fn initializable(gil: &Path, state_path: &Path) -> Result<(), SessionError> {
    if state_path.exists() {
        return Err(SessionError::AlreadyStarted {
            path: state_path.display().to_string(),
        });
    }
    let legacy = gil.join(
        Path::new(LEGACY_WALK_PATH)
            .file_name()
            .expect("앞 형식 경로에는 파일 이름이 있다"),
    );
    if legacy.exists() {
        return Err(SessionError::LegacyFormat {
            path: legacy.display().to_string(),
        });
    }

    let entries = fs::read_dir(gil).map_err(|source| SessionError::Unreadable {
        path: gil.display().to_string(),
        source: source.to_string(),
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| SessionError::Unreadable {
            path: gil.display().to_string(),
            source: source.to_string(),
        })?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !INTERNAL_ONLY.contains(&name.as_ref()) {
            return Err(SessionError::NotEmpty {
                path: gil.display().to_string(),
                found: name.into_owned(),
            });
        }
    }
    Ok(())
}

/// 트랜잭션을 열지 못한 이유.
///
/// [`Busy`](SessionError::Busy)·[`LockUnavailable`](SessionError::LockUnavailable) 은
/// **상태를 읽기도 전에** 돌아온다. 어떤 파일도 만들거나 바꾸지 않았다.
#[derive(Debug)]
pub enum SessionError {
    /// New-write evidence/learning policy; never used to invalidate historical records on load.
    Evidence(String),
    /// 다른 GIL 명령이 이 프로젝트를 쥐고 있다.
    Busy { path: String },
    /// 잠금 자체를 걸 수 없었다 — 경쟁이 아니다.
    LockUnavailable { path: String, source: String },
    /// 여기에 이미 프로젝트가 있다.
    AlreadyStarted { path: String },
    /// 앞 형식의 기록이 있다.
    LegacyFormat { path: String },
    /// `.gil` 안에 GIL 이 모르는 것이 있다 — 덮어쓰지 않는다.
    NotEmpty { path: String, found: String },
    /// `state.yaml` 의 자리에 부모가 없다.
    NoProjectDir { path: String },
    /// **미완의 복원이 남아 있다** — 읽기만 하는 열기가 만난 상태다.
    ///
    /// 쓰는 명령은 이것을 만나면 제자리로 돌려놓고 계속한다. 읽기만 하는 열기는 그럴 수
    /// 없다 — 복구는 파일을 옮기는 일이고, 그것은 쓰기다. 그래서 고치지 않고 **있다는
    /// 사실만** 말한다. 사람이 GIL 명령 하나를 실행하면 그때 제자리로 돌아간다.
    NeedsRecovery { path: String, found: String },
    /// 내부 저장소를 들여다보지 못했다.
    Unreadable { path: String, source: String },
    /// 상태를 읽거나 쓰지 못했다.
    Store(StoreError),

    // ── 세계 ──────────────────────────────────────────────────────────────
    /// 도메인이 거절했다 — 소유·행동·문법·Report.
    Action(ActionError),
    /// Cycle Graph 가 거절했다.
    Cycles(CyclesError),
    /// 프로젝트를 관측하지 못했다.
    ///
    /// 관측기의 오류 타입은 안에 남는다 — 밖으로 내보내면 창고의 내부 구조가 공개 계약이
    /// 된다. 여기 오는 것은 **이미 사람의 말로 적힌 이유**다.
    Observe { said: String },
    /// 형식 10/11(승인 정책) 프로젝트에서 이 빌드가 아직 제공하지 않는 경로 — 복원·되돌아가기(최신 정책 복원,
    /// 구현 순서 6번)와 범위 변경(5번). 실행 전에 거절하며 아무것도 바꾸지 않는다.
    #[cfg_attr(not(feature = "tracking-policy"), allow(dead_code))]
    TrackingUnsupported { said: String },
    /// 객체를 확정하거나 읽지 못했다.
    Object { said: String },
    /// 기준 세계의 manifest 를 읽지 못했다.
    Manifest { world: SnapshotRef, said: String },
    /// 구조가 가리키는 세계가 registry 에 없다.
    UnknownWorld { world: SnapshotRef },
    /// 지금 폴더가 기준 세계와 다르다 — 이 자리는 세계를 확정할 권한이 없다.
    Dirty {
        gate: Gate,
        world: SnapshotRef,
        changes: Vec<String>,
    },
    /// `.gil/artifacts/tmp/` 에 GIL 이 만들지 않은 것이 있다.
    StrangeTemp { path: String },
    /// 창고 최상위에 GIL 이 모르는 것이 있다.
    StrangeObjectStore { path: String, found: String },
    /// 복원이나 복구가 멈췄다.
    Restore(RestoreFailure),

    // ── Cycle 계층의 되돌아감 ─────────────────────────────────────────────
    /// Cycle Graph 가 되돌아감을 거절했다.
    Revisit(CycleRevisitError),
    /// 되돌아온 자리에서 새 갈래를 열지 못했다.
    Branch(OpenAfterRevisitError),
    /// 되돌아가려는데 폴더가 기준 세계와 다르다.
    ///
    /// `Dirty` 와 가르는 까닭은 사람이 할 일이 다르기 때문이다 — 여기서는 닫을 자리가 없고,
    /// 되돌린 뒤 **같은 명령을 다시** 부르면 된다.
    RevisitNeedsCleanWorld {
        world: SnapshotRef,
        changes: Vec<String>,
    },
    /// **논리 이동은 확정됐고 작업 폴더 복원이 끝나지 않았다.**
    ///
    /// 「아무것도 바뀌지 않았다」고 말하면 안 되는 유일한 자리다. 상태는 이미 대상 조상에
    /// 서 있고, 남은 것은 폴더를 그 세계로 맞추는 일뿐이다.
    RevisitWorldIncomplete {
        moved: CycleRevisit,
        source: Box<RestoreFailure>,
    },
    /// Monitor Snapshot 을 지을 수 없다 — 걸어서 만들 수 없는 상태를 만났다.
    Monitor(crate::monitor::MonitorError),
    /// 시험이 심어 둔 실패 — debug 빌드에만 있다.
    #[cfg(debug_assertions)]
    Injected { point: String },
}

impl SessionError {
    /// 다른 GIL 명령이 쥐고 있어 물러선 것인가.
    pub fn is_busy(&self) -> bool {
        matches!(self, SessionError::Busy { .. })
    }

    /// 이 오류가 **이미 완결된 receipt** 인가 — 무엇이·왜·다음에 무엇을 까지 스스로 말하는가.
    ///
    /// 그렇다면 부르는 쪽은 이것을 다시 감싸지 않는다. 감싸면 이유 안에 또 이유가 들어가고,
    /// 사람은 같은 말을 두 번 읽으며 어느 쪽이 제 할 일인지 헷갈린다.
    pub fn is_receipt(&self) -> bool {
        matches!(
            self,
            SessionError::Busy { .. }
                | SessionError::LockUnavailable { .. }
                | SessionError::Dirty { .. }
                | SessionError::StrangeTemp { .. }
                | SessionError::StrangeObjectStore { .. }
                | SessionError::NotEmpty { .. }
                | SessionError::Observe { .. }
                | SessionError::Manifest { .. }
                | SessionError::UnknownWorld { .. }
                | SessionError::Restore(_)
                | SessionError::Revisit(_)
                | SessionError::RevisitNeedsCleanWorld { .. }
                | SessionError::RevisitWorldIncomplete { .. }
        )
    }
}

impl From<LockError> for SessionError {
    fn from(error: LockError) -> SessionError {
        match error {
            LockError::Busy { path } => SessionError::Busy {
                path: path.display().to_string(),
            },
            LockError::Unavailable {
                path,
                doing,
                source,
            } => SessionError::LockUnavailable {
                path: path.display().to_string(),
                source: format!("{doing} 못했다 — {source}"),
            },
        }
    }
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionError::Evidence(reason) => f.write_str(&crate::tr!("session.evidence", reason = reason)),
            SessionError::Busy { .. } => f.write_str(crate::locale::text("session.busy")),
            SessionError::LockUnavailable { path, source } => f.write_str(&crate::tr!("session.lock_unavailable", path = path, source = source)),
            SessionError::AlreadyStarted { path } => f.write_str(&crate::tr!("session.already_started", path = path)),
            SessionError::LegacyFormat { path } => write!(
                f,
                "{}",
                StoreError::LegacyFormat {
                    path: path.clone()
                }
            ),
            SessionError::NotEmpty { path, found } => f.write_str(&crate::tr!("session.not_empty", path = path, found = found)),
            SessionError::NoProjectDir { path } => f.write_str(&crate::tr!("session.no_project_dir", path = path)),
            SessionError::NeedsRecovery { path, found } => f.write_str(&crate::tr!("session.needs_recovery", path = path, found = found)),
            SessionError::Unreadable { path, source } => f.write_str(&crate::tr!("session.unreadable", path = path, source = source)),
            SessionError::Store(source) => write!(f, "{source}"),

            SessionError::Action(source) => write!(f, "{source}"),
            SessionError::Cycles(source) => write!(f, "{source}"),
            SessionError::Observe { said } => f.write_str(&crate::tr!("session.observe", said = said)),
            SessionError::TrackingUnsupported { said } => f.write_str(&crate::tr!("session.tracking_unsupported", said = said)),
            SessionError::Object { said } => write!(f, "{said}"),
            SessionError::Manifest { world, said } => f.write_str(&crate::tr!("session.manifest", world = world, said = said)),
            SessionError::UnknownWorld { world } => f.write_str(&crate::tr!("session.unknown_world", world = world)),
            SessionError::Dirty {
                gate,
                world,
                changes,
            } => {
                let (what, todo) = match gate {
                    // **지금 여기서 할 수 있는 일만 말한다.** 「verify 로 가라」는 안내는
                    // Interview 안에서는 밟을 수 없는 길이다 — Interview 에 verify 가 없고,
                    // 이 Cycle 을 닫는 것도 같은 gate 에 막힌다. 그러니 먼저 되돌린다.
                    Gate::Step(step, kind) => (
                        crate::tr!("session.dirty.step_what", step = step, kind = kind),
                        if cfg!(feature = "product-safety") {
                            crate::tr!("session.dirty.step_todo_product", recovery = dirty_recovery_without_restore())
                        } else {
                            crate::tr!("session.dirty.step_todo_dev")
                        },
                    ),
                    Gate::OpenChain => (
                        crate::tr!("session.dirty.chain_what"),
                        crate::tr!("session.dirty.chain_todo"),
                    ),
                    Gate::Cycle(cycle) => (
                        crate::tr!("session.dirty.cycle_what", cycle = cycle),
                        if cfg!(feature = "product-safety") {
                            crate::tr!("session.dirty.cycle_todo_product", recovery = dirty_recovery_without_restore())
                        } else {
                            crate::tr!("session.dirty.cycle_todo_dev")
                        },
                    ),
                };
                f.write_str(&crate::tr!("session.dirty.body",
                    what = what, world = world,
                    changes = changes
                        .iter()
                        .map(|line| format!("    {line}"))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    todo = todo.lines()
                        .map(|line| format!("  {line}"))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    tail = if matches!(gate, Gate::OpenChain) {
                        crate::locale::text("session.dirty.tail_chain")
                    } else {
                        crate::locale::text("session.dirty.tail_step")
                    }
                ))
            }
            SessionError::StrangeTemp { path } => write!(
                f,
                "{path} 는 GIL 이 만든 임시 파일이 아니다.\n\n\
                 모르는 것을 지우지 않는다. 그 자리를 직접 확인한 뒤 다시 시도한다.\n\
                 현재 상태를 읽거나 변경하지 않았다."
            ),
            SessionError::Restore(source) => write!(f, "{source}"),
            SessionError::StrangeObjectStore { path, found } => write!(
                f,
                "{path} 안에 GIL 이 모르는 것이 있다 ({found}).\n\n\
                 객체 창고에는 blobs·manifests·tmp 만 있다. \
                 모르는 것을 지우거나 무시하지 않는다."
            ),

            SessionError::Branch(source) => write!(f, "{source}"),
            // **손상이다.** 사용법 Topic 을 붙이지 않는다 — 읽어서 고칠 규칙이 아니다.
            SessionError::Monitor(source) => write!(
                f,
                "지금 상태를 읽을 수 없다.\n\n이유\n{}\n\n현재 상태는 변경하지 않았다.",
                indented(&source.to_string())
            ),
            SessionError::Revisit(source) => write!(
                f,
                "거절: 되돌아갈 수 없다.\n\n이유\n{}\n\n\
                 Cycle 도 Report 도 Journey 도 Will 도 움직이지 않았다.",
                indented(&source.to_string())
            ),
            SessionError::RevisitNeedsCleanWorld { world, changes } => write!(
                f,
                "거절: 되돌아갈 수 없다.\n\n\
                 이유\n  기준 세계 {world} 이후 프로젝트 파일이 바뀌었다.\n{}\n\n\
                 지금 해야 할 일\n  `gil restore` 로 현재 변경을 되돌린 뒤 다시 시도한다.\n\n\
                 Graph 도 Journey 도 작업 폴더도 움직이지 않았다.",
                changes
                    .iter()
                    .map(|line| format!("    {line}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
            // **여기서만은 「아무것도 바뀌지 않았다」고 말하지 않는다.** 논리 이동은 이미
            // 확정됐고, 그것을 숨기면 다음에 무엇을 해야 하는지 알 수 없게 된다.
            SessionError::RevisitWorldIncomplete { moved, source } => write!(
                f,
                "되돌아감이 절반에서 멈췄다.\n\n\
                 확정된 것\n  {} 에서 {} 로 옮겨 섰다 — 이 이동은 저장됐다.\n\n\
                 끝나지 않은 것\n  작업 폴더를 {} 로 되돌리지 못했다.\n{}\n\n\
                 위 「논리 상태」는 복원 자체가 한 말이다 — 되돌아감의 이동은 그와 별개로 \
                 이미 저장됐다.\n\n\
                 지금 해야 할 일\n  `gil restore` — 지금 자리가 가리키는 세계가 곧 {} 이므로 \
                 한 번에 수렴한다.",
                moved.from,
                moved.target,
                moved.target_world,
                indented(&source.to_string()),
                moved.target_world
            ),
            #[cfg(debug_assertions)]
            SessionError::Injected { point } => {
                write!(f, "시험이 {point:?} 에서 실패를 심었다")
            }
        }
    }
}

/// 여러 줄 이유를 한 칸 들여쓴다 — 이유 블록의 모양을 한 자리에서 정한다.
fn indented(said: &str) -> String {
    said.lines()
        .map(|line| format!("  {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

impl std::error::Error for SessionError {}

// ── 시험 ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> RuleSet {
        RuleSet::builtin().expect("함께 실린 명세를 읽는다")
    }

    /// dirty 거절문은 **이 빌드가 실제로 할 수 있는 복구**만 말한다 — restore 가 거부되는
    /// product-safety 빌드에서 `gil restore` 를 권하면 막다른 길이다.
    #[test]
    fn a_dirty_refusal_only_recommends_what_this_build_allows() {
        let world: crate::refs::SnapshotRef = "snapshot:A1".parse().unwrap();
        let changes = vec!["새로 생김  report.md".to_owned(), "바뀜      a.txt".to_owned()];
        let cycle: crate::refs::CycleRef = "cycle:C2".parse().unwrap();
        let step: crate::refs::StepRef = "step:C1/S1".parse().unwrap();
        for gate in [Gate::Cycle(cycle), Gate::Step(step, NodeKind::Question)] {
            let said = SessionError::Dirty { gate, world: world.clone(), changes: changes.clone() }.to_string();
            assert!(said.contains("새로 생김  report.md") && said.contains("바뀜      a.txt"), "{said}");
            assert!(said.contains("그대로 열려 있다"), "{said}");
            if cfg!(feature = "product-safety") {
                assert!(!said.contains("gil restore"), "거부되는 명령을 권한다:\n{said}");
                for must in ["프로젝트 밖의 새 보존 위치로 옮긴다", "다음 Experiment 의 Verify", "evidence_files", "기준 내용으로 되돌린다"] {
                    assert!(said.contains(must), "{must} 가 없다:\n{said}");
                }
            } else {
                assert!(said.contains("`gil restore`"), "{said}");
                assert!(!said.contains("프로젝트 밖의 새 보존 위치로"), "{said}");
            }
        }
    }

    fn scratch(label: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("gil-session-{label}"));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("시험이 쓸 자리를 만든다");
        root
    }

    fn state_in(root: &Path) -> PathBuf {
        root.join(crate::STATE_PATH)
    }

    #[test]
    fn starting_makes_the_place_and_holds_it() {
        let root = scratch("start");
        let session = ProjectSession::start(rules(), state_in(&root)).expect("시작한다");
        session.commit().expect("눕힌다");

        assert!(state_in(&root).exists());
        assert!(root.join(".gil").join(LOCK_FILE).exists());
    }

    #[test]
    fn records_can_live_outside_the_working_tree_without_changing_what_is_observed() {
        let base = scratch("separate-records");
        let root = base.join("working tree");
        let storage = base.join("private records");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&storage).unwrap();
        fs::write(root.join("note.txt"), b"first").unwrap();
        let state = storage.join(crate::STATE_PATH);

        let session = ProjectSession::start_at(rules(), &root, &state).expect("분리해서 시작한다");
        assert_eq!(session.root().unwrap(), root);
        session.commit().unwrap();
        drop(session);

        assert!(!root.join(".gil").exists());
        assert!(state.exists());
        let reopened = ProjectSession::open_read_only_at(rules(), &root, &state).expect("분리된 기록으로 연다");
        assert_eq!(reopened.0.root().unwrap(), root);
        drop(reopened);

        fs::write(root.join("note.txt"), b"second").unwrap();
        let reopened = ProjectSession::open_at(rules(), &root, &state).expect("작업 폴더를 다시 관찰한다");
        assert!(matches!(reopened.world_state().unwrap(), WorldState::Dirty { .. }));
    }

    #[test]
    fn a_second_command_is_refused_while_one_holds_the_project() {
        let root = scratch("held");
        let held = ProjectSession::start(rules(), state_in(&root)).expect("시작한다");
        held.commit().unwrap();

        let err = ProjectSession::open(rules(), state_in(&root)).expect_err("둘이 들어왔다");
        assert!(err.is_busy(), "{err}");

        drop(held);
        ProjectSession::open(rules(), state_in(&root)).expect("풀린 뒤에는 열린다");
    }

    #[test]
    fn starting_twice_is_refused_by_the_state_that_is_already_there() {
        let root = scratch("twice");
        ProjectSession::start(rules(), state_in(&root))
            .expect("처음")
            .commit()
            .unwrap();

        let err = ProjectSession::start(rules(), state_in(&root)).expect_err("두 번 세웠다");
        assert!(matches!(err, SessionError::AlreadyStarted { .. }), "{err}");
    }

    #[test]
    fn a_leftover_lock_file_alone_does_not_stop_a_start() {
        // 중단된 초기화의 흔적이다. 사람이 손으로 지워야 하는 상태를 만들지 않는다.
        let root = scratch("leftover");
        fs::create_dir_all(root.join(".gil")).unwrap();
        fs::write(root.join(".gil").join(LOCK_FILE), b"").unwrap();

        ProjectSession::start(rules(), state_in(&root)).expect("잔해가 시작을 막았다");
    }

    #[test]
    fn unreferenced_objects_alone_do_not_stop_a_start() {
        let root = scratch("objects");
        fs::create_dir_all(root.join(".gil/artifacts/tmp")).unwrap();
        fs::create_dir_all(root.join(".gil/artifacts/blobs/sha256/ab")).unwrap();
        fs::write(root.join(".gil/artifacts/blobs/sha256/ab/cd"), b"x").unwrap();

        ProjectSession::start(rules(), state_in(&root)).expect("미참조 객체가 시작을 막았다");
    }

    #[test]
    fn something_gil_does_not_know_stops_a_start() {
        let root = scratch("stranger");
        fs::create_dir_all(root.join(".gil")).unwrap();
        fs::write(root.join(".gil/누군가의노트.md"), "소중한 것".as_bytes()).unwrap();

        let err = ProjectSession::start(rules(), state_in(&root)).expect_err("남의 것을 덮었다");
        assert!(matches!(err, SessionError::NotEmpty { .. }), "{err}");
        // **건드리지 않았다.**
        assert_eq!(fs::read(root.join(".gil/누군가의노트.md")).unwrap(), "소중한 것".as_bytes());
        assert!(!state_in(&root).exists());
    }

    #[test]
    fn a_legacy_record_stops_a_start() {
        let root = scratch("legacy");
        fs::create_dir_all(root.join(".gil")).unwrap();
        fs::write(root.join(crate::LEGACY_WALK_PATH), b"format: 0\n").unwrap();

        let err = ProjectSession::start(rules(), state_in(&root)).expect_err("앞 형식을 덮었다");
        assert!(matches!(err, SessionError::LegacyFormat { .. }), "{err}");
    }

    #[test]
    fn a_failed_open_leaves_the_project_unlocked() {
        // 오류로 나가는 길에서도 guard 가 떨어져야 다음 명령이 들어올 수 있다.
        let root = scratch("failed-open");
        fs::create_dir_all(root.join(".gil")).unwrap();

        let err = ProjectSession::open(rules(), state_in(&root)).expect_err("없는 것을 열었다");
        assert!(matches!(err, SessionError::Store(_)), "{err}");
        ProjectSession::open(rules(), state_in(&root)).expect_err("두 번째도 같은 이유로 실패");

        // 잠금은 남지 않았다 — 이제 start 가 들어갈 수 있다.
        ProjectSession::start(rules(), state_in(&root)).expect("잠금이 남았다");
    }

    #[test]
    fn the_session_writes_back_to_the_file_it_read() {
        let root = scratch("roundtrip");
        ProjectSession::start(rules(), state_in(&root))
            .expect("시작")
            .commit()
            .unwrap();

        let session = ProjectSession::open(rules(), state_in(&root)).expect("연다");
        assert_eq!(session.state_path(), state_in(&root));
        session.commit().expect("같은 자리에 눕힌다");
    }
}

/// **읽기만 하는 session** — 쓰는 문이 하나도 달려 있지 않다.
///
/// [`ProjectSession::open_read_only`] 가 만든다. `commit` 도 `project_mut` 도 `close_step` 도
/// 없으므로, 이것을 쥔 코드는 프로젝트를 바꿀 방법이 **없다**. Companion 처럼 관찰만 하는
/// 표면이 실수로도 쓰지 못하게 하는 자리다(Host UI Model §9.1.1).
///
/// 잠금은 이 값이 사는 동안만 쥔다. 떨어뜨리면 곧바로 풀린다 — 창이 떠 있다는 이유로 사람의
/// `gil` 명령이 막히지 않는다.
pub struct ReadOnlySession(ProjectSession);

impl ReadOnlySession {
    #[cfg(feature = "product-safety")]
    pub(crate) fn revisit_review(&self) -> Result<serde_json::Value, String> { self.0.revisit_review() }
    /// Current M4-R approval mode (manual unless a valid automatic setting is readable). Read-only.
    #[cfg(feature = "product-safety")]
    pub(crate) fn recovery_approval_view(&self) -> serde_json::Value { self.0.recovery_approval_view() }
    #[cfg(feature = "visual-authoring")]
    pub(crate) fn status_said(&self) -> String {
        crate::where_now(&self.0, false)
    }
    /// Explicit, potentially expensive audit of every Snapshot's manifest and referenced blob.
    /// Unlike ordinary state loading, streams all blob bytes and checks their content digests.
    /// Does not recover, delete, observe working files, or certify a backup's completeness.
    /// Visual assets not referenced by Snapshots require their own report/image audit.
    pub fn verify_snapshot_objects(&self) -> Result<(), SessionError> {
        let check = || self.0._lock.validate(&self.0.state_path.with_file_name(LOCK_FILE))
            .map_err(|source| SessionError::Object { said: source.to_string() });
        check()?;
        let store = self.0.store()?;
        for (world, address) in self.project().snapshots() {
            let manifest = store.read_manifest(address)
                .map_err(|source| SessionError::Manifest { world, said: source.to_string() })?;
            for entry in manifest.entries() {
                store.read_blob(&entry.content, &mut std::io::sink())
                    .map_err(|source| SessionError::Object { said: source.to_string() })?;
            }
        }
        check()
    }

    /// Same Report boundary as the write-capable Session, without recovery or commit authority.
    pub fn read_report_image(
        &self,
        owner: crate::visual_report::registry::ReportOwner,
        asset: crate::visual_report::VisualAssetId,
    ) -> Result<crate::visual_report::image::VerifiedImage, SessionError> {
        self.0.read_report_image(owner, asset)
    }

    /// 검증된 Project. **빌려줄 뿐 바꿀 수 없다.**
    pub fn project(&self) -> &Project {
        self.0.project()
    }

    /// 읽어 온 그 파일의 자리.
    pub fn state_path(&self) -> &Path {
        self.0.state_path()
    }

    /// Host 쓰기 보호도 close/status/help와 같은 열린 Verify 판정을 쓴다.
    /// 세션의 잠금이 유지되는 동안에만 이 관측이 유효하다.
    pub fn can_confirm_artifact(&self) -> bool {
        self.0.can_confirm_artifact()
    }

    /// 지금의 Snapshot — 세계를 한 번 보고 짓는다. 객체를 확정하지 않는다.
    pub fn monitor(&self) -> Result<crate::MonitorSnapshot, SessionError> {
        self.0.monitor()
    }

    /// 고른 Step 하나의 상세. 없으면 없다.
    pub fn node_detail_v1(
        &self,
        step: crate::StepRef,
    ) -> Result<crate::NodeDetailV1, crate::DetailError> {
        self.0.node_detail_v1(step)
    }
}
