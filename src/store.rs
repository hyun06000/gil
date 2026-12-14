//! Cycle 을 디스크에 눕히고 다시 세운다.
//!
//! Agent 의 한 턴은 한 프로세스다. 저장이 없으면 `open` 다음 턴에 닫을 것이 없다 —
//! 그래서 저장은 편의가 아니라 **일이 프로세스를 넘게 하는 유일한 길**이다.
//!
//! # 이 파일은 두 번째 통로다
//!
//! Agent 는 파일을 직접 쓸 수 있다. 즉 도메인의 메서드를 거치지 않고 상태를 바꿀 수 있고,
//! v0 에는 그것을 막을 신뢰 경계가 없다. **막을 수 없으니 이름을 붙여 둔다.**
//! 대신 되살릴 때 [`Cycle::restore`] 가 두 계층의 불변식을 처음부터 다시 재고, 만들 수 없는
//! 꼴이면 파일을 거절한다 — 조용히 이상한 것이 되살아나는 것보다 낫다.
//!
//! # 형식은 버릴 수 있다
//!
//! 파일 첫 줄의 `format` 이 그것을 스스로 말한다. 모르는 번호는 읽지 않고 거절하고,
//! **앞 형식을 만나면 조용히 무시하지 않고 앞 형식이라고 말한다.**
//!
//! 그래서 코어 타입([`Cycles`]·`Cycle`·`Walk`·[`Report`](crate::Report))에는 `Serialize` 를
//! 달지 않는다.
//! 디스크의 꼴은 여기 있는 `Stored*` 만 안다 — 코어에 달면 그 순간 형식이 공개 계약이 된다.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize, Serializer};

use crate::artifact::{ManifestAddress, ObjectStore, RegistryError, SnapshotRegistry};
use crate::cycle::{CycleKind, CycleState};
use crate::lock::ProjectLock;
use crate::cycles::{CycleId, Cycles, CyclesState};
use crate::existence::{EndResult, EndedWill, Existence, ExistenceState, Journey, Revision};
use crate::project::{Project, ProjectError};
use crate::refs::{
    ExistenceRef, JourneyRef, KnowledgeRef, MemoryRef, RefSyntaxError, RelationRef, SnapshotRef,
    StateRef, WillRef,
};
use crate::node::{NodeKind, NodeStatus};
use crate::report::Report;
use crate::rules::RuleSet;
use crate::walk::{NodeId, RestoreError, StepNode, WalkState};
use crate::will::Will;

/// 기존 Project와 기본 생성에 사용하는 저장 형식의 번호.
///
/// 0 은 걷기 하나, 1 은 Cycle 하나, 2 는 Cycle Graph, 3 은 Project State, 4 는 그 위에
/// **Artifact 시간선**이 함께 눕는다 — Snapshot registry 와 Cycle 의 Entry/Exit,
/// 그리고 Verify 가 확정한 세계.
/// 모양이 바뀔 때마다 올린다 —
/// 그래야 앞 형식을 만났을 때 파서 오류가 아니라 **앞 형식이라고** 말할 수 있다.
pub const FORMAT: u32 = 4;

/// 명시적으로 전환한 Project의 시각 Report 저장 형식. 기본 생성은 여전히 format 4다.
pub const VISUAL_FORMAT: u32 = 5;
/// M6-A container format; read/write enabled only in the chain-core development profile.
pub const CHAIN_FORMAT: u32 = 6;
/// Chain plus visual registry; retains format-5 private-storage requirements.
pub const CHAIN_VISUAL_FORMAT: u32 = 7;
/// Chain plus the single end history (`ended_wills` with `end_result`). Read and written only by
/// a `will-end-history` build; created only by starting a new project there, never by reading or
/// running a format 4–7 project (Storage Transition Contract §3).
pub const END_HISTORY_FORMAT: u32 = 8;
/// Format 8 plus the visual registry; keeps the odd-format private-storage requirements.
pub const END_HISTORY_VISUAL_FORMAT: u32 = 9;
/// Format 8 plus the required `tracking` block (approved policy ledger, policy file sync base, management
/// events). Read and written only by a `tracking-policy` build; created only by a Monitor-approved new start
/// there (Storage Transition Contract §5, Artifact Model §3.6). No existing project is converted to it.
pub const TRACKING_FORMAT: u32 = 10;
/// Format 10 plus the visual registry; keeps the odd-format private-storage requirements.
pub const TRACKING_VISUAL_FORMAT: u32 = 11;
/// Format 8 plus each Journey's required self pool (`self`: Knowledge, Memory, Relations) and each
/// revision's self change. Read and written only by a `self-model` build; created only by starting a
/// new project there. Formats 4–11 are never converted to it (spec/proposals/Self_Knowledge_Memory_Objects_v0.2.md §9.2).
pub const SELF_FORMAT: u32 = 12;
/// Format 12 plus the visual registry; keeps the odd-format private-storage requirements.
pub const SELF_VISUAL_FORMAT: u32 = 13;
/// Format 10 plus the self pool: a tracked project started by a build with both `tracking-policy` and
/// `self-model`. One format number is one shape, so the tracked shape with a pool gets its own number
/// instead of reusing 12. Created only by a Monitor-approved new start there; nothing is converted to it.
pub const SELF_TRACKING_FORMAT: u32 = 14;
/// Format 14 plus the visual registry; keeps the odd-format private-storage requirements.
pub const SELF_TRACKING_VISUAL_FORMAT: u32 = 15;

/// The largest format this build reads. Anything above is `UnknownFormat`, before any structure
/// is interpreted, so a build that does not know a shape can never rewrite it.
pub const fn newest_known_format() -> u32 {
    if cfg!(all(feature = "self-model", feature = "tracking-policy")) {
        SELF_TRACKING_VISUAL_FORMAT
    } else if cfg!(feature = "self-model") {
        SELF_VISUAL_FORMAT
    } else if cfg!(feature = "tracking-policy") {
        TRACKING_VISUAL_FORMAT
    } else if cfg!(feature = "will-end-history") {
        END_HISTORY_VISUAL_FORMAT
    } else if cfg!(feature = "chain-core") {
        CHAIN_VISUAL_FORMAT
    } else {
        VISUAL_FORMAT
    }
}

/// The format the explicit transition of this build turns `format` into: 6 → 8 and 7 → 9 in a
/// `will-end-history` build, nothing otherwise (Storage Transition Contract §7.1). Formats 4/5,
/// adding the visual registry, 10/11 and every reverse direction have no transition.
pub const fn transition_target(format: u32) -> Option<u32> {
    if !cfg!(feature = "will-end-history") {
        return None;
    }
    match format {
        CHAIN_FORMAT => Some(END_HISTORY_FORMAT),
        CHAIN_VISUAL_FORMAT => Some(END_HISTORY_VISUAL_FORMAT),
        _ => None,
    }
}

/// Formats that carry the visual registry and therefore the private-storage contract.
pub const fn is_visual_format(format: u32) -> bool {
    matches!(format, VISUAL_FORMAT | CHAIN_VISUAL_FORMAT | END_HISTORY_VISUAL_FORMAT | TRACKING_VISUAL_FORMAT | SELF_VISUAL_FORMAT
        | SELF_TRACKING_VISUAL_FORMAT)
}

/// The format this Project is written in — **the Project's shape decides, not a setting.**
///
/// ```text
/// Cycles            4   + visual registry 5
/// Chain             6   + visual registry 7
/// Chain + history   8   + visual registry 9
/// ```
pub(crate) fn format_of(project: &Project) -> u32 {
    let visual = project.visual_state().is_some();
    #[cfg(feature = "tracking-policy")]
    if project.tracking().is_some() {
        return match (project.records_self(), visual) {
            (true, true) => SELF_TRACKING_VISUAL_FORMAT,
            (true, false) => SELF_TRACKING_FORMAT,
            (false, true) => TRACKING_VISUAL_FORMAT,
            (false, false) => TRACKING_FORMAT,
        };
    }
    if project.records_self() {
        return if visual { SELF_VISUAL_FORMAT } else { SELF_FORMAT };
    }
    match (project.current_chain().is_some(), project.records_end_results(), visual) {
        (true, true, false) => END_HISTORY_FORMAT,
        (true, true, true) => END_HISTORY_VISUAL_FORMAT,
        (true, false, false) => CHAIN_FORMAT,
        (true, false, true) => CHAIN_VISUAL_FORMAT,
        (false, _, false) => FORMAT,
        (false, _, true) => VISUAL_FORMAT,
    }
}

/// **사람에게 보일 때의 자리.** 절대 경로를 적지 않는다.
///
/// 기록은 Project 안에 살고 사람은 대개 그 안에 서 있다. 그러니 서 있는 자리에서 본 상대
/// 경로가 가장 짧으면서 정확하다 — 여기면 `.gil/state.yaml`, 위면 `../.gil/state.yaml`.
///
/// 절대 경로를 적으면 그 한 줄이 **사람의 집 이름**을 담고, 그대로 화면·기록·대화·Agent 의
/// 응답으로 옮겨 간다. 내부 I/O 는 계속 절대 경로를 쓴다 — 바뀌는 것은 **말하는 방식**뿐이다.
///
/// 상대로 만들 수 없으면(다른 볼륨 등) Project 뿌리 기준의 이름만 남긴다.
pub fn said_path(path: &Path) -> String {
    let here = std::env::current_dir().ok();
    match here.and_then(|here| relative_to(&here, path)) {
        Some(said) => said,
        // 자리를 알 수 없으면 **무엇인지**라도 말한다. 어디인지는 말하지 않는다.
        None => STATE_PATH.to_string(),
    }
}

