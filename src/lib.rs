//! GIL Grammar v0.1 — 읽고, 검증하고, 한 걸음씩 걷는 최소 구현.
//!
//! 이 크레이트가 하는 일은 셋뿐이다.
//!
//! 1. `gil-spec.yaml` 을 읽는다.
//! 2. 그 규칙으로 Node 의 **여는 전이**와 **닫는 조건**을 판정한다.
//! 3. 그 판정 위에서 **한 Cycle 안의 Step 을 걷는다**([`Walk`]) — Node 마다 이름([`NodeId`])이
//!    붙고, 부모는 **태어날 때 기록**되며, 적어 둔 되돌아감을 밟아 갈래를 낸다.
//! 4. 그 걷기를 **Cycle 하나가 소유한다**([`Cycle`]) — 안의 Outcome 이 닫혀도 Cycle 은 아직
//!    열려 있고, **Cycle Report 를 써야 닫힌다**. 닫힘의 진실원은 Cycle 하나뿐이다.
//! 5. 성공한 Cycle 이 **적어 둔 방향을 밟아 다음 Cycle 을 연다**([`Cycles`]) — 부모의 Step 은
//!    한 개도 복사하지 않고, 이어받는 것은 `parent` 를 따라 읽는 Cycle Report 다.
//! 6. 그것을 **디스크에 눕히고 다시 세운다**([`save`]·[`load`]) — Agent 의 한 턴은 한
//!    프로세스라, 저장이 없으면 연 것을 다음 턴에 닫지 못한다.
//! 7. 그리고 그 기록을 **거리에 따른 해상도로 읽는다**([`story`]·[`context`]) — 사람은 지금을
//!    이해하려 읽고([`story`]), 아무 대화도 물려받지 않은 새 세션은 이어 걸으려 읽는다
//!    ([`context`]: 지나온 Cycle 은 Cycle Report 까지, 지금 Cycle 은 Step Report 까지).
//!
//! 규칙은 코드에 있지 않다 — 전부 `gil-spec.yaml` 에 있다. 여기 있는 것은 그 파일을
//! 읽는 절차와, 읽은 값을 그대로 적용하는 판정뿐이다.
//!
//! 8. 그리고 그 전부를 **한 프로젝트가 소유한다**([`Project`]) — World Graph 옆에 지속적
//!    [`Existence`] 와 「지금 누가 행동하는가」가 함께 눕는다. `gil start` 는 최초 존재와
//!    그가 소유한 **최초 Interview Cycle** 을 한 번의 원자적 저장으로 만든다.
//!
//! 규칙은 코드에 있지 않다 — 전부 `gil-spec.yaml` 에 있다. 여기 있는 것은 그 파일을
//! 읽는 절차와, 읽은 값을 그대로 적용하는 판정뿐이다.
//!
//! 9. 그리고 **지금 무엇을 하려는지**가 세계와 함께 눕는다([`Will`]) — 실행형 Step 은
//!    행동 계약과 함께 열리고([`Project::open_action_step`]), 닫힐 때 그 행동이 끝나며
//!    Journey 판이 하나 늘고 Node 가 그 판을 provenance 로 지닌다
//!    ([`Project::close_action_step`]). 컨테이너인 Cycle 은 Will 도 판도 만들지 않는다.
//!
//! 4. **Artifact 시간선** — 모든 Cycle 은 출발한 세계([`Cycle::entry_snapshot`])를 지니고
//!    닫히며 도착한 세계([`Cycle::exit_snapshot`])를 확정한다. 새 세계를 **확정할 권한은
//!    Verify 에만** 있고([`Project::close_verify_step`]), 그 밖의 Close 는 세계가 바뀌지
//!    않았을 때만 지날 수 있다. 이름은 [`ProjectSession`] 이 잠금 안에서 발급한다.
//!
//! 아직 없는 것(다음 Step 의 몫): Existence 전환 · Participant 와 Relation ·
//! Knowledge·Memory 의 내용 · Chain 종료/다음 Chain.
//! `chain-core` 개발 프로필은 실제 Chain 컨테이너를 생성한다(저장 format 6/7).
//!
//! ```
//! use gil::{CycleKind, ManifestAddress, Node, NodeKind, Project, Report, RuleSet};
//!
//! let rules = RuleSet::from_path(concat!(
//!     env!("CARGO_MANIFEST_DIR"),
//!     "/spec/gil-spec.yaml"
//! ))
//! .unwrap();
//!
//! // 같은 자리에서도 **Cycle Kind 가 문법을 가른다.**
//! let entry = Node::cycle_entry();
//! assert!(rules.validate_open(CycleKind::Interview, entry, NodeKind::Question).is_ok());
//! assert!(rules.validate_open(CycleKind::Interview, entry, NodeKind::Define).is_err());
//! assert!(rules.validate_open(CycleKind::Experiment, entry, NodeKind::Define).is_ok());
//! assert!(rules.validate_open(CycleKind::Experiment, entry, NodeKind::Question).is_err());
//!
//! // 닫히지 않은 부모 아래로는 아무것도 열 수 없다.
//! assert!(
//!     rules
//!         .validate_open(
//!             CycleKind::Experiment,
//!             Node::open(NodeKind::Define),
//!             NodeKind::Hypothesis,
//!         )
//!         .is_err()
//! );
//!
//! // 닫으려면 그 종류가 요구하는 칸이 다 있어야 한다.
//! let report = Report::new().with("problem", "…").with("success_condition", "…");
//! assert!(
//!     rules
//!         .validate_close(CycleKind::Experiment, NodeKind::Define, &report)
//!         .is_ok()
//! );
//!
//! // 프로젝트는 **최초 Interview Cycle** 하나로 시작한다 — 그리고 그것은 언제나
//! // `gil start` 가 실제로 관측한 세계 위에 선다. 여기서는 그 주소를 손으로 준다.
//! let first_world = ManifestAddress::from_parts("sha256", &[0u8; 32]).unwrap();
//! let mut project = Project::start(rules, first_world);
//! let first = project.cycles().current();
//! assert_eq!(first.kind(), CycleKind::Interview);
//! assert_eq!(first.entry_snapshot().to_string(), "snapshot:A1");
//! assert!(first.exit_snapshot().is_none(), "아직 도착한 세계가 없다");
//! assert_eq!(first.existence(), project.current_existence_ref());
//! assert_eq!(project.cycles().openable_here(), vec![NodeKind::Question]);
//!
//! // 그 존재는 빈 초기 판 하나를 지닌다 — State 만은 비울 수 없다.
//! let journey = project.current_existence().current_journey();
//! assert_eq!(journey.to_string(), "journey:X1@J0");
//! let revision = project.current_existence().current_revision().unwrap();
//! assert_eq!(revision.existence_state().to_string(), "state:ES0");
//! assert!(revision.knowledge_head().is_none());
//! assert!(project.active_will().is_none(), "GIL 은 하려는 일을 지어내지 않는다");
//!
//! // 실행형 Step 은 **무엇을 하려는지 적어야** 열린다.
//! use gil::ActionContract;
//! let opened = project
//!     .open_action_step(
//!         NodeKind::Question,
//!         ActionContract::new("의도를 확인한다", "선택지와 함께 묻는다", "원문 응답을 얻는다"),
//!     )
//!     .unwrap();
//! assert_eq!(project.active_will().unwrap().target(), opened.step);
//! ```