/// Explicit display origin for a long-lived caller. No ambient cwd or chdir.
pub(crate) fn said_path_from(root: &Path, path: &Path) -> String {
    relative_to(root, path).unwrap_or_else(|| STATE_PATH.to_string())
}

/// `from` 에 서서 `to` 를 부르는 이름. 둘 다 실제 자리로 펴 놓고 견준다 —
/// macOS 의 `/var` 와 `/private/var` 처럼 같은 곳이 다른 이름을 갖기 때문이다.
fn relative_to(from: &Path, to: &Path) -> Option<String> {
    let from = fs::canonicalize(from).ok()?;
    // 대상은 아직 없을 수 있다(만들기 전에 말하는 자리도 있다). 있는 조상까지만 편다.
    let to = match fs::canonicalize(to) {
        Ok(real) => real,
        Err(_) => {
            let parent = fs::canonicalize(to.parent()?).ok()?;
            parent.join(to.file_name()?)
        }
    };

    let mut mine = from.components();
    let mut theirs = to.components();
    loop {
        let (a, b) = (mine.clone().next(), theirs.clone().next());
        match (a, b) {
            (Some(a), Some(b)) if a == b => {
                mine.next();
                theirs.next();
            }
            _ => break,
        }
    }
    let up = mine.count();
    let down: PathBuf = theirs.collect();
    let mut said = PathBuf::new();
    for _ in 0..up {
        said.push("..");
    }
    said.push(&down);
    // 같은 자리면 이름이 비어 버린다 — 그때는 부를 이름이 없다.
    match said.as_os_str().is_empty() {
        true => None,
        false => Some(said.display().to_string()),
    }
}

/// 저장소 안에서 상태가 눕는 자리.
pub const STATE_PATH: &str = ".gil/state.yaml";

/// 앞 형식이 눕던 자리. 읽지는 않고, 만나면 **말한다**.
pub const LEGACY_WALK_PATH: &str = ".gil/walk.yaml";

/// 잠금을 쥔 채로만 부를 수 있는 저장 — **CLI 가 지나는 유일한 길.**
///
/// guard 를 받지만 쓰지는 않는다. 이 인자는 **컴파일러가 검사하는 증명 의무**다 —
/// 잠금을 쥐지 않은 자리에서는 이 함수를 부를 수 없다. 잠금을 「잊지 않기로 한다」는
/// 규율은 반드시 언젠가 잊히므로, 규율 대신 타입에 맡긴다.
pub(crate) fn save_within(
    lock: &ProjectLock,
    project: &Project,
    path: impl AsRef<Path>,
) -> Result<(), StoreError> {
    let path = path.as_ref();
    let check = || lock.validate(&path.with_file_name(crate::lock::LOCK_FILE))
        .map_err(|source| StoreError::Write { path: said_path(path), source });
    check()?;
    save(project, path)?;
    check()
}

/// 잠금을 쥔 채로만 부를 수 있는 읽기. [`save_within`] 과 같은 이유로 guard 를 받는다.
pub(crate) fn load_within(
    lock: &ProjectLock,
    rules: RuleSet,
    path: impl AsRef<Path>,
) -> Result<Project, StoreError> {
    let path = path.as_ref();
    let check = || lock.validate(&path.with_file_name(crate::lock::LOCK_FILE))
        .map_err(|source| StoreError::Read { path: said_path(path), source });
    check()?;
    let project = load(rules, path)?;
    check()?;
    Ok(project)
}

/// Encode without filesystem mutation, shared by save and explicit migration.
pub(crate) fn encode(project: &Project) -> Result<Vec<u8>, StoreError> {
    project.check_chains().map_err(|err| StoreError::ChainState(err.to_string()))?;
    // The end history exists only on Chain formats; never write a shape no format number names.
    if project.records_end_results() && project.current_chain().is_none() {
        return Err(StoreError::EndHistory(crate::locale::text("store.end_history.needs_chain").into()));
    }
    let mut stored = StoredState::from(project);
    if let Some(state) = project.visual_state() {
        let graph = crate::visual_report::project::ProjectVisualGraph::new(project, &state.boundary)
            .map_err(|err| StoreError::VisualState(format!("{err:?}")))?;
        let registry = crate::visual_report::registry::codec::to_stored(&state.registry, &graph)
            .map_err(|err| StoreError::VisualState(format!("{err:?}")))?;
        stored.format = format_of(project);
        stored.visuals = Some(StoredVisualState {
            boundary: state.boundary.heads.iter()
                .map(|(owner, revision)| StoredVisualBoundary {
                    existence_ref: owner.to_string(),
                    revision: *revision,
                }).collect(),
            registry,
        });
    }
    Ok(serde_norway::to_string(&stored).map_err(StoreError::Encode)?.into_bytes())
}

/// 지금 상태를 파일에 눕힌다. 부모 디렉터리가 없으면 만든다.
/// 먼저 옆자리에 쓰고 제자리로 옮긴다.
///
/// 이 저층 함수는 프로젝트를 잠그지 않는다. GIL 명령의 직렬화는
/// [`ProjectSession`](crate::ProjectSession)이 맡는다 (Artifact Model §10.6).
pub fn save(project: &Project, path: impl AsRef<Path>) -> Result<(), StoreError> {
    let path = path.as_ref();
    let encoded = encode(project)?;
    publish(path, &encoded, project.visual_state().is_some())
}

/// Publish already encoded state bytes through the same path [`save`] uses: a temporary file
/// written and flushed to disk, then renamed over the state file. A visual-format record keeps
/// its owner-only, descriptor-relative writer. The rename is the commit point.
pub(crate) fn publish(path: &Path, encoded: &[u8], visual: bool) -> Result<(), StoreError> {
    #[cfg(any(unix, windows))]
    if visual {
        return crate::visual_report::state_file::write(path, encoded)
            .map_err(|source| StoreError::Write { path: said_path(path), source });
    }
    #[cfg(not(any(unix, windows)))]
    let _ = visual;

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| StoreError::Write {
            path: said_path(parent),
            source,
        })?;
    }

    let mut temp = OsString::from(path.as_os_str());
    temp.push(".writing");
    let temp = PathBuf::from(temp);

    // **흘려 쓰고 디스크에 밀어 넣은 뒤에** 제자리로 옮긴다. 쓰기만 하고 옮기면, 전원이
    // 끊겼을 때 이름은 새것인데 내용은 비어 있는 파일이 남는다.
    {
        let mut file = File::create(&temp).map_err(|source| StoreError::Write {
            path: said_path(&temp),
            source,
        })?;
        file.write_all(&encoded)
            .and_then(|()| file.flush())
            .and_then(|()| file.sync_all())
            .map_err(|source| StoreError::Write {
                path: said_path(&temp),
                source,
            })?;
    }
    fs::rename(&temp, path).map_err(|source| StoreError::Write {
        path: said_path(path),
        source,
    })?;
    sync_dir(path.parent())
}

/// 새 이름이 디렉터리에 실제로 새겨지도록 부모를 디스크에 밀어 넣는다.
///
/// # 이 보장의 실제 범위
///
/// Unix 에서만 한다. 그리고 macOS 의 `fsync` 는 드라이브의 쓰기 캐시까지 비우지 않는다
/// (`F_FULLFSYNC` 가 그 일을 한다) — 여기서 얻는 것은 **파일 시스템 계층까지의 내구성**이며,
/// 전원 차단 복구가 완전하다고 주장하지 않는다(Artifact Model §10.5).
#[cfg(unix)]
fn sync_dir(at: Option<&Path>) -> Result<(), StoreError> {
    let Some(at) = at.filter(|parent| !parent.as_os_str().is_empty()) else {
        return Ok(());
    };
    File::open(at)
        .and_then(|dir| dir.sync_all())
        .map_err(|source| StoreError::Write {
            path: said_path(at),
            source,
        })
}

#[cfg(not(unix))]
fn sync_dir(_at: Option<&Path>) -> Result<(), StoreError> {
    // 표준 라이브러리로 디렉터리를 fsync 할 방법이 없다. 하지 않는다.
    Ok(())
}

/// 저장 파일이 **선언한** 형식 — 로더와 같은 판별이다(YAML 전체를 `StoredFormat` 으로 읽으므로
/// 첫 줄 주석·빈 줄이 있어도 같다). `FORMAT`/`VISUAL_FORMAT` 만 `Ok` 이고, 앞 형식·미지 형식·
/// 선언 없음은 로더가 내는 것과 같은 오류다. Session 입구가 복구·정리 **전에** 이것으로 형식을
/// 가른다: 판별하지 못하면 기록을 보존한 채 거절한다(Windows 지원 계약 §4 W4 5).
pub(crate) fn declared_format(text: &str, path: &Path) -> Result<u32, StoreError> {
    let head: StoredFormat = serde_norway::from_str(text).map_err(StoreError::Decode)?;
    match head.format {
        FORMAT | VISUAL_FORMAT => Ok(head.format),
        CHAIN_FORMAT | CHAIN_VISUAL_FORMAT if cfg!(feature = "chain-core") => Ok(head.format),
        END_HISTORY_FORMAT | END_HISTORY_VISUAL_FORMAT if cfg!(feature = "will-end-history") => Ok(head.format),
        TRACKING_FORMAT | TRACKING_VISUAL_FORMAT if cfg!(feature = "tracking-policy") => Ok(head.format),
        SELF_FORMAT | SELF_VISUAL_FORMAT if cfg!(feature = "self-model") => Ok(head.format),
        SELF_TRACKING_FORMAT | SELF_TRACKING_VISUAL_FORMAT
            if cfg!(all(feature = "self-model", feature = "tracking-policy")) => Ok(head.format),
        found if found < FORMAT => Err(StoreError::PreviousFormat {
            found,
            current: FORMAT,
            path: said_path(path),
        }),
        found => Err(StoreError::UnknownFormat {
            found,
            known: newest_known_format(),
        }),
    }
}

/// 파일에서 상태를 다시 세운다.
///
/// 규칙은 파일에 없다 — [`RuleSet`] 은 언제나 `gil-spec.yaml` 에서 새로 읽어 넘긴다.
/// 문법이 바뀌면 저장된 것도 **새 문법으로** 판정받아야 하고, 파일에 넣어 두면 그러지 못한다.
///
/// [`save`] 와 마찬가지로 **프로젝트를 잠그지 않는다.** 잠근 채 읽으려면
/// [`ProjectSession::open`](crate::ProjectSession::open) 을 쓴다.
pub fn load(rules: RuleSet, path: impl AsRef<Path>) -> Result<Project, StoreError> {
    let path = path.as_ref();
    #[cfg(unix)]
    let read = crate::internal_fs::read_state(path);
    #[cfg(windows)]
    let read = crate::windows_fs::read_state(path);
    #[cfg(not(any(unix, windows)))]
    let read = fs::read_to_string(path);
    let text = read.map_err(|source| match source.kind() {
        io::ErrorKind::NotFound => StoreError::NotFound {
            path: said_path(path),
        },
        _ => StoreError::Read {
            path: said_path(path),
            source,
        },
    })?;
    load_text(rules, &text, path)
}

/// [`load`] on state bytes the caller already read: the same format gate, structure, invariants
/// and object check, without a second read of `path` (which only names the record and its
/// `.gil` folder). The explicit format transition validates its candidate through this.
pub(crate) fn load_text(rules: RuleSet, text: &str, path: &Path) -> Result<Project, StoreError> {
    // **형식을 먼저 읽는다.** 구조를 통째로 해석한 뒤에 보면, 모양이 바뀐 앞 형식은
    // "앞 형식이다" 가 아니라 파서 오류로 도착한다 — 사람이 무엇을 해야 할지 모른다.
    declared_format(text, path)?;

    let stored: StoredState = serde_norway::from_str(text).map_err(StoreError::Decode)?;
    let project = stored.into_project(rules)?;

    // **구조가 맞물린 뒤에 객체를 본다.** registry 가 깨진 채로 디스크를 뒤지면 잘못된
    // 자리를 열어 보게 된다.
    if let Some(gil) = path.parent() {
        verify_manifests(&project, &ObjectStore::for_project(gil, &project))?;
        // 형식 10/11: 원문 객체·엔진·모든 보관 세계의 범위, 그리고 Monitor 승인 응답과의 연결.
        #[cfg(all(feature = "tracking-policy", unix))]
        if let Some(tracking) = project.tracking() {
            tracking.check_objects(&ObjectStore::for_project(gil, &project), project.chains(), project.artifacts())
                .map_err(|e| StoreError::Tracking(e.to_string()))?;
            // P1 은 시작 준비 기록의, P2 이후는 범위 변경 제안 기록의 정확히 하나의 Monitor 승인 응답에 묶여 있다(§5.1).
            let start = tracking.ledger().policies().first().expect("이 모양의 원장에는 P1 이 있다");
            crate::start_prep::verify_started_approval(gil, start).map_err(StoreError::Tracking)?;
            let standing = tracking.standing(project.chains(), project.artifacts())
                .map_err(|e| StoreError::Tracking(e.to_string()))?;
            crate::scope_change::verify_approvals(gil, tracking, &standing).map_err(StoreError::Tracking)?;
        }
    }
    #[cfg(all(feature = "tracking-policy", not(unix)))]
    if project.tracking().is_some() { return Err(StoreError::Tracking("unsupported OS".into())); }
    Ok(project)
}

/// registry 가 가리키는 **manifest 객체**가 실재하고 제 주소와 맞는지 본다.
///
/// # blob 까지 매번 훑지 않는다
///
/// manifest 하나를 읽는 비용은 세계의 크기에 비례하지만, blob 전수 해시는 **프로젝트 전체를
/// 다시 읽는 일**이다. `gil status` 한 번이 그것을 하면 도구를 못 쓴다.
///
/// 그래서 이 함수가 보장하는 것은 「세계의 목록이 온전하다」까지다. blob 하나가 밖에서
/// 손상된 것을 매 load 가 반드시 발견한다고 **주장하지 않는다**(Artifact Model §14).
/// 그것은 실제로 그 바이트를 쓰는 자리 — capture 의 공유와 훗날의 restore — 에서 걸린다.
fn verify_manifests(project: &Project, store: &ObjectStore) -> Result<(), StoreError> {
    for record in project.artifacts().records() {
        store
            .read_manifest(record.manifest())
            .map_err(|source| StoreError::Manifest {
                world: record.id(),
                address: record.manifest().hex(),
                said: source.to_string(),
            })?;
    }
    Ok(())
}

/// typed reference 하나를 읽는다. 무엇의 자리였는지를 함께 말한다.
fn read_ref<T: std::str::FromStr<Err = RefSyntaxError>>(
    text: &str,
    field: &'static str,
) -> Result<T, StoreError> {
    text.parse().map_err(|source| StoreError::BadRef {
        field,
        value: text.to_string(),
        source,
    })
}

/// 있으면 읽고 없으면 그대로 없다.
fn read_opt_ref<T: std::str::FromStr<Err = RefSyntaxError>>(
    text: &Option<String>,
    field: &'static str,
) -> Result<Option<T>, StoreError> {
    match text {
        Some(text) => read_ref(text, field).map(Some),
        None => Ok(None),
    }
}