/// One immutable build identity for CLI, MCP, agent probe and Companion Core handshake.
/// Packaging supplies this at compile time; a plain source build is explicitly a development build.
pub const CORE_VERSION: &str = match option_env!("GIL_BUILD_VERSION") {
    Some(version) => version,
    None => concat!(env!("CARGO_PKG_VERSION"), "-dev"),
};
const _: () = assert!(!CORE_VERSION.is_empty(), "GIL_BUILD_VERSION must not be empty");


// **필요한 만큼만 연다.** 관측기·창고·codec·registry 는 안에 남고, 밖으로 나가는 것은
// [`ManifestAddress`] 와 [`RegistryError`] 뿐이다 — 세계를 여는 문이 세계의 주소를 받아야
// 하기 때문이다. 그 주소는 **사람이 보는 이름이 아니다**: 공개 표면은 `snapshot:A1` 이다.

mod project_resume;
pub mod locale;
pub use locale::{DEFAULT_LOCALE, Locale};
pub mod agent;
mod artifact;
pub mod capability;
pub mod companion;
/// Native Companion session/update policy; no IPC, installation, or automatic activation.
pub mod companion_session;
/// Local session transport; no updater commands. Installed-cohort discovery is separate below.
pub mod companion_ipc;
#[cfg(any(target_os = "macos", windows))]
pub mod companion_discovery;
mod context;
mod contract;
mod cycle;
mod cycles;
mod existence;
pub mod launcher;
/// Runtime update: pure store-state judge (no I/O, no execution).
pub mod runtime_state;
/// Runtime update: read-only observation of an explicitly given store path.
pub mod runtime_observe;
/// Runtime update: initialization and candidate preparation of an explicitly given store (no selection, no execution).
pub mod runtime_prepare;
/// Runtime update: the OS exclusive lock that serializes selection and the prepared-record update.
pub mod runtime_lock;
/// Runtime update: selection transition (intent → selection → history) of a prepared candidate; no execution.
pub mod runtime_select;
/// Runtime update: isolated launch mechanism (target decision by the judge, pinned-handle verification, child stdio/exit); crate-private, no public entry point.
pub mod runtime_launch;
/// Runtime update: test-only driver and synthetic MCP Core behind the `runtime-testbed` feature (not in product builds).
#[cfg(feature = "runtime-testbed")]
pub mod runtime_testbed;
#[cfg(feature = "runtime-testbed")]
pub mod runtime_diagnostics;
/// Runtime update: isolated verification driver for a prebuilt bundle behind the `runtime-testbed` feature (not in product builds).
#[cfg(feature = "runtime-testbed")]
pub mod runtime_verify;
// **잠금 자체는 공개 계약이 아니다.** guard 타입을 내보내면 밖의 코드가 그것을 들고
// 다니기 시작하고, 그러면 잠금을 언제 잡는지가 라이브러리의 몫이 아니게 된다. 밖에서
// 볼 수 있는 것은 잠금을 이미 쥔 트랜잭션([`ProjectSession`]) 하나다.
mod lock;
#[cfg(unix)]
mod internal_fs;
/// Windows handle-based equivalents of the Unix internal boundaries (Windows contract v0.1).
#[cfg(windows)]
mod windows_fs;
#[cfg(windows)]
mod recovery_fs_windows;
// Manual 은 **도구의 지식**이다 — 프로젝트 상태가 아니라 함께 실린 Topic 을 읽는다.
// 밖으로 나가는 것은 조회 문 하나와 그 오류뿐이고, 주소 타입과 index 는 안에 남는다.
mod manual;
mod monitor;
mod node;
mod project;
mod project_state;
mod refs;
mod report;
// Let unit fault tests reuse the same synthetic fixtures as integration tests.
#[cfg(test)]
extern crate self as gil;
pub mod visual_report;
/// Development-only, explicit visual-format migration. Not a Plugin command.
#[cfg(unix)]
pub mod visual_migration;
mod restore;
pub mod mcp;
pub mod command;
/// `gil install` · `gil doctor` · `gil uninstall` — Host registration without an installer.
pub mod install;
pub mod write_guard;
mod root;
pub mod say;
mod rules;
mod session;
#[cfg(feature = "self-model")]
pub mod self_model;
#[cfg(feature = "product-safety")]
mod recovery_mode;
mod approval_source;
mod store;
// 구현 순서 4번 — 시작 준비·제안·Monitor 승인 응답·정식 시작 확정(`tracking-policy` 개발 구성).
#[cfg(all(feature = "tracking-policy", unix))]
mod start_prep;
// 구현 순서 5번 — 범위 변경 제안·Monitor 승인·승인 저장·기준점 보관과 명시 재시도·즉시 보관 중단(같은 개발 구성).
#[cfg(all(feature = "tracking-policy", unix))]
mod scope_change;
#[cfg(all(feature = "tracking-policy", not(unix)))]
compile_error!("`tracking-policy` is a Unix development profile; this build does not provide it on this OS");
mod status;
mod story;
mod validate;
mod walk;
mod will;