impl StoredState {
    /// 읽어 온 값으로 프로젝트를 다시 세운다.
    ///
    /// 두 축을 각자 세운 뒤 [`Project::restore`] 가 **서로 맞물리는지**를 잰다.
    fn into_project(self, rules: RuleSet) -> Result<Project, StoreError> {
        if is_visual_format(self.format) != self.visuals.is_some() {
            return Err(StoreError::VisualState(crate::locale::text("store.visual_registry_mismatch").into()));
        }
        // **One format number is one shape.** Formats 8/9 carry `ended_wills` and never
        // `done_wills`; formats 4–7 the reverse. A mixed or missing list is refused here, before
        // any record is interpreted, so neither shape can be read as the other.
        //
        // A key is judged by its **presence**, not by its value: `done_wills: null` in format 8 is
        // still the forbidden key, and so is `ended_wills: null` in format 4–7. The list the format
        // requires must be present and must be a list — absent or `null` is refused alike.
        let end_history = matches!(self.format, END_HISTORY_FORMAT | END_HISTORY_VISUAL_FORMAT | TRACKING_FORMAT | TRACKING_VISUAL_FORMAT
            | SELF_FORMAT | SELF_VISUAL_FORMAT | SELF_TRACKING_FORMAT | SELF_TRACKING_VISUAL_FORMAT);
        // **12–15 ↔ `self`.** Every Journey carries a self pool in 12–15, and none does anywhere else;
        // a self change on a revision exists only where the pool does.
        #[cfg(feature = "self-model")]
        {
            let wants = matches!(self.format, SELF_FORMAT | SELF_VISUAL_FORMAT | SELF_TRACKING_FORMAT | SELF_TRACKING_VISUAL_FORMAT);
            for (name, existence) in &self.existences {
                let changes = existence.journey.revisions.values().any(|r| r.self_change.is_some());
                if existence.journey.self_pool.is_some() != wants || (!wants && changes) {
                    return Err(StoreError::SelfPool(crate::tr!("store.self_pool.shape", existence = name, format = self.format)));
                }
            }
        }
        // **10/11 ↔ `tracking`.** The block is required in 10/11 and exists nowhere else.
        #[cfg(feature = "tracking-policy")]
        let tracking = {
            let wants = matches!(self.format, TRACKING_FORMAT | TRACKING_VISUAL_FORMAT | SELF_TRACKING_FORMAT | SELF_TRACKING_VISUAL_FORMAT);
            match (wants, self.tracking) {
                (true, Some(stored)) => Some(crate::artifact::TrackingState::from_stored(stored)
                    .map_err(|e| StoreError::Tracking(e.to_string()))?),
                (false, None) => None,
                (true, None) => return Err(StoreError::Tracking(crate::locale::text("store.tracking.missing").into())),
                (false, Some(_)) => return Err(StoreError::Tracking(crate::locale::text("store.tracking.forbidden").into())),
            }
        };
        for (name, existence) in &self.existences {
            let journey = &existence.journey;
            let (required, forbidden) = match end_history {
                true => (journey.ended_wills.as_ref().map(Option::is_some), journey.done_wills.is_some()),
                false => (journey.done_wills.as_ref().map(Option::is_some), journey.ended_wills.is_some()),
            };
            if forbidden || required != Some(true) {
                let expected = if end_history { "ended_wills" } else { "done_wills" };
                return Err(StoreError::EndHistory(crate::tr!("store.end_history.shape",
                    existence = name, format = self.format, expected = expected)));
            }
        }
        let world = match (self.format, self.cycles, self.chains) {
            (CHAIN_FORMAT | CHAIN_VISUAL_FORMAT | END_HISTORY_FORMAT | END_HISTORY_VISUAL_FORMAT
                | TRACKING_FORMAT | TRACKING_VISUAL_FORMAT | SELF_FORMAT | SELF_VISUAL_FORMAT
                | SELF_TRACKING_FORMAT | SELF_TRACKING_VISUAL_FORMAT, None, Some(stored)) => {
                if stored.nodes.is_empty() || stored.next_id as usize != stored.nodes.len() + 1
                    || stored.current != format!("chain:C{}", stored.nodes.len()) {
                    return Err(StoreError::ChainState("serial Chain Current and allocator disagree".into()));
                }
                let mut chains = Vec::new();
                for node in stored.nodes {
                    if !matches!(node.state.as_str(), "open" | "closed")
                        || (node.state == "closed") != node.report.is_some()
                        || (node.state == "closed") != node.exit_snapshot_ref.is_some()
                        || (node.state == "closed") != node.journey_ref.is_some() {
                        return Err(StoreError::ChainState("Chain state, Report, Journey and Exit must agree".into()));
                    }
                    let cycles = Cycles::restore(rules.clone().for_chain(), node.cycles.into_state()?).map_err(StoreError::NotValid)?;
                    let mut chain = crate::Chain::restore(
                        read_ref(&format!("chain:{}", node.id), "chains.nodes.id")?,
                        read_ref(&node.existence_ref, "chains.nodes.existence_ref")?,
                        read_ref(&node.entry_snapshot_ref, "chains.nodes.entry_snapshot_ref")?,
                        read_opt_ref(&node.parent_chain_ref, "chains.nodes.parent_chain_ref")?, cycles);
                    chain.approved_plan = node.approved_plan;
                    if let Some(report) = node.report {
                        chain.close(report.into_iter().collect()).map_err(|e| StoreError::ChainState(e.to_string()))?;
                    }
                    if chain.exit_snapshot() != read_opt_ref(&node.exit_snapshot_ref, "chains.nodes.exit_snapshot_ref")?
                        || chain.journey() != read_opt_ref(&node.journey_ref, "chains.nodes.journey_ref")? {
                        return Err(StoreError::ChainState("Chain Exit or Journey disagrees with its Closing Interview".into()));
                    }
                    chains.push(chain);
                }
                crate::project::WorldGraph::Chains(chains)
            }
            (FORMAT | VISUAL_FORMAT, Some(stored), None) =>
                crate::project::WorldGraph::Legacy(Cycles::restore(rules, stored.into_state()?).map_err(StoreError::NotValid)?),
            _ => return Err(StoreError::ChainState("format and containment disagree; orphan graphs are refused".into())),
        };
        let visuals = self.visuals;
        let artifacts = self.artifacts.into_registry()?;

        let current: ExistenceRef = read_ref(&self.current_existence_ref, "current_existence_ref")?;

        let mut existences = BTreeMap::new();
        for (name, stored) in self.existences {
            let id: ExistenceRef = read_ref(&format!("existence:{name}"), "existences.<name>")?;
            existences.insert(id.number(), stored.into_existence(id)?);
        }

        let mut states = BTreeMap::new();
        for name in self.existence_states.into_keys() {
            let id: StateRef = read_ref(&format!("state:{name}"), "existence_states.<name>")?;
            states.insert(id.number(), ExistenceState);
        }

        // 형식 10/11 은 추적 기록을 붙인 채로 복원한다 — Entry 규칙(공유 계약 §6.2)을 그 기록의 검사가 잰다.
        #[cfg(feature = "tracking-policy")]
        let mut project = match tracking {
            Some(tracking) => Project::restore_tracked(world, existences, states, current, self.next_will_id, artifacts,
                end_history, tracking)
                .map_err(StoreError::NotWhole)?
                .map_err(|e| StoreError::Tracking(e.to_string()))?,
            None => Project::restore(world, existences, states, current, self.next_will_id, artifacts, end_history)
                .map_err(StoreError::NotWhole)?,
        };
        #[cfg(not(feature = "tracking-policy"))]
        let mut project = Project::restore(
            world,
            existences,
            states,
            current,
            self.next_will_id,
            artifacts,
            end_history,
        )
        .map_err(StoreError::NotWhole)?;
        if let Some(visuals) = visuals {
            use crate::visual_report::project::{MigrationBoundary, ProjectVisualGraph, VisualState};
            let mut heads = BTreeMap::new();
            for entry in visuals.boundary {
                let owner = read_ref(&entry.existence_ref, "visuals.boundary.existence_ref")?;
                if heads.insert(owner, entry.revision).is_some() {
                    return Err(StoreError::VisualState(crate::locale::text("store.duplicate_migration_boundary").into()));
                }
            }
            let boundary = MigrationBoundary { heads };
            let graph = ProjectVisualGraph::new(&project, &boundary)
                .map_err(|err| StoreError::VisualState(format!("{err:?}")))?;
            let registry = crate::visual_report::registry::codec::from_stored(visuals.registry, &graph)
                .map_err(|err| StoreError::VisualState(format!("{err:?}")))?;
            project.visual_state = Some(VisualState { boundary, registry });
        }
        Ok(project)
    }
}

impl StoredArtifacts {
    /// 읽어 온 값으로 registry 를 다시 세운다 — **구조부터 잰다.**
    ///
    /// 객체가 창고에 실재하는지는 여기서 보지 않는다. 그것은 I/O 라
    /// [`verify_manifests`] 가 따로 지고, 순서는 **구조 → 객체**다. 구조가 깨진 registry 를
    /// 들고 디스크를 뒤지는 것은 잘못된 자리를 열어 보는 일이다.
    fn into_registry(self) -> Result<SnapshotRegistry, StoreError> {
        let mut records = Vec::with_capacity(self.snapshots.len());
        for snapshot in self.snapshots {
            let id: SnapshotRef = read_ref(&format!("snapshot:{}", snapshot.id), "snapshots.id")?;
            records.push((id.number(), snapshot.manifest.into_address()?));
        }
        SnapshotRegistry::restore(self.next_snapshot_id, records).map_err(StoreError::Registry)
    }
}

impl StoredManifest {
    fn into_address(self) -> Result<ManifestAddress, StoreError> {
        // **소문자 canonical hex 만 받는다.** 대문자를 받아 주면 같은 세계가 두 글자꼴을
        // 갖고, 그러면 파일을 비교해 같은지 묻는 일이 문자열 규칙에 의존하게 된다.
        if !self
            .digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(StoreError::DigestNotCanonical {
                value: self.digest,
            });
        }
        let bytes = decode_hex(&self.digest).ok_or_else(|| StoreError::DigestNotCanonical {
            value: self.digest.clone(),
        })?;
        ManifestAddress::from_parts(&self.algorithm, &bytes).map_err(StoreError::Registry)
    }
}

/// 소문자 16진수를 바이트로. 길이가 홀수면 `None`.
fn decode_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).ok())
        .collect()
}

impl StoredExistence {
    fn into_existence(self, id: ExistenceRef) -> Result<Existence, StoreError> {
        let current: JourneyRef = read_ref(&self.current_journey_ref, "current_journey_ref")?;

        let active = match self.journey.active_will {
            Some(will) => Some(will.into_will()?),
            None => None,
        };
        // The shape was matched against the format before this point: exactly one list is here.
        let mut ended = Vec::new();
        for will in self.journey.done_wills.flatten().into_iter().flatten() {
            // Formats 4–7: a closed promise was always an achieved one. That is the format's
            // meaning, carried here unchanged — nothing is reclassified from Report text.
            ended.push(EndedWill::restore(will.into_will()?, EndResult::Achieved));
        }
        for record in self.journey.ended_wills.flatten().into_iter().flatten() {
            let result = record.end_result.into();
            ended.push(EndedWill::restore(record.into_will()?, result));
        }

        let mut revisions = BTreeMap::new();
        #[cfg(feature = "self-model")]
        let mut changes = BTreeMap::new();
        for (name, stored) in self.journey.revisions {
            // 판의 이름은 그 Journey 안에서만 뜻이 있다 — 소유자를 붙여 읽는다.
            let named: JourneyRef = read_ref(&format!("journey:{}@{name}", id.id()), "revisions.<name>")?;
            #[cfg(feature = "self-model")]
            if let Some(change) = &stored.self_change {
                changes.insert(named.revision(), change.to_change()?);
            }
            revisions.insert(named.revision(), stored.into_revision()?);
        }
        #[cfg_attr(not(feature = "self-model"), allow(unused_mut))]
        let mut journey = Journey::restore(active, ended, revisions);
        #[cfg(feature = "self-model")]
        if let Some(pool) = self.journey.self_pool {
            let record = pool.into_record(changes)?;
            record.check().map_err(|why| StoreError::SelfPool(crate::tr!("store.self_pool.invalid", existence = id, why = why)))?;
            // The heads each revision names are the newest items recorded up to it.
            for (number, revision) in journey.revisions() {
                let upto = record.until(number);
                if (revision.knowledge_head(), revision.memory_head(), revision.relations_head()) != upto.heads() {
                    return Err(StoreError::SelfPool(crate::tr!("store.self_pool.heads", existence = id, revision = number)));
                }
            }
            journey.set_self_record(Some(record));
        }
        Ok(Existence::restore(id, current, journey))
    }
}

impl StoredWill {
    fn into_will(self) -> Result<Will, StoreError> {
        Ok(Will::restore(
            // 객체 자신의 이름은 bare 로 실린다 — 읽을 때 종류를 붙여 준다.
            read_ref(&format!("will:{}", self.id), "will.id")?,
            read_ref(&self.existence_ref, "will.existence_ref")?,
            read_ref(&self.target_node_ref, "will.target_node_ref")?,
            self.objective,
            self.next_action,
            self.done_when,
        ))
    }
}

impl StoredEndedWill {
    fn into_will(self) -> Result<Will, StoreError> {
        StoredWill {
            id: self.id,
            existence_ref: self.existence_ref,
            target_node_ref: self.target_node_ref,
            objective: self.objective,
            next_action: self.next_action,
            done_when: self.done_when,
        }
        .into_will()
    }
}

impl From<&EndedWill> for StoredEndedWill {
    fn from(ended: &EndedWill) -> Self {
        let will = StoredWill::from(ended.will());
        StoredEndedWill {
            id: will.id,
            existence_ref: will.existence_ref,
            target_node_ref: will.target_node_ref,
            objective: will.objective,
            next_action: will.next_action,
            done_when: will.done_when,
            end_result: ended.result().into(),
        }
    }
}

impl From<StoredEndResult> for EndResult {
    fn from(result: StoredEndResult) -> Self {
        match result {
            StoredEndResult::Achieved => EndResult::Achieved,
            StoredEndResult::Unachieved => EndResult::Unachieved,
        }
    }
}

impl From<EndResult> for StoredEndResult {
    fn from(result: EndResult) -> Self {
        match result {
            EndResult::Achieved => StoredEndResult::Achieved,
            EndResult::Unachieved => StoredEndResult::Unachieved,
        }
    }
}

impl From<&Will> for StoredWill {
    fn from(will: &Will) -> Self {
        StoredWill {
            id: will.id().id(),
            existence_ref: will.existence().to_string(),
            target_node_ref: will.target().to_string(),
            objective: will.objective().to_string(),
            next_action: will.next_action().to_string(),
            done_when: will.done_when().to_string(),
        }
    }
}

impl StoredRevision {
    fn into_revision(self) -> Result<Revision, StoreError> {
        // **비울 수 없는 자리다.** Existence 가 있는데 State 가 없는 상태는 없다.
        let Some(state) = self.existence_state_ref else {
            return Err(StoreError::JourneyWithoutState);
        };
        Ok(Revision::restore(
            read_ref(&state, "existence_state_ref")?,
            read_opt_ref::<KnowledgeRef>(&self.knowledge_head_ref, "knowledge_head_ref")?,
            read_opt_ref::<MemoryRef>(&self.memory_head_ref, "memory_head_ref")?,
            read_opt_ref::<RelationRef>(&self.relations_head_ref, "relations_head_ref")?,
            read_opt_ref::<WillRef>(&self.will_head_ref, "will_head_ref")?,
        ))
    }
}

/// 형식 번호만 먼저 보는 눈.
///
/// 나머지 칸은 일부러 **모른 척한다** — 모양이 어떻게 바뀌었든 번호는 읽혀야 한다.
#[derive(Debug, Deserialize)]
struct StoredFormat {
    format: u32,
}

/// 디스크에 눕는 상태의 꼴. **저장만 아는 모양이다.**
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredState {
    /// 첫 줄에 온다 — 파일이 제 형식을 스스로 밝히게.
    format: u32,
    /// **프로젝트 전체의** Will 이름 발급기. Existence 가 달라도 이름을 나눠 쓰지 않는다
    /// (Node Model §2.1). 그래서 Journey 안이 아니라 뿌리에 있다.
    next_will_id: u32,
    /// 지금 행동하는 존재. `existence:X1` 꼴의 typed reference 다.
    current_existence_ref: String,
    /// 프로젝트 안에서 지속되는 행동 주체들. 이름은 bare(`X1`) 로 적는다 —
    /// **제 이름은 bare, 남을 가리키는 자리만 종류를 지닌다**(Node Model §2.1).
    existences: BTreeMap<String, StoredExistence>,
    /// 그들의 State 객체들. 지금은 내용이 없다.
    existence_states: BTreeMap<String, StoredExistenceState>,
    /// **이 프로젝트가 이름 붙인 Artifact 세계들.**
    ///
    /// 파일 목록도 blob 도 여기 없다 — `.gil/artifacts/` 의 content-addressed 창고가
    /// 그것을 지고, 여기 눕는 것은 **이름과 그 세계의 manifest 주소**뿐이다.
    artifacts: StoredArtifacts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cycles: Option<StoredCycles>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chains: Option<StoredChains>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    visuals: Option<StoredVisualState>,
    /// 형식 10/11 의 필수 블록. 다른 형식에는 없다 — 이 칸이 없는 빌드는 모르는 칸으로 거절한다.
    #[cfg(feature = "tracking-policy")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tracking: Option<crate::artifact::StoredTracking>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredChains {
    current: String,
    next_id: u32,
    nodes: Vec<StoredChain>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredChain {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    approved_plan: Option<crate::approved_plan::PlanState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    journey_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    report: Option<BTreeMap<String, String>>,
    id: String,
    existence_ref: String,
    state: String,
    parent_chain_ref: Option<String>,
    entry_snapshot_ref: String,
    exit_snapshot_ref: Option<String>,
    cycles: StoredCycles,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredVisualState {
    boundary: Vec<StoredVisualBoundary>,
    registry: crate::visual_report::registry::codec::StoredRegistry,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredVisualBoundary {
    existence_ref: String,
    revision: u32,
}

/// Snapshot registry 가 눕는 꼴.
#[derive(Debug, Serialize, Deserialize)]
struct StoredArtifacts {
    /// 다음에 발급될 Snapshot 이름의 수. `next_will_id` 와 같은 관례다.
    next_snapshot_id: u32,
    /// 이름 오름차순. 빈틈이 없다.
    snapshots: Vec<StoredSnapshot>,
}

/// 이름 하나와 그것이 가리키는 세계.
#[derive(Debug, Serialize, Deserialize)]
struct StoredSnapshot {
    /// **제 이름은 bare** — `A1`. 남을 가리키는 자리만 `snapshot:A1` 로 종류를 지닌다
    /// (Node Model §2.1).
    id: String,
    manifest: StoredManifest,
}

/// manifest 객체의 **내부 주소**. 공개 `SnapshotRef` 가 아니다.
#[derive(Debug, Serialize, Deserialize)]
struct StoredManifest {
    algorithm: String,
    /// 소문자 canonical 16진수.
    digest: String,
}

/// 지속적 Existence 하나.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredExistence {
    current_journey_ref: String,
    journey: StoredJourney,
}

/// Journey — 판들과, 아직 짓지 않은 Will 의 자리.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredJourney {
    /// 지금 하려는 하나의 행동. **inline 객체다** — Done 이 되기 전에 별도 object store 를
    /// 만들지 않는다(Will Model §4).
    active_will: Option<StoredWill>,
    /// 끝낸 행동들, 끝낸 순서대로. **ref 목록이 아니라 객체 목록이다.**
    ///
    /// **형식 4–7 의 꼴이다.** 그 형식에서는 반드시 있고(비어 있어도 `[]` 로 적힌다),
    /// 형식 8 이상에서는 있으면 거절한다. `Option` 인 것은 「없어도 된다」가 아니라 두 꼴을
    /// 한 타입으로 읽고 **형식과 어긋난 쪽을 GIL 의 말로 거절하기** 위해서다.
    ///
    /// The outer `Option` is the key's presence and the inner one its value, so an explicit `null`
    /// is a present key (`Some(None)`) — never read as an absent one.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    done_wills: Option<Option<Vec<StoredWill>>>,
    /// 끝난 행동들의 단일 종료 이력 — **형식 8 이상의 꼴이다.** `done_wills` 를 대체하며
    /// 두 목록이 함께 있는 꼴은 없다(Storage Transition Contract §4.1).
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    ended_wills: Option<Option<Vec<StoredEndedWill>>>,
    revisions: BTreeMap<String, StoredRevision>,
    /// The self pool — formats 12–15 only, required there.
    #[cfg(feature = "self-model")]
    #[serde(rename = "self", default, skip_serializing_if = "Option::is_none")]
    self_pool: Option<self_store::StoredSelfPool>,
}

/// A present key — its value `null` included — becomes `Some(_)`; only an absent key takes the
/// `#[serde(default)]` `None`. The shape check reads presence from the outer `Option`.
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(deserializer).map(Some)
}

/// 끝난 행동 하나 — 원래 약속 그대로, 그리고 `end_result`.
///
/// 칸의 이름과 순서는 [`StoredWill`] 과 같고 끝에 결과 하나가 더 온다. **사유 칸이 없다** —
/// 왜 하지 못했는지는 대상 자리의 Report 원문에 있다. `report_ref`·`journey_ref` 도 없다:
/// 대상 자리의 `journey_ref` 판이 이 기록을 머리로 가리키고, 그 둘을 load 가 양쪽에서 잰다.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredEndedWill {
    id: String,
    existence_ref: String,
    target_node_ref: String,
    objective: String,
    next_action: String,
    done_when: String,
    /// 필수다. `achieved`·`unachieved` 밖의 값과 빠진 칸은 읽기에서 거절된다.
    end_result: StoredEndResult,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StoredEndResult {
    Achieved,
    Unachieved,
}

/// 행동 한 단위.
///
/// `id` 는 bare(`W1`), 남을 가리키는 칸은 종류를 지닌다(`existence:X1` · `step:C1/S1`).
/// **status 칸이 없다** — Active 인지 Done 인지는 이 객체가 어느 자리에 실렸는가가 말한다.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredWill {
    id: String,
    existence_ref: String,
    target_node_ref: String,
    objective: String,
    next_action: String,
    done_when: String,
}