pub use artifact::{ManifestAddress, RegistryError};
pub use cycle::{BasisRefError, Cycle, CycleError, CycleKind, OutcomeRefError, SynthesisRefError};
pub use context::{context, interrupt_honest_key, next_moves, next_moves_of};
pub use contract::{Branch, CloseContract, FieldContract, ValueChoice};
pub use cycles::{
    CycleId, CycleRevisit, CycleRevisitError, CycleTargetError, Cycles, CyclesError,
    OpenAfterRevisitError, OpenChildError,
};
pub use existence::{EndResult, EndedWill, Existence, ExistenceState, Journey, Revision};
pub use manual::{HelpError, Refusal, Usage, help_here, help_outside, help_topic, more_about, with_help};
pub use manual::TopicId;
pub use monitor::{
    ActionKind, CapturedAt, CurrentCycleFacts, CycleFacts, CycleRelation, CycleReportFacts,
    ExistenceFacts, ExperimentDefinition, InactiveCycle, InterviewQuestion, MonitorError,
    ChainFacts, MonitorSnapshot,
    MonitorServer, NextAction, NextDirection, PendingRevisit, StepFacts, WillFacts, WorldFacts,
    TimelineCycleFacts, TimelineRelation, WorldMark, render_monitor_html, render_monitor_text,
    serve_monitor,
};
// Host UI 로 나가는 판 있는 읽기 모델(GIL Host UI Model v0.1 §3).
pub use monitor::view::SCHEMA_VERSION;
/// 변화 hint 와 「언제 다시 볼까」의 규칙 — `gil monitor --serve` 와 Desktop Companion 이
/// **같은 것**을 쓴다. 두 벌로 두면 한쪽의 debounce 만 고쳐지는 날이 온다.
pub use monitor::refresh::{Backoff, Cached, Moment, Observe, Pace, Refresh, Wake};
pub use monitor::watch::{Watching, watch_hints, watch_project_hints};
pub use monitor::{DetailError, NodeDetailV1, ReportFieldV1, ReportV1};
pub use monitor::{
    WireError, decode_detail_v1, decode_view_v1, encode_detail_v1, encode_view_v1,
};
pub use monitor::{
    ChainV1, CurrentV1, CycleKindV1, CycleReportV1, DefinitionV1, DirectionActionV1, MonitorViewV1,
    NextActionKindV1, NextActionV1, NextDirectionV1, NodeStateV1, StepKindV1, StepV1,
    TimelineCycleV1, TimelineRelationV1, VerdictV1, ViewError, WillV1, WorldStateV1, WorldV1,
    monitor_view_v1,
};
pub use node::{Node, NodeKind, NodeStatus};
pub use project::{ActionError, Closed, ClosedCycle, Opened, Project, ProjectError, WorldPlace};
pub use refs::{
    ChainRef, CycleRef, ExistenceRef, JourneyRef, KnowledgeRef, MemoryRef, ParticipantRef,
    RefSyntaxError, RelationRef, SnapshotRef, StateRef, StepRef, WillRef,
};
pub use report::{Report, ReportSyntaxError};
pub use rules::{BUILTIN_SPEC, CycleRules, FieldConstraint, RuleSet, SpecError, StepRules};
pub use restore::plan::PlanError;
pub use restore::{RestoreFailure, Restored, Stage};
pub use session::{
    CycleRevisited, Gate, ProjectSession, ReadOnlySession, SessionError, WorldState,
};
pub use root::{RootError, open_project_root, open_project_root_read_only};
pub use status::where_now;
pub use story::{story, story_of};
pub use store::{FORMAT, VISUAL_FORMAT, CHAIN_FORMAT, CHAIN_VISUAL_FORMAT, END_HISTORY_FORMAT, END_HISTORY_VISUAL_FORMAT, TRACKING_FORMAT, TRACKING_VISUAL_FORMAT, SELF_FORMAT, SELF_VISUAL_FORMAT, SELF_TRACKING_FORMAT, SELF_TRACKING_VISUAL_FORMAT, newest_known_format, is_visual_format, transition_target, LEGACY_WALK_PATH, STATE_PATH, StoreError, load, said_path, save};
pub use validate::{GrammarError, Subject};
pub use walk::{NextDirectionError, NodeId, RestoreError, StepNode, Walk, WalkError};
pub use will::{ActionContract, ContractError, DONE_WHEN, NEXT_ACTION, OBJECTIVE, Will};

mod chain;
pub use chain::{Chain, ChainError};

pub mod approved_plan;
pub mod benchmark;

#[cfg(all(test, feature = "approved-plan"))]
#[path = "../tests/common/mod.rs"]
pub(crate) mod plan_test_helpers;