/// Journey 의 한 판.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredRevision {
    /// **비울 수 없는 자리.** `Option` 인 것은 비어 있어도 읽히게 하려는 것이 아니라,
    /// 비었다고 **말해 주기** 위해서다 — serde 오류가 아니라 GIL 의 말로 거절한다.
    existence_state_ref: Option<String>,
    knowledge_head_ref: Option<String>,
    memory_head_ref: Option<String>,
    relations_head_ref: Option<String>,
    will_head_ref: Option<String>,
    /// What this revision's close changed in the self pool — formats 12–15 only.
    #[cfg(feature = "self-model")]
    #[serde(rename = "self", default, skip_serializing_if = "Option::is_none")]
    self_change: Option<self_store::StoredChange>,
}

/// Existence State 하나 — 내용이 없다.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredExistenceState {}

/// Cycle Graph 하나.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredCycles {
    next_id: u32,
    current: u32,
    /// **format 4 의 선택적 전이 상태** — 되돌아왔고 아직 새 Cycle 을 열지 않았다.
    ///
    /// 새 영구 객체의 schema 가 아니라 두 명령 사이의 일시적인 Graph 전이라, format 번호를
    /// 올리지 않고 4 안에 둔다(Storage Model §3.1).
    ///
    /// - 칸이 **없으면** pending 없음 — 앞서 저장된 format 4 파일이 근거 손실 없이 읽힌다.
    /// - pending 이 없으면 **쓰지 않는다** — 없는 상태에 이름을 주지 않는다.
    /// - 값은 Graph 안의 bare Cycle 이름 하나다. `parent`·`current`·`steps.pending_revisit`
    ///   와 같은 규율이고, typed `cycle:C3` 는 Report 와 오류 표면의 어휘다.
    ///
    /// 이 칸 하나가 format 4 를 임의 mapping 으로 바꾸지는 않는다 — `deny_unknown_fields`
    /// 는 그대로라 **모르는 다른 칸은 계속 거절한다.**
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending_cycle_revisit: Option<u32>,
    nodes: Vec<StoredCycle>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredCycle {
    id: u32,
    /// 이 Cycle 을 연 존재. Open 시 고정된다.
    existence_ref: String,
    /// 이 Cycle 을 닫은 Journey 판. 컨테이너 Close 는 새 판을 만들지 않고 **그때의
    /// current 판**을 provenance 로 적는다.
    journey_ref: Option<String>,
    /// 읽기는 [`CycleKind`] 가 이미 아는 이름으로 하고, 쓰기만 여기서 한다.
    #[serde(serialize_with = "write_cycle_kind")]
    kind: CycleKind,
    status: StoredStatus,
    parent: Option<u32>,
    /// **어느 실패에서 갈라져 났는가.** 되돌아온 뒤 난 첫 Cycle 에만 있다.
    ///
    /// `parent` 와 같은 저장 표현(숫자 Cycle ID)이지만 **뜻이 다르다.** 계보는 `parent` 만
    /// 따라가고, 이 값은 갈래의 출처다. 되살릴 때 그 구조적 관계를 다시 검사한다.
    revisit_from: Option<u32>,
    /// 이 Cycle 을 연 전이가 출발한 세계. **모든 Cycle 에 있다**(Artifact Model §7.1).
    entry_snapshot_ref: String,
    /// 닫히며 확정한 세계. 열려 있는 동안은 `null` 이다.
    exit_snapshot_ref: Option<String>,
    report: Option<BTreeMap<String, String>>,
    steps: StoredWalk,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredWalk {
    next_id: u32,
    current: Option<u32>,
    pending_revisit: Option<u32>,
    nodes: Vec<StoredNode>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredNode {
    id: u32,
    #[serde(serialize_with = "write_kind")]
    kind: NodeKind,
    parent: Option<u32>,
    revisit_from: Option<u32>,
    status: StoredStatus,
    /// 이 Step 을 연 존재. Open 시 고정된다.
    existence_ref: String,
    /// 이 Step 을 닫은 Journey 판. 열려 있는 동안은 비어 있다.
    journey_ref: Option<String>,
    /// **닫힌 Verify 가 확정한 세계.** `snapshot:A1` 꼴의 typed reference 다.
    ///
    /// Verify 이외의 Kind 에는 없고, 열린 Verify 에도 없다. Report 의 칸이 아니라 Node 의
    /// 구조 필드라 여기 따로 눕는다(Artifact Model §7.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    snapshot_ref: Option<String>,
    report: Option<BTreeMap<String, String>>,
}

/// 상태는 디스크에서도 **적힌 것**이다 — Report 가 있는지로 되계산하지 않는다.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StoredStatus {
    Open,
    Closed,
}

fn write_kind<S: Serializer>(kind: &NodeKind, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(kind.as_str())
}

fn write_cycle_kind<S: Serializer>(kind: &CycleKind, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(kind.as_str())
}

fn write_report(report: &Report) -> BTreeMap<String, String> {
    report
        .field_names()
        .map(|name| {
            let value = report.get(name).expect("방금 이름을 받아 온 칸이다");
            (name.to_string(), value.to_string())
        })
        .collect()
}

impl From<&Project> for StoredState {
    fn from(project: &Project) -> Self {
        let (cycles, existences, states, current) = project.parts();
        StoredState {
            // The visual registry, when present, is attached by `encode`; the number is the same.
            format: format_of(project),
            chains: project.current_chain().map(|chain| StoredChains {
                current: chain.id().to_string(), next_id: chain.id().number() + 1,
                nodes: project.chains().iter().map(|chain| StoredChain {
                    approved_plan: chain.approved_plan.clone(),
                    id: chain.id().id(), existence_ref: chain.existence().to_string(),
                    state: if chain.is_closed() { "closed" } else { "open" }.into(), parent_chain_ref: chain.parent().map(|id| id.to_string()),
                    report: chain.report().map(write_report), journey_ref: chain.journey().map(|id| id.to_string()),
                    entry_snapshot_ref: chain.entry_snapshot().to_string(), exit_snapshot_ref: chain.exit_snapshot().map(|id| id.to_string()),
                    cycles: StoredCycles::from(chain.cycles()),
                }).collect(),
            }),
            visuals: None,
            #[cfg(feature = "tracking-policy")]
            tracking: project.tracking().map(crate::artifact::TrackingState::to_stored),
            next_will_id: project.next_will_id(),
            current_existence_ref: current.to_string(),
            existences: existences
                .values()
                .map(|existence| (existence.id().id(), StoredExistence::of(existence, project.records_end_results())))
                .collect(),
            artifacts: StoredArtifacts {
                next_snapshot_id: project.artifacts().next_id(),
                snapshots: project
                    .artifacts()
                    .records()
                    .iter()
                    .map(|record| StoredSnapshot {
                        id: record.id().id(),
                        manifest: StoredManifest {
                            algorithm: record.manifest().algorithm_name().to_string(),
                            digest: record.manifest().hex(),
                        },
                    })
                    .collect(),
            },
            existence_states: states
                .keys()
                .map(|number| {
                    let id = StateRef::new(*number).expect("발급된 State 이름은 reference 가 된다");
                    (id.id(), StoredExistenceState {})
                })
                .collect(),
            cycles: if project.current_chain().is_none() { Some(StoredCycles::from(cycles)) } else { None },
        }
    }
}

impl From<&Cycles> for StoredCycles {
    fn from(cycles: &Cycles) -> Self {
        Self { next_id: cycles.next_name(), current: cycles.current_id().raw(),
            pending_cycle_revisit: cycles.pending_revisit().map(CycleId::raw),
            nodes: cycles.nodes().iter().map(StoredCycle::from).collect() }
    }
}

impl StoredExistence {
    /// `end_history` 가 꼴을 고른다 — 형식 8 이상은 `ended_wills`, 그 밖은 `done_wills`.
    ///
    /// 형식 4–7 의 이력은 전부 달성이다(미달성 닫기는 그 형식에서 거절되고, 읽을 때도
    /// 거절된다). 그래서 결과를 떼고 약속만 적어도 잃는 것이 없고, **이전과 같은 바이트**가
    /// 나온다.
    fn of(existence: &Existence, end_history: bool) -> Self {
        let ended = existence.journey().ended_wills();
        StoredExistence {
            current_journey_ref: existence.current_journey().to_string(),
            journey: StoredJourney {
                active_will: existence.journey().active_will().map(StoredWill::from),
                done_wills: (!end_history)
                    .then(|| Some(ended.iter().map(|ended| StoredWill::from(ended.will())).collect())),
                ended_wills: end_history
                    .then(|| Some(ended.iter().map(StoredEndedWill::from).collect())),
                revisions: existence
                    .journey()
                    .revisions()
                    .map(|(number, revision)| {
                        // 판의 이름은 그 Journey 안에서만 뜻이 있으므로 bare 로 적는다.
                        // 글자를 여기 옮겨 적지 않는다 — reference 타입이 이미 그것을 안다.
                        let name = format!("{}{number}", JourneyRef::LETTER);
                        let stored = StoredRevision {
                            existence_state_ref: Some(revision.existence_state().to_string()),
                            knowledge_head_ref: revision.knowledge_head().map(|h| h.to_string()),
                            memory_head_ref: revision.memory_head().map(|h| h.to_string()),
                            relations_head_ref: revision.relations_head().map(|h| h.to_string()),
                            will_head_ref: revision.will_head().map(|h| h.to_string()),
                            #[cfg(feature = "self-model")]
                            self_change: existence.journey().self_record()
                                .and_then(|record| record.change(number))
                                .map(self_store::StoredChange::from),
                        };
                        (name, stored)
                    })
                    .collect(),
                #[cfg(feature = "self-model")]
                self_pool: existence.journey().self_record().map(self_store::StoredSelfPool::from),
            },
        }
    }
}

impl From<&crate::cycle::Cycle> for StoredCycle {
    fn from(cycle: &crate::cycle::Cycle) -> Self {
        let walk = cycle.steps();
        StoredCycle {
            id: cycle.id().raw(),
            existence_ref: cycle.existence().to_string(),
            journey_ref: cycle.journey().map(|journey| journey.to_string()),
            kind: cycle.kind(),
            status: cycle.status().into(),
            parent: cycle.parent().map(CycleId::raw),
            revisit_from: cycle.revisit_from().map(CycleId::raw),
            entry_snapshot_ref: cycle.entry_snapshot().to_string(),
            exit_snapshot_ref: cycle.exit_snapshot().map(|world| world.to_string()),
            report: cycle.report().map(write_report),
            steps: StoredWalk {
                next_id: walk.next_id(),
                current: walk.current().map(NodeId::raw),
                pending_revisit: walk.pending_revisit().map(NodeId::raw),
                nodes: walk.nodes().iter().map(StoredNode::from).collect(),
            },
        }
    }
}

impl StoredCycles {
    fn into_state(self) -> Result<CyclesState, StoreError> {
        let mut nodes = Vec::with_capacity(self.nodes.len());
        for cycle in self.nodes {
            nodes.push(cycle.into_state()?);
        }
        Ok(CyclesState {
            next_id: self.next_id,
            current: CycleId::from_raw(self.current),
            pending_revisit: self.pending_cycle_revisit.map(CycleId::from_raw),
            nodes,
        })
    }
}

impl StoredCycle {
    fn into_state(self) -> Result<CycleState, StoreError> {
        let mut steps = Vec::with_capacity(self.steps.nodes.len());
        for node in self.steps.nodes {
            steps.push(node.into_step()?);
        }
        Ok(CycleState {
            id: CycleId::from_raw(self.id),
            parent: self.parent.map(CycleId::from_raw),
            revisit_from: self.revisit_from.map(CycleId::from_raw),
            kind: self.kind,
            status: self.status.into(),
            existence: read_ref(&self.existence_ref, "cycle.existence_ref")?,
            journey: read_opt_ref(&self.journey_ref, "cycle.journey_ref")?,
            entry: read_ref(&self.entry_snapshot_ref, "cycle.entry_snapshot_ref")?,
            exit: read_opt_ref(&self.exit_snapshot_ref, "cycle.exit_snapshot_ref")?,
            report: self.report.map(|fields| fields.into_iter().collect()),
            steps: WalkState {
                current: self.steps.current.map(NodeId::from_raw),
                next_id: self.steps.next_id,
                pending_revisit: self.steps.pending_revisit.map(NodeId::from_raw),
                nodes: steps,
            },
        })
    }
}

impl From<&StepNode> for StoredNode {
    fn from(node: &StepNode) -> Self {
        StoredNode {
            id: node.id.raw(),
            kind: node.kind,
            parent: node.parent.map(NodeId::raw),
            revisit_from: node.revisit_from.map(NodeId::raw),
            status: node.status.into(),
            existence_ref: node.existence.to_string(),
            journey_ref: node.journey.map(|journey| journey.to_string()),
            snapshot_ref: node.snapshot.map(|world| world.to_string()),
            report: node.report.as_ref().map(write_report),
        }
    }
}

impl StoredNode {
    fn into_step(self) -> Result<StepNode, StoreError> {
        Ok(StepNode {
            id: NodeId::from_raw(self.id),
            kind: self.kind,
            parent: self.parent.map(NodeId::from_raw),
            revisit_from: self.revisit_from.map(NodeId::from_raw),
            status: self.status.into(),
            existence: read_ref(&self.existence_ref, "step.existence_ref")?,
            journey: read_opt_ref(&self.journey_ref, "step.journey_ref")?,
            snapshot: read_opt_ref(&self.snapshot_ref, "step.snapshot_ref")?,
            report: self.report.map(|fields| fields.into_iter().collect()),
        })
    }
}

impl From<NodeStatus> for StoredStatus {
    fn from(status: NodeStatus) -> Self {
        match status {
            NodeStatus::Open => StoredStatus::Open,
            NodeStatus::Closed => StoredStatus::Closed,
        }
    }
}

impl From<StoredStatus> for NodeStatus {
    fn from(status: StoredStatus) -> Self {
        match status {
            StoredStatus::Open => NodeStatus::Open,
            StoredStatus::Closed => NodeStatus::Closed,
        }
    }
}

/// 저장이 실패한 이유.
#[derive(Debug)]
pub enum StoreError {
    VisualState(String),
    ChainState(String),
    /// 종료 이력의 꼴이 선언한 형식과 맞지 않는다 — `done_wills`·`ended_wills` 의 혼용·누락.
    EndHistory(String),
    /// 형식 10/11 의 `tracking` 블록이 없거나, 꼴·연결·객체·승인 응답과 맞지 않거나, 이 빌드가 다루지 않는 모양이다.
    #[cfg_attr(not(feature = "tracking-policy"), allow(dead_code))]
    Tracking(String),
    /// The self pool of formats 12–15 is missing, present in another format, or breaks its rules.
    #[cfg_attr(not(feature = "self-model"), allow(dead_code))]
    SelfPool(String),
    /// 저장된 것이 아직 없다. 잘못이 아니라 **아직 시작하지 않았다**는 사실이다.
    NotFound { path: String },
    /// 앞 형식의 파일을 만났다. 읽지 않고, 있다는 사실을 말한다.
    LegacyFormat { path: String },
    Read { path: String, source: io::Error },
    Write { path: String, source: io::Error },
    Encode(serde_norway::Error),
    Decode(serde_norway::Error),
    /// 이 크레이트가 모르는 형식이다 — 지어내 읽지 않는다.
    UnknownFormat { found: u32, known: u32 },
    /// 이 gil 이 **알지만 더는 읽지 않는** 앞 형식이다.
    PreviousFormat {
        found: u32,
        current: u32,
        path: String,
    },
    /// Journey 판이 State 를 가리키지 않는다.
    JourneyWithoutState,
    /// typed reference 로 읽히지 않는 값이 있다.
    BadRef {
        field: &'static str,
        value: String,
        source: RefSyntaxError,
    },
    /// 두 축이 서로 맞물리지 않는다.
    NotWhole(ProjectError),
    /// 읽히기는 했으나 걸어서 만들 수 있는 꼴이 아니다.
    NotValid(RestoreError),
    /// Snapshot registry 의 구조가 걸어서 만들 수 있는 꼴이 아니다.
    Registry(RegistryError),
    /// manifest 주소가 소문자 canonical 16진수가 아니다.
    DigestNotCanonical { value: String },
    /// registry 가 가리키는 manifest 객체가 없거나 손상됐다.
    ///
    /// 창고의 오류 타입은 안에 남는다 — 여기 오는 것은 이미 사람의 말로 적힌 이유다.
    Manifest {
        world: SnapshotRef,
        address: String,
        said: String,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::ChainState(why) => f.write_str(&crate::tr!("store.chain_state", why = why)),
            StoreError::EndHistory(why) => f.write_str(&crate::tr!("store.end_history", why = why)),
            StoreError::Tracking(why) => f.write_str(&crate::tr!("store.tracking", why = why)),
            StoreError::SelfPool(why) => f.write_str(&crate::tr!("store.self_pool", why = why)),
            StoreError::VisualState(reason) => f.write_str(&crate::tr!("store.visual_state", reason = reason)),
            StoreError::NotFound { path } => f.write_str(&crate::tr!("store.not_found", path = path)),
            StoreError::LegacyFormat { path } => f.write_str(&crate::tr!("store.legacy_format", path = path)),
            StoreError::Read { path, source } => f.write_str(&crate::tr!("store.read", path = path, source = source)),
            StoreError::Write { path, source } => f.write_str(&crate::tr!("store.write", path = path, source = source)),
            StoreError::Encode(source) => f.write_str(&crate::tr!("store.encode", source = source)),
            StoreError::Decode(source) => f.write_str(&crate::tr!("store.decode", source = source)),
            StoreError::UnknownFormat { found, known } => f.write_str(&crate::tr!("store.unknown_format", found = found, known = known)),
            StoreError::PreviousFormat {
                found,
                current,
                path,
            } => f.write_str(&crate::tr!("store.previous_format", path = path, found = found, current = current)),
            StoreError::JourneyWithoutState => f.write_str(crate::locale::text("store.journey_without_state")),
            StoreError::BadRef {
                field,
                value,
                source,
            } => f.write_str(&crate::tr!("store.bad_ref", field = field, value = format!("{value:?}"), source = source)),
            StoreError::NotWhole(source) => f.write_str(&crate::tr!("store.not_whole", source = source)),
            StoreError::NotValid(source) => f.write_str(&crate::tr!("store.not_valid", source = source)),
            StoreError::Registry(source) => f.write_str(&crate::tr!("store.registry", source = source)),
            StoreError::DigestNotCanonical { value } => f.write_str(&crate::tr!("store.digest_not_canonical", value = format!("{value:?}"))),
            StoreError::Manifest {
                world,
                address,
                said,
            } => f.write_str(&crate::tr!("store.manifest", world = world, address = address, said = said)),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreError::Read { source, .. } | StoreError::Write { source, .. } => Some(source),
            StoreError::Encode(source) | StoreError::Decode(source) => Some(source),
            StoreError::NotValid(source) => Some(source),
            StoreError::NotWhole(source) => Some(source),
            StoreError::BadRef { source, .. } => Some(source),
            StoreError::Registry(source) => Some(source),
            StoreError::NotFound { .. }
            | StoreError::Tracking(_)
            | StoreError::SelfPool(_)
            | StoreError::LegacyFormat { .. }
            | StoreError::UnknownFormat { .. }
            | StoreError::PreviousFormat { .. }
            | StoreError::DigestNotCanonical { .. }
            | StoreError::Manifest { .. }
            | StoreError::JourneyWithoutState
            | StoreError::VisualState(_) | StoreError::ChainState(_) | StoreError::EndHistory(_) => None,
        }
    }
}

/// The stored shapes of the self pool (formats 12–15).
#[cfg(feature = "self-model")]
mod self_store {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Serialize};

    use super::{StoreError, read_ref};
    use crate::self_model::{By, Change, Forget, ItemId, Lines, MemoryForm, Relation, SelfItem, SelfRecord, Source};

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(super) struct StoredSelfPool {
        /// Knowledge and Memory items, in the order they were recorded.
        items: Vec<StoredItem>,
        relations: Vec<StoredRelation>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct StoredItem {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        form: Option<MemoryForm>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        when: Option<String>,
        text: String,
        source: StoredSource,
        formed_at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        replaces: Option<String>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct StoredSource {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        snapshot: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        relation: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        said_in: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reflected_in: Option<String>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct StoredRelation {
        id: String,
        with: String,
        description: String,
        formed_at: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct StoredForget {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        basis: Option<String>,
    }

    /// The result a promote, demote or revise rests on.
    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct StoredBy {
        id: String,
        step: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(super) struct StoredChange {
        /// The Step whose close made the change.
        at: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        new_relations: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        new: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        promote: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        keep: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        forget: Vec<StoredForget>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        demote: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        recall: Vec<String>,
        /// Added 2026-12-15 within formats 12–15, which no release has written yet.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        by: Vec<StoredBy>,
    }

    fn item(text: &str, field: &str) -> Result<ItemId, StoreError> {
        ItemId::parse(text).filter(|id| id.id() == text).ok_or_else(|| StoreError::SelfPool(format!("{field}: {text:?} is not an item name such as K1 or M1")))
    }

    fn items(list: &[String], field: &str) -> Result<Vec<ItemId>, StoreError> {
        list.iter().map(|text| item(text, field)).collect()
    }

    impl StoredChange {
        pub(super) fn to_change(&self) -> Result<Change, StoreError> {
            Ok(Change {
                at: Some(read_ref(&self.at, "self.at")?),
                new_items: items(&self.new, "self.new")?,
                new_relations: self.new_relations.iter()
                    .map(|text| read_ref(&format!("relation:{text}"), "self.new_relations"))
                    .collect::<Result<_, _>>()?,
                promote: items(&self.promote, "self.promote")?,
                keep: items(&self.keep, "self.keep")?,
                forget: self.forget.iter().map(|f| Ok(Forget {
                    id: item(&f.id, "self.forget.id")?,
                    basis: f.basis.as_deref().map(|b| read_ref(b, "self.forget.basis")).transpose()?,
                })).collect::<Result<_, StoreError>>()?,
                demote: items(&self.demote, "self.demote")?,
                recall: items(&self.recall, "self.recall")?,
                by: self.by.iter().map(|by| Ok(By { id: item(&by.id, "self.by.id")?, step: read_ref(&by.step, "self.by.step")? }))
                    .collect::<Result<_, StoreError>>()?,
            })
        }
    }

    impl From<&Change> for StoredChange {
        fn from(change: &Change) -> Self {
            let names = |list: &[ItemId]| list.iter().map(|id| id.id()).collect();
            StoredChange {
                at: change.at.expect("every recorded change names the Step that closed").to_string(),
                new_relations: change.new_relations.iter().map(|r| r.id()).collect(),
                new: names(&change.new_items),
                promote: names(&change.promote),
                keep: names(&change.keep),
                forget: change.forget.iter().map(|f| StoredForget { id: f.id.id(), basis: f.basis.map(|b| b.to_string()) }).collect(),
                demote: names(&change.demote),
                recall: names(&change.recall),
                by: change.by.iter().map(|by| StoredBy { id: by.id.id(), step: by.step.to_string() }).collect(),
            }
        }
    }

    impl StoredSelfPool {
        pub(super) fn into_record(self, changes: BTreeMap<u32, Change>) -> Result<SelfRecord, StoreError> {
            let mut out = Vec::new();
            for stored in self.items {
                let source = match (&stored.source.snapshot, &stored.source.relation, &stored.source.reflected_in) {
                    (Some(snapshot), None, None) if stored.source.said_in.is_none() => Source::World {
                        snapshot: read_ref(snapshot, "self.items.source.snapshot")?,
                        path: stored.source.path.clone().filter(|p| !p.trim().is_empty())
                            .ok_or_else(|| StoreError::SelfPool("self.items.source.path is missing".into()))?,
                        at: stored.source.at.as_deref().map(|at| Lines::parse(at)
                            .ok_or_else(|| StoreError::SelfPool(format!("self.items.source.at: {at:?}")))).transpose()?,
                    },
                    (None, Some(relation), None) if stored.source.path.is_none() && stored.source.at.is_none() => Source::Relation {
                        relation: read_ref(relation, "self.items.source.relation")?,
                        said_in: read_ref(stored.source.said_in.as_deref().unwrap_or(""), "self.items.source.said_in")?,
                    },
                    (None, None, Some(step)) if stored.source.path.is_none() && stored.source.at.is_none() && stored.source.said_in.is_none() =>
                        Source::Reflection { reflected_in: read_ref(step, "self.items.source.reflected_in")? },
                    _ => return Err(StoreError::SelfPool(format!("self.items {}: a source is exactly one shape", stored.id))),
                };
                let id = item(&stored.id, "self.items.id")?;
                let shape_ok = match (id, stored.form, &source) {
                    (ItemId::Knowledge(_), None, Source::World { .. }) => stored.when.is_none(),
                    (ItemId::Memory(_), Some(MemoryForm::Claim), Source::Relation { .. }) => stored.when.is_none(),
                    (ItemId::Memory(_), Some(MemoryForm::Rule), Source::Relation { .. } | Source::Reflection { .. }) => stored.when.is_none(),
                    (ItemId::Memory(_), Some(MemoryForm::When), Source::Relation { .. } | Source::Reflection { .. }) =>
                        stored.when.as_deref().is_some_and(|w| !w.trim().is_empty()),
                    _ => false,
                };
                if !shape_ok || stored.text.trim().is_empty() {
                    return Err(StoreError::SelfPool(format!("self.items {}: kind, form, condition and source disagree", stored.id)));
                }
                let replaces = stored.replaces.as_deref().map(|r| item(r, "self.items.replaces")).transpose()?;
                if replaces.is_some_and(|old| old.is_knowledge() != id.is_knowledge()) {
                    return Err(StoreError::SelfPool(format!("self.items {}: replaces an item of the other kind", stored.id)));
                }
                out.push(SelfItem {
                    id, form: stored.form, when: stored.when, text: stored.text, source,
                    formed_at: read_ref(&stored.formed_at, "self.items.formed_at")?,
                    replaces,
                });
            }
            let mut relations = Vec::new();
            for stored in self.relations {
                if stored.with.trim().is_empty() || stored.description.trim().is_empty() {
                    return Err(StoreError::SelfPool(format!("self.relations {}: with and description are required", stored.id)));
                }
                relations.push(Relation {
                    id: read_ref(&format!("relation:{}", stored.id), "self.relations.id")?,
                    with: stored.with, description: stored.description,
                    formed_at: read_ref(&stored.formed_at, "self.relations.formed_at")?,
                });
            }
            Ok(SelfRecord::restore(out, relations, changes))
        }
    }

    impl From<&SelfRecord> for StoredSelfPool {
        fn from(record: &SelfRecord) -> Self {
            StoredSelfPool {
                items: record.items().iter().map(|item| StoredItem {
                    id: item.id.id(),
                    form: item.form,
                    when: item.when.clone(),
                    text: item.text.clone(),
                    source: match &item.source {
                        Source::World { snapshot, path, at } => StoredSource {
                            snapshot: Some(snapshot.to_string()), path: Some(path.clone()), at: at.map(|a| a.to_string()),
                            relation: None, said_in: None, reflected_in: None,
                        },
                        Source::Relation { relation, said_in } => StoredSource {
                            snapshot: None, path: None, at: None,
                            relation: Some(relation.to_string()), said_in: Some(said_in.to_string()), reflected_in: None,
                        },
                        Source::Reflection { reflected_in } => StoredSource {
                            snapshot: None, path: None, at: None, relation: None, said_in: None,
                            reflected_in: Some(reflected_in.to_string()),
                        },
                    },
                    formed_at: item.formed_at.to_string(),
                    replaces: item.replaces.map(ItemId::id),
                }).collect(),
                relations: record.relations().iter().map(|r| StoredRelation {
                    id: r.id.id(), with: r.with.clone(), description: r.description.clone(), formed_at: r.formed_at.to_string(),
                }).collect(),
            }
        }
    }
}
