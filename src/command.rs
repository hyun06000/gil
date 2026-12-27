//! `gil` — 걷기를 부를 수 있게 하는 가장 얇은 표면.
//!
//! 여기에는 규칙도 판정도 없다. 하는 일은 셋뿐이다: 저장된 것을 세우고, 라이브러리에
//! 한 수를 넘기고, 결과를 사람의 말로 적는다. 거절의 이유도 라이브러리의 말을 그대로 옮긴다 —
//! 여기서 다시 쓰면 같은 판정이 두 자리에서 서로 다르게 말하게 된다.

use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};

use crate::{
    ActionContract, CloseContract, CycleKind, NodeKind, ProjectSession, Refusal, Report, RuleSet,
    SessionError, StoreError, context, render_monitor_html,
    render_monitor_text, story_of, with_help,
};
use crate::Usage;
use crate::locale::text;
use crate::tr;

// Shared command execution. CLI owns ambient cwd/stdin; MCP supplies both explicitly.
// Never chdir or spawn this binary to execute a domain action.
enum Root<'a> { Current, Exact(&'a Path), Outside }
enum Input<'a> { Stdin, Body(&'a str) }
struct Invocation<'a> { root: Root<'a>, input: Input<'a> }
impl Invocation<'_> {
    fn said_path(&self, path: &Path) -> String {
        match self.root {
            Root::Current => crate::said_path(path),
            Root::Exact(root) => crate::store::said_path_from(root, path),
            Root::Outside => crate::STATE_PATH.to_owned(),
        }
    }
    fn directory(&self) -> Result<PathBuf, String> {
        match self.root {
            Root::Current => std::env::current_dir().map_err(|err| tr!("cmd.cwd_unknown", err = err)),
            Root::Exact(path) => Ok(path.to_path_buf()),
            Root::Outside => Ok(PathBuf::new()),
        }
    }
}
impl Input<'_> {
    fn is_terminal(&self) -> bool { matches!(self, Self::Stdin) && io::stdin().is_terminal() }
    fn text(&self) -> Result<String, String> {
        match self {
            Self::Body(body) => Ok((*body).to_string()),
            Self::Stdin => {
                let mut text = String::new();
                io::stdin().read_to_string(&mut text).map_err(|err| tr!("cmd.stdin_failed", err = err))?;
                Ok(text)
            }
        }
    }
}

/// CLI entry preserves ancestor discovery and lazy terminal input.
pub fn cli(args: &[String]) -> Result<String, String> {
    run(&Invocation { root: Root::Current, input: Input::Stdin }, args)
}

/// Only the typed MCP action adapter can call this; no monitor/transport escape hatch.
pub(crate) fn action(args: &[String], root: Option<&Path>, body: &str) -> Result<String, String> {
    if !matches!(args.first().map(String::as_str), Some("status" | "context" | "story" | "help" | "start" | "open" | "close" | "restore" | "revisit" | "cycle")) {
        return Err(text("action.disallowed").into());
    }
    if root.is_some_and(|p| !p.is_absolute()) || (root.is_none() && args[0] != "help") {
        return Err(crate::RootError::NotAbsolute.to_string());
    }
    run(&Invocation { root: root.map(Root::Exact).unwrap_or(Root::Outside), input: Input::Body(body) }, args)
}

fn run(ctx: &Invocation<'_>, args: &[String]) -> Result<String, String> {

    // **Agent Core handshake 가 먼저다.** Plugin 이 이 binary 를 믿어도 되는지 묻는 문이며,
    // Project 를 열지도 잠그지도 않는다. 평범한 명령은 이 문을 지나지 않는다.
    if let Some(said) = crate::agent::answer_cli(&args) {
        return said;
    }

    let command = args.first().map(String::as_str).unwrap_or("--help");

    match command {
        // 두 도움말은 **잠금 계약이 다르다.** 정확 조회는 프로젝트를 찾지 않고, 상태 기반
        // 조회는 상태를 읽어야 하므로 다른 상태 명령과 같은 안전 경계를 지난다.
        "help" if args.len() > 2 => Err(refusal(
            &tr!("cmd.help_many.what", n = args.len() - 1),
            text("cmd.help_many.why"),
            text("cmd.help_many.todo"),
            text("cmd.help_many.run"),
        )),
        "help" if args.get(1).is_some_and(|topic| topic == "close") => close_help(ctx),
        "help" if args.get(1).is_some() => help_topic(args.get(1).expect("방금 봤다")),
        "help" => help_here(ctx),
        "--help" | "-h" => Ok(help()),
        "--version" | "-V" | "version" => Ok(format!("gil {}\n", crate::CORE_VERSION)),
        // `start --help` asks how to start; reading it as a start would create the project.
        "start" if asks_for_help(args.get(1)) => Ok(text("cmd.start_help").to_string()),
        "start" => start(ctx),
        // **`--help` 는 요청이 아니다.** stdin 없는 실제 Open·Close 로 읽으면, 계약을
        // 물어본 사람이 빈 Report 를 낸 것으로 거절당한다(실사용 M2C 보고).
        "open" if asks_for_help(args.get(1)) => open_help(ctx),
        "close" if asks_for_help(args.get(1)) => close_help(ctx),
        "open" => open(ctx, args.get(1)),
        "close" => close(ctx, &args[1..]),
        // `restore --help` asks for the rules; the rules topic only reads (it differs by build).
        "restore" if asks_for_help(args.get(1)) => help_topic("artifact/restore"),
        "restore" => restore(ctx, args.get(1)),
        "revisit" => revisit(ctx, args.get(1)),
        "status" => status(ctx),
        // 이름 있는 변수로 받는다 — 임시 값으로 두면 잠금이 언제 떨어지는지가
        // 식(式)의 모양에 달리게 된다.
        "story" => {
            let session = open_session(ctx)?;
            let project = session.project();
            if project.chains().is_empty() {
                Ok(story_of(project, project.cycles()))
            } else {
                Ok(project.chains().iter().map(|chain|
                    format!("{} · {}\n{}", chain.id(), if chain.is_closed() { "closed" } else { "open" }, story_of(project, chain.cycles()))
                ).collect::<Vec<_>>().join("\n"))
            }
        }
        "context" => {
            let session = open_session(ctx)?;
            let root = session.root().map_err(say)?;
            // A CLI process starts in the default language; the resumed Project's remembered
            // language decides how it is described, as it already does for the MCP call.
            Ok(crate::locale::with(crate::locale::for_project(&root), ||
                format!("{}{}", context(session.project()), crate::project_resume::status(&root))))
        }
        "monitor" => monitor(ctx, args.get(1)),
        // A help flag anywhere after the server command asks how to connect; starting the server
        // instead would wait on stdin like a frozen terminal.
        "mcp" | "serve" if args[1..].iter().any(|arg| asks_for_help(Some(arg))) => Ok(text("cmd.serve_help").to_string()),
        "mcp" => mcp(args.get(1).map(String::as_str)),
        // `gil serve` — the same MCP stdio surface under the name the install guide uses.
        "serve" => mcp(Some("--serve")),
        "cycle" => cycle(ctx, args.get(1).map(String::as_str), args.get(2)),
        other => Err(tr!("cmd.unknown_command", other = format!("{other:?}"), help = help())),
    }
}

/// `gil help <주소>` — **함께 실린 Topic 하나를 편다.**
///
/// 정확한 canonical 주소나 유효한 alias 하나만 받는다. 가까운 후보를 추측해 주지 않는다 —
/// 추측한 주소를 읽으면 지금 자리와 무관한 규칙을 배우게 된다.
fn help_topic(input: &str) -> Result<String, String> {
    crate::help_topic(input).map_err(|err| err.to_string())
}

/// `gil help` — **지금 상태에 관련된 주제만.**
///
/// 프로젝트를 찾으면 다른 상태 명령과 같은 길을 지난다: 잠금 → 복구 → 상태 읽기.
/// 못 찾으면 `.gil` 도 잠금 파일도 만들지 않고 Bootstrap 만 말한다.
fn help_here(ctx: &Invocation<'_>) -> Result<String, String> {
    match session_for_help(ctx)? {
        None => crate::help_outside().map_err(|err| err.to_string()),
        Some(session) => crate::help_here(&session).map_err(|err| err.to_string()),
    }
}

/// 도움말을 물은 것인가 — 여는·닫는 요청이 아니라.
fn asks_for_help(argument: Option<&String>) -> bool {
    matches!(
        argument.map(String::as_str),
        Some("--help" | "-h" | "help")
    )
}

/// 지금 이어 걷고 있는 것 — **그리고 그것을 쥔 잠금.**
///
/// [`ProjectSession`] 은 손에 넣는 순간 이 프로젝트를 잠근 것이고, 떨어지는 순간 푼 것이다.
/// 그래서 「잠그는 것을 잊었다」는 상태가 이 파일 어디에도 존재하지 않는다.
///
/// **명령 하나에 하나만 만든다.** 안쪽 함수가 다시 만들면 제가 쥔 잠금에 제가 걸린다.
type Session = ProjectSession;

/// 저장된 것이 어디에 있는가 — 그리고 그것이 이 gil 이 읽는 형식인가.
enum Found {
    State(PathBuf),
    /// 앞 형식의 파일. 읽지 않지만 **있다는 사실은 말한다.**
    Legacy(PathBuf),
}

/// 여기서 위로 거슬러 오르며 **가장 가까운** 저장을 찾는다.
///
/// Agent 는 소스·시험·하위 패키지 폴더를 계속 오간다. 서 있는 자리에서만 찾으면 명령마다
/// 뿌리로 돌아가야 하고, 잊으면 **같은 프로젝트에 두 번째 기록이 조용히 생긴다**
/// (실사용 보고 #125).
fn find_gil(ctx: &Invocation<'_>) -> Result<Option<Found>, String> {
    let here = ctx.directory()?;
    if matches!(ctx.root, Root::Outside) { return Ok(None); }
    for dir in here.ancestors().take(if matches!(ctx.root, Root::Exact(_)) { 1 } else { usize::MAX }) {
        let state = dir.join(crate::STATE_PATH);
        if state.exists() {
            return Ok(Some(Found::State(state)));
        }
        // 같은 `.gil` 안에 앞 형식만 있는 경우다. 위로 더 올라가기 전에 여기서 멈춘다 —
        // 조용히 지나치면 사람은 제 기록이 사라진 줄 안다.
        let legacy = dir.join(crate::LEGACY_WALK_PATH);
        if legacy.exists() {
            return Ok(Some(Found::Legacy(legacy)));
        }
    }
    Ok(None)
}

/// 여기에 새로 눕힐 자리. **언제나 온전한 경로다** — 반쪽 경로는 서 있는 자리에 따라
/// 다른 것을 가리킨다.
fn state_path_here(ctx: &Invocation<'_>) -> Result<PathBuf, String> {
    let here = ctx.directory()?;
    Ok(here.join(crate::STATE_PATH))
}

/// 이 기록이 서 있는 자리가 아닌 곳에 누워 있는가.
fn found_above(ctx: &Invocation<'_>, path: &Path) -> bool {
    match state_path_here(ctx) {
        Ok(here) => path != here,
        Err(_) => false,
    }
}

fn rules() -> Result<RuleSet, String> {
    RuleSet::builtin().map_err(|err| tr!("cmd.spec_unreadable", err = err))
}

/// 프로젝트를 찾아 **잠그고** 세운다 — 상태를 읽는 모든 명령의 유일한 입구.
///
/// 잠금은 읽기보다 **먼저**다. 읽고 나서 잠그면 그 사이에 다른 명령이 끝나 버려, 이미
/// 낡은 상태를 쥔 채 잠금을 얻는다 — 그것은 잠그지 않은 것과 같다.
fn open_session(ctx: &Invocation<'_>) -> Result<Session, String> {
    if let Root::Exact(root) = ctx.root {
        return crate::open_project_root(rules()?, root).map_err(|err| err.to_string());
    }
    let path = match find_gil(ctx)? {
        Some(Found::State(path)) => path,
        Some(Found::Legacy(path)) => {
            return Err(StoreError::LegacyFormat {
                    path: ctx.said_path(&path),
            }
            .to_string());
        }
        None => {
            return Err(tr!("cmd.no_walk_found", path = crate::STATE_PATH));
        }
    };

    ProjectSession::open(rules()?, &path).map_err(|err| match err {
        // 방금 있는 것을 보고 왔다. 그새 사라졌다면 그건 다른 이야기다.
        SessionError::Store(StoreError::NotFound { .. }) => {
            tr!("cmd.state_vanished", path = ctx.said_path(&path))
        }
        other => say(other),
    })
}

/// 지금 상태를 눕힌다 — **잠금을 쥔 채로.**
fn write(session: &Session) -> Result<(), String> {
    session.commit().map_err(say)
}

/// 세계 쪽 거절을 사람의 글로 — **복구할 Topic 이 있으면 그 주소 한 줄과 함께.**
///
/// 오류가 문자열이 되는 자리는 여기 하나로 모은다. 그러지 않으면 어떤 길로 나온 오류는
/// Topic 을 달고 어떤 길로 나온 것은 안 다는 일이 생기고, 그것은 사람이 예측할 수 없다.
fn say(err: SessionError) -> String {
    let said = err.to_string();
    with_help(&Refusal::Session(&err), said)
}

// ── 명령 ───────────────────────────────────────────────────────────────────

fn start(ctx: &Invocation<'_>) -> Result<String, String> {
    // tracking-policy 개발 구성: 최초 시작은 Monitor 승인을 거치는 준비 경로뿐이다(CLI 에는 Monitor 가 없다).
    // 기존 전체 관측 시작으로 물러서지 않는다.
    if cfg!(feature = "tracking-policy") {
        return Err(text("cmd.start_tracking_monitor_only").into());
    }
    // 위에 이미 기록이 있으면 여기서 새로 시작하지 않는다 — 그러면 한 프로젝트에
    // 기록이 둘이 되고, 어느 쪽에 적히는지는 서 있는 자리가 정하게 된다.
    match find_gil(ctx)? {
        Some(Found::State(existing)) => {
            return Err(refusal(
                text("cmd.start_exists.what"),
                &tr!("cmd.start_exists.why", path = ctx.said_path(&existing)),
                text("cmd.start_exists.todo"),
                "gil status",
            ));
        }
        Some(Found::Legacy(path)) => {
            return Err(StoreError::LegacyFormat {
                path: ctx.said_path(&path),
            }
            .to_string());
        }
        None => {}
    }

    // **여기서부터 잠금 안이다.** `.gil/` 을 만들며 잠그고, 잠근 뒤에 다시 한 번
    // 무엇이 이미 있는지 본다 — 두 `gil start` 가 나란히 「비어 있다」를 읽지 못하게.
    let session = ProjectSession::start_guided(rules()?, &state_path_here(ctx)?).map_err(|err| match err {
        SessionError::AlreadyStarted { path } => refusal(
            text("cmd.start_exists.what"),
            &tr!("cmd.start_exists.why", path = path),
            text("cmd.start_exists.todo"),
            "gil status",
        ),
        other => other.to_string(),
    })?;
    write(&session)?;

    Ok(start_receipt(ctx, &session))
}

/// Development Agent entry: exact root, no migration, no recovery of creation remnants.
#[cfg(feature = "visual-authoring")]
pub(crate) fn start_visual_action(root: &Path) -> Result<String, String> {
    // A build with the world Cycles begins every new project with a Survey: the user answers what
    // they know of the given data and code, or that there is none.
    let start_rules = || -> Result<RuleSet, String> {
        let rules = rules()?;
        #[cfg(feature = "world-cycles")]
        let rules = rules.beginning_with_survey();
        Ok(rules)
    };
    let ctx = Invocation { root: Root::Exact(root), input: Input::Body("") };
    #[cfg(windows)]
    let externalized = crate::project_state::externalize_inline_if_needed(root)?;
    #[cfg(windows)]
    {
        // An unfinished inline record is evidence, not an empty Project. Do not silently create a
        // second record in LOCALAPPDATA merely because state.yaml was never published.
        let external = crate::project_state::external_storage_root(root)?;
        let inline = root.join(".gil");
        if !external.exists() && inline.exists() && !root.join(crate::STATE_PATH).is_file() {
            return Err(text("cmd.visual.trace").into());
        }
    }
    #[cfg(windows)]
    let state = crate::project_state::state_for_root(root)?;
    #[cfg(not(windows))]
    let state = root.join(crate::STATE_PATH);
    let gil = state.parent().expect("state path has a parent").to_path_buf();
    match std::fs::symlink_metadata(&gil) {
        Ok(dir) => {
            // Do not create a lock just to inspect partial/unknown storage.
            let regular = |name| std::fs::symlink_metadata(gil.join(name))
                .is_ok_and(|m| m.is_file());
            if dir.is_dir() && regular("state.yaml") && regular("project.lock") {
                #[cfg(windows)]
                ProjectSession::open_read_only_at(rules()?, root, &state)
                    .map_err(|e| tr!("cmd.visual.existing_unverified", e = e))?;
                #[cfg(not(windows))]
                ProjectSession::open_read_only(rules()?, &state)
                    .map_err(|e| tr!("cmd.visual.existing_unverified", e = e))?;
                #[cfg(windows)]
                if externalized {
                    return Ok(text("cmd.visual.externalized").into());
                }
                return Err(text("cmd.visual.already_walking").into());
            }
            return Err(text("cmd.visual.trace").into());
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
        Err(e) => return Err(tr!("cmd.visual.record_unverified", e = e)),
    }
    #[cfg(windows)]
    let session = {
        let storage_root = crate::project_state::external_storage_root(root)?;
        std::fs::create_dir_all(&storage_root)
            .map_err(|e| tr!("cmd.visual.windows_store", e = e))?;
        ProjectSession::start_visual_guided(start_rules()?, root, &storage_root)
    };
    #[cfg(not(windows))]
    let session = ProjectSession::start_visual_guided(start_rules()?, root, root);
    let session = session
        .map_err(|e| tr!("cmd.visual.start_unknown", e = e))?;
    Ok(start_receipt(&ctx, &session))
}

/// Safe post-start inspection: no recovery, temporary-object reaping, or bootstrap lock.
#[cfg(feature = "visual-authoring")]
fn visual_read_session(root: &Path) -> Result<crate::ReadOnlySession, String> {
    #[cfg(windows)]
    let state = crate::project_state::state_for_root(root)?;
    #[cfg(not(windows))]
    let state = root.join(crate::STATE_PATH);
    let gil = state.parent().expect("state path has a parent").to_path_buf();
    match std::fs::symlink_metadata(&gil) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(crate::RootError::NoProjectHere.to_string()),
        Ok(dir) if dir.is_dir() => {},
        _ => return Err(text("cmd.visual.read_unverified").into()),
    }
    for name in ["state.yaml", "project.lock"] {
        if !std::fs::symlink_metadata(gil.join(name)).is_ok_and(|m| m.is_file()) {
            return Err(text("cmd.visual.read_unverified").into());
        }
    }
    #[cfg(windows)]
    let session = ProjectSession::open_read_only_at(rules()?, root, &state)
        .map_err(|e| e.to_string())?;
    #[cfg(not(windows))]
    let session = ProjectSession::open_read_only(rules()?, &state)
        .map_err(|e| e.to_string())?;
    Ok(session)
}

#[cfg(feature = "visual-authoring")]
pub(crate) fn visual_read_action(root: &Path, command: &str) -> Result<String, String> {
    let session = visual_read_session(root)?;
    match command {
        "status" => Ok(session.status_said()),
        "context" => Ok(format!("{}{}", context(session.project()), crate::project_resume::status(root))),
        _ => Err(text("cmd.visual.read_disallowed").into()),
    }
}

/// Both parts describe the same loaded revision, using the usual profile-specific read boundary.
pub(crate) fn headless_context(root: &Path) -> Result<(String, String), String> {
    #[cfg(feature = "visual-authoring")]
    let session = visual_read_session(root)?;
    #[cfg(not(feature = "visual-authoring"))]
    let session = open_session(&Invocation { root: Root::Exact(root), input: Input::Body("") })?;
    let project = session.project();
    Ok((format!("{}{}", context(project), crate::project_resume::status(root)), crate::context::next_call(project)))
}

fn start_receipt(ctx: &Invocation<'_>, session: &ProjectSession) -> String {
    let cycle = session.project().cycles().current();
    #[cfg(windows)]
    let record = match session.root() {
        Ok(root) if session.state_path() == root.join(crate::STATE_PATH) => ctx.said_path(session.state_path()),
        _ => text("cmd.windows_record").to_owned(),
    };
    #[cfg(not(windows))]
    let record = ctx.said_path(session.state_path());
    tr!("cmd.start_receipt",
        chain = session.project().current_chain().map(|chain| tr!("cmd.start_chain_line", id = chain.id(), entry = chain.entry_snapshot())).unwrap_or_default(),
        cycle = cycle.id().to_ref(),
        kind = cycle.kind(),
        record = record
    ) + &crate::project_resume::status(&session.root().expect("session root"))
}

/// 지금 이 자리가 무엇을 여는 자리인가.
///
/// **AI 가 Step 과 Cycle 경계를 따로 외우지 않게 한다**(Agent UX Model §2). 어느 계층을
/// 여는지는 세계의 상태가 이미 알고 있으므로, 그것을 사람에게 묻지 않는다.
enum Place {
    /// 지금 열려 있는 자리를 먼저 닫아야 한다.
    CloseThisStep,
    /// 이 Cycle 안에서 다음 Step 을 연다.
    Step(Vec<NodeKind>),
    /// Step Graph 가 끝 경계에 닿았다 — 이제 Cycle 을 닫는다.
    CloseThisCycle,
    CloseThisChain,
    /// 닫힌 Cycle 뒤에서 다음 Cycle 을 연다.
    Cycle(Vec<CycleKind>),
    /// 되돌아온 자리다 — 다음 Cycle 은 **갈래**로 열린다.
    Branch(Vec<CycleKind>),
    /// 여기서 열 수 있는 것이 없다.
    Nothing(String),
}

fn place(session: &Session) -> Place {
    if let Some(chain) = session.project().current_chain() {
        if chain.is_closed() { return Place::Nothing(text("cmd.chain_closed_open_chain").into()); }
        if chain.awaiting_report() { return Place::CloseThisChain; }
    }
    let cycles = session.project().cycles();
    let cycle = cycles.current();

    // **되돌아온 자리가 먼저다.** 그 자리도 닫힌 Cycle 이지만, 거기서 여는 것은 평범한
    // 자식이 아니라 갈래다 — 두 자리를 한 갈래로 묶으면 `revisit_from` 이 사라진다.
    if cycles.pending_revisit().is_some() {
        return Place::Branch(session.project().offered_cycle_kinds());
    }

    if cycle.is_closed() {
        return match cycles.why_not_open_child() {
            None => Place::Cycle(session.project().offered_cycle_kinds()),
            Some(why) => Place::Nothing(why.to_string()),
        };
    }

    let walk = cycle.steps();
    if walk
        .current()
        .and_then(|id| walk.node(id))
        .is_some_and(|node| !node.is_closed())
    {
        return Place::CloseThisStep;
    }

    let openable = session.project().openable_here();
    if !openable.is_empty() {
        return Place::Step(openable);
    }
    match cycle.can_close() {
        true => Place::CloseThisCycle,
        false => Place::Nothing(text("cmd.nowhere_in_cycle").to_string()),
    }
}

/// `gil open [종류]` — **어느 계층을 여는지는 GIL 이 판정한다.**
fn open(ctx: &Invocation<'_>, name: Option<&String>) -> Result<String, String> {
    open_with(ctx, open_session(ctx)?, name)
}

/// 이미 잠근 프로젝트 위에서 연다.
///
/// **다시 잠그지 않는다.** 같은 프로세스가 잠금을 두 번 잡으면 제 발에 걸려 「다른 명령이
/// 쓰고 있다」로 스스로를 거절한다. 그래서 잠금은 명령 경계에서 한 번 잡고, 안쪽 함수에는
/// 잡은 것을 **넘긴다**.
fn open_with(ctx: &Invocation<'_>, mut session: Session, name: Option<&String>) -> Result<String, String> {
    if name.is_some_and(|name| name == "chain") {
        let id = session.open_child_chain().map_err(|err| err.to_string())?;
        session.commit().map_err(|err| err.to_string())?;
        return Ok(tr!("cmd.opened_chain", lead = text("receipt.opened_lead"), id = id, cycle = session.project().current_cycle().id().to_ref()));
    }
    match place(&session) {
        Place::CloseThisStep => {
            let cycle = session.project().cycles().current();
            let here = here_ref(cycle).expect("열려 있는 자리가 있다");
            Err(refusal(
                text("cmd.not_open_place"),
                &tr!("cmd.still_open", here = here),
                text("cmd.close_it_first"),
                "gil close",
            ))
        }
        Place::CloseThisChain => Err(chain_hint(session.project())),
        Place::CloseThisCycle => Err(refusal(
            text("cmd.not_open_place"),
            text("cmd.cycle_judged.why"),
            text("cmd.cycle_judged.todo"),
            "gil close",
        )),
        Place::Nothing(why) => Err(refusal(
            text("cmd.nothing_to_open"),
            &why,
            text("cmd.check_where"),
            "gil status",
        )),
        Place::Step(openable) => open_step(ctx, &mut session, name, &openable),
        Place::Cycle(openable) => open_cycle(ctx, &mut session, name, &openable, false),
        Place::Branch(openable) => open_cycle(ctx, &mut session, name, &openable, true),
    }
}

/// Where GIL saves the approved plan document when a Verify opens.
#[cfg(feature = "approved-plan")]
pub(crate) const PLAN_DOCUMENT_PATH: &str = "plan/approved-plan.md";

/// Saves the bound plan document at [`PLAN_DOCUMENT_PATH`] and says what was done. Never follows a
/// link and never replaces a file that holds something else: then the agent is told to save it.
/// A file that holds the document of another revision of this project's plan is GIL's own earlier
/// save — a new Interview approved a new revision since — and is replaced with the bound one.
#[cfg(feature = "approved-plan")]
fn save_plan_document(root: &std::path::Path, document: &str, revisions: &[String]) -> String {
    let at = root.join(PLAN_DOCUMENT_PATH);
    let folder = at.parent().expect("a path with a folder");
    let plain_folder = match std::fs::symlink_metadata(folder) {
        Ok(found) => found.file_type().is_dir(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => std::fs::create_dir(folder).is_ok(),
        Err(_) => false,
    };
    let saved = plain_folder && match std::fs::symlink_metadata(&at) {
        Ok(found) => found.file_type().is_file() && std::fs::read(&at).is_ok_and(|bytes| {
            bytes == document.as_bytes()
                || (revisions.iter().any(|earlier| earlier.as_bytes() == bytes) && std::fs::write(&at, document).is_ok())
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            use std::io::Write;
            std::fs::OpenOptions::new().write(true).create_new(true).open(&at)
                .and_then(|mut file| { file.write_all(document.as_bytes())?; file.sync_all() }).is_ok()
        }
        Err(_) => false,
    };
    match saved {
        true => tr!("cmd.plan_document_saved", path = PLAN_DOCUMENT_PATH),
        false => tr!("cmd.plan_document_not_saved", path = PLAN_DOCUMENT_PATH),
    }
}

fn open_step(ctx: &Invocation<'_>,
    session: &mut Session,
    name: Option<&String>,
    openable: &[NodeKind],
) -> Result<String, String> {
    let kind = match name {
        Some(name) => NodeKind::parse(name).ok_or_else(|| {
            // A Cycle kind named inside an open Cycle is not a misspelling: it opens once this Cycle closes.
            match CycleKind::parse(name) {
                Some(cycle) => refusal(
                    &tr!("cmd.cannot_open_with", name = format!("{name:?}")),
                    &tr!("cmd.cycle_not_step", cycle = cycle, here = session.project().cycles().current().id().to_ref()),
                    &tr!("cmd.now_openable", names = names(openable)),
                    "gil open",
                ),
                None => refusal(
                    &tr!("cmd.unknown_kind", name = format!("{name:?}")),
                    text("cmd.misspelled"),
                    &tr!("cmd.now_openable", names = names(openable)),
                    "gil open",
                ),
            }
        })?,
        // 갈 곳이 하나면 묻지 않는다 — 아는 것을 다시 묻는 것은 마찰이다.
        None => match openable {
            [only] => *only,
            many => {
                return Err(refusal(
                    text("cmd.choose_kind"),
                    &tr!("cmd.openable_count", n = many.len()),
                    &tr!("cmd.pick_kind", choices = choices(session.project().cycles().current(), many)),
                    text("cmd.run_open_kind"),
                ));
            }
        },
    };

    // 실행형 자리는 **무엇을 하려는지 적지 않으면 열지 않는다.** 그 계약은 Report 와 같은
    // field 문법으로 stdin 에 오지만 Close Report 가 아니다 — 행동 계약이다.
    // Over MCP the contract is an object, so the skeleton a refusal shows is that object.
    let hint = match ctx {
        Invocation { root: Root::Exact(root), input: Input::Body(_) } => tr!("cmd.skeleton_mcp_open",
            json = serde_json::to_string_pretty(&serde_json::json!({"project_root":root, "kind":kind.as_str(),
                "contract":{crate::OBJECTIVE:"…", crate::NEXT_ACTION:"…", crate::DONE_WHEN:"…"}})).unwrap()),
        _ => contract_skeleton(kind),
    };
    let contract = read_contract(ctx, &hint)?;

    let opened = session
        .open_action_step(kind, contract)
        // 거절의 이유는 라이브러리의 말을 **그대로** 옮긴다. 여기서 다시 쓰면 같은 판정이
        // 두 자리에서 서로 다르게 말하게 된다. 더하는 것은 복구로 가는 길뿐이다.
        .map_err(|err| {
            let said = refusal(
                &tr!("cmd.cannot_open", kind = kind),
                &err.to_string(),
                &tr!("cmd.now_openable", names = names(openable)),
                "gil open",
            );
            with_help(&Refusal::Session(&err), said)
        })?;
    write(&session)?;
    // The open transition is durable before any Artifact change, under the same Project lock.
    let setup = if kind == crate::NodeKind::Verify {
        crate::project_resume::ensure(&session.root().map_err(say)?)
    } else { String::new() };
    let mut receipt = opened_step(session, opened);
    // The approved plan document a Verify must keep beside its evidence is saved by GIL itself, byte
    // for byte: an agent that retypes it cannot be relied on to reproduce it. Opening is already
    // durable; a failed save changes nothing about it and the receipt says what to do instead.
    #[cfg(feature = "approved-plan")]
    if kind == NodeKind::Verify && let Some(document) = session.project().plan_document() {
        receipt.push_str(&save_plan_document(&session.root().map_err(say)?, &document, &session.project().plan_documents()));
        receipt.push('\n');
    }
    if kind == NodeKind::Verify && matches!(ctx.input, Input::Body(_)) && session.project().visual_state.is_some() {
        receipt.push_str(text("guide.opened.verify_visual"));
        receipt.push('\n');
        receipt.push_str(&crate::visual_report::image::limits_guidance());
        receipt.push('\n');
    } else if kind == NodeKind::Verify && matches!(ctx.input, Input::Body(_)) && cfg!(feature = "visual-authoring") {
        receipt.push_str(text("guide.opened.verify_plain"));
        receipt.push('\n');
    }
    if kind == NodeKind::Synthesis && matches!(ctx.input, Input::Body(_)) {
        let project = session.project();
        let cycle = project.current_cycle();
        let here = cycle.step_now_open().expect("just opened a Synthesis");
        let refs: Vec<_> = cycle.steps().lineage(here).expect("open step lineage").into_iter()
            .filter(|node| node.is_closed() && matches!(node.kind, NodeKind::Question | NodeKind::Interpretation))
            .map(|node| cycle.step_ref(node.id).to_string()).collect();
        receipt.push_str(&crate::mcp::synthesis_open_guidance(
            cycle.step_ref(here), &refs, project.approved_plan().is_some(), project.exploration_contract(),
        ));
    }
    Ok(receipt + &setup)
}

/// Cycle 하나를 연다 — **평범한 자식인지 갈래인지는 부르는 쪽이 이미 판정했다.**
///
/// 두 자리는 고르는 방식도 거절하는 말도 같다. 다른 것은 **무엇이 기록되는가** 하나뿐이라,
/// 그 차이를 문 하나 안에 두고 나머지를 나누지 않는다.
fn open_cycle(
    ctx: &Invocation<'_>,
    session: &mut Session,
    name: Option<&String>,
    openable: &[CycleKind],
    branch: bool,
) -> Result<String, String> {
    let Some(name) = name else {
        // 고를 것이 하나뿐이면 묻지 않는다. 설명은 **고를 때만** 필요하다.
        if let [only] = openable {
            return open_this_cycle(ctx, session, *only, branch);
        }
        return Err(refusal(
            text("cmd.choose_kind"),
            &tr!("cmd.openable_count", n = openable.len()),
            &tr!("cmd.pick_kind", choices = cycle_choices(session, openable)),
            text("cmd.run_open_kind"),
        ));
    };
    let kind = CycleKind::parse(name).ok_or_else(|| {
        // **Step 종류를 적은 것인지 먼저 본다.** 이름을 잘못 적은 것과 계층을 잘못 본 것은
        // 사람이 할 일이 다르다 — 후자는 지금 여는 것이 무엇인지부터 알아야 한다.
        let (why, todo) = match NodeKind::parse(name) {
            Some(step) => (
                tr!("cmd.step_not_cycle", step = step),
                tr!("cmd.open_cycle_first", names = cycle_names(openable)),
            ),
            None => (
                text("cmd.misspelled").to_string(),
                tr!("cmd.now_openable", names = cycle_names(openable)),
            ),
        };
        refusal(
            &tr!("cmd.cannot_open_with", name = format!("{name:?}")),
            &why,
            &todo,
            text("cmd.run_open_kind"),
        )
    })?;
    open_this_cycle(ctx, session, kind, branch)
}

fn open_this_cycle(
    ctx: &Invocation<'_>,
    session: &mut Session,
    kind: CycleKind,
    branch: bool,
) -> Result<String, String> {
    // **탐색 계약의 Experiment 는 승인 요구 연결을 들고 열린다.** 항목 큐 계약과 Interview 는
    // 예전처럼 stdin 을 읽지 않는다 — 구계약의 열기는 한 글자도 달라지지 않는다.
    // 승인 상태가 먼저다: 승인 전이거나 재인터뷰 요청이 보존돼 있으면 연결을 읽지 않고, 아래 열기가
    // 그 승인 상태의 거절을 그대로 말하게 한다 — 그것을 「연결이 없다」로 바꿔 말하지 않는다.
    let linked = kind == CycleKind::Experiment && session.project().exploration_contract()
        && session.project().plan_ready().is_ok();
    let link = match linked {
        true => Some(read_link(ctx, session)?),
        false => None,
    };
    match branch {
        // **되돌아온 자리에서 여는 것은 갈래다.** 여기서 평범한 자식을 열면 어느 실패가
        // 이 갈래를 낳았는지가 사라지고, pending 도 소비되지 않은 채 남는다.
        true => session.open_branch_cycle_linked(kind, link.as_ref()).map(|_| ()),
        false => session.open_child_cycle_linked(kind, link.as_ref()).map(|_| ()),
    }
    .map_err(|err| {
        // 승인 계획이 막은 것은 종류나 자리를 고쳐서 풀리지 않는다 — 승인 상태를 읽는 수뿐이다.
        // 요구 연결이 막힌 것은 다르다: 승인 판을 읽고 연결을 고쳐 다시 보낼 수 있다.
        let todo = if link_refused(&err) { text("cmd.link_todo") }
            else if plan_refused(&err) { plan_todo(ctx) } else { text("cmd.check_where") };
        let said = refusal(
            &tr!("cmd.cannot_open_cycle", kind = kind),
            &err.to_string(),
            todo,
            "gil status",
        );
        with_help(&Refusal::Session(&err), said)
    })?;
    write(&session)?;
    Ok(opened_cycle(session))
}

/// 고를 Cycle Kind 들 — **설명은 문법이 갖는다.**
///
/// 이름과 그 한 줄을 여기 옮겨 적지 않는다. Kind 가 늘면 `gil-spec.yaml` 한 자리만 고치면
/// 화면도 함께 는다(Agent UX Model §4.2).
fn cycle_choices(session: &Session, kinds: &[CycleKind]) -> String {
    let rules = session.project().cycles().current().rules();
    let width = kinds
        .iter()
        .map(|kind| kind.as_str().len())
        .max()
        .unwrap_or(0);
    kinds
        .iter()
        .map(|kind| {
            let description = rules
                .cycle_rules(*kind)
                .map(|rules| crate::locale::spec(&rules.description))
                .unwrap_or_default();
            format!("{:<width$}  {description}", kind.as_str(), width = width)
        })
        .collect::<Vec<_>>()
        .join("\n  ")
}

/// `gil close --unachieved will:W9` 의 표시. 그 밖의 인수는 받지 않는다.
const UNACHIEVED_FLAG: &str = "--unachieved";

/// `gil close` 뒤의 인수를 읽는다 — **없거나, 미달성 표시 하나다.**
///
/// 값은 끝내려는 약속의 typed reference(`will:W9`)다. 표시만 있고 값이 없거나, 값이 Will
/// 이름으로 읽히지 않거나, 모르는 인수가 오면 닫지 않고 거절한다 — 조용히 달성 닫기로
/// 읽으면 하지 못한 일이 한 일로 기록된다.
fn unachieved_argument(extra: &[String]) -> Result<Option<crate::WillRef>, String> {
    match extra {
        [] => Ok(None),
        [flag, value] if flag == UNACHIEVED_FLAG => match value.parse::<crate::WillRef>() {
            Ok(will) if will.to_string() == *value => Ok(Some(will)),
            _ => Err(refusal(
                text("cmd.unachieved.what"),
                &tr!("cmd.unachieved.bad_ref", value = format!("{value:?}")),
                text("cmd.unachieved.todo"),
                "gil status",
            )),
        },
        _ => Err(refusal(
            text("cmd.unachieved.what"),
            text("cmd.unachieved.usage"),
            text("cmd.unachieved.todo"),
            "gil status",
        )),
    }
}

/// `gil close --self <yaml>`: the self update a Step close carries (formats 12–15).
#[cfg(feature = "self-model")]
const SELF_FLAG: &str = "--self";

/// Splits `--self <yaml>` off the close arguments; the rest is the unachieved marker's to judge.
#[cfg(feature = "self-model")]
fn self_argument(extra: &[String], mcp: bool) -> Result<(Vec<String>, Option<crate::self_model::SelfUpdate>), String> {
    let mut rest = Vec::new();
    let mut update = None;
    let mut args = extra.iter();
    while let Some(arg) = args.next() {
        if arg != SELF_FLAG {
            rest.push(arg.clone());
            continue;
        }
        let refused = |why: String| if mcp {
            refusal(text("cmd.self.what"), &why, text("cmd.self.parse_mcp"), "gil_context(project_root)")
        } else {
            refusal(text("cmd.self.what"), &why, text("cmd.self.todo"), "gil help close")
        };
        let Some(yaml) = args.next() else { return Err(refused(text("cmd.self.usage").to_owned())) };
        if update.is_some() {
            return Err(refused(text("cmd.self.usage").to_owned()));
        }
        update = Some(crate::self_model::SelfUpdate::parse(yaml).map_err(|err| refused(err.to_string()))?);
    }
    Ok((rest, update))
}

/// `gil close` — **무엇을 닫는지는 GIL 이 판정한다.**
fn close(ctx: &Invocation<'_>, extra: &[String]) -> Result<String, String> {
    #[cfg(feature = "self-model")]
    let (extra, self_update) = self_argument(extra, matches!(ctx.input, Input::Body(_)))?;
    #[cfg(feature = "self-model")]
    let extra = extra.as_slice();
    let unachieved = unachieved_argument(extra)?;
    let mut session = open_session(ctx)?;
    // **지목 확인이 자리 판정보다 먼저다.** 응답을 잃고 다시 보낸 미달성 요청은 그사이
    // 바뀐 자리(다음 Step, Cycle Report, Chain Report)의 닫기로 읽히면 안 된다 — 이미 끝난
    // 약속이면 그 사실로, 다른 약속이 걸려 있으면 그 사실로 답하고 아무것도 닫지 않는다.
    if let Some(will) = unachieved {
        session.check_unachieved_request(will).map_err(|err| {
            let said = refusal(text("cmd.unachieved.what"), &err.to_string(), text("cmd.unachieved.read_state"), "gil status");
            with_help(&Refusal::Session(&err), said)
        })?;
    }
    // A self update rides only on a Step close in this slice: Cycle and Chain closes do not carry one yet.
    #[cfg(feature = "self-model")]
    if self_update.is_some() && !matches!(place(&session), Place::CloseThisStep) {
        return Err(refusal(text("cmd.self.what"), text("cmd.self.not_a_step"), text("cmd.self.not_a_step_todo"), if matches!(ctx.input, Input::Body(_)) { "gil_status(project_root)" } else { "gil status" }));
    }
    match place(&session) {
        #[cfg(feature = "self-model")]
        Place::CloseThisStep => close_step(ctx, &mut session, unachieved, self_update.as_ref()),
        #[cfg(not(feature = "self-model"))]
        Place::CloseThisStep => close_step(ctx, &mut session, unachieved, None),
        Place::CloseThisCycle => close_cycle(ctx, &mut session),
        Place::CloseThisChain => {
            let hint = chain_hint(session.project());
            let report = read_report(ctx, &hint)?;
            let id = session.close_chain(report).map_err(|err| format!("{err}\n{hint}"))?;
            write(&session)?;
            let chain = session.project().current_chain().unwrap();
            let report = chain.report().unwrap();
            let mut said = tr!("cmd.closed_chain", lead = text("receipt.closed_lead"), id = id, verdict = report.get("verdict").unwrap());
            match report.get("next_direction.action") {
                Some("open_chain") => said.push_str(text("cmd.closed_chain_next.open_chain")),
                Some("revisit") => said.push_str(&tr!("cmd.closed_chain_next.revisit", target = report.get("next_direction.target_cycle_ref").unwrap_or(""))),
                Some("end") => said.push_str(text("cmd.closed_chain_next.end")),
                _ => {}
            }
            #[cfg(feature = "approved-plan")]
            said.push_str(&final_review(session.project(), true));
            Ok(said)
        },
        Place::Step(openable) => Err(refusal(
            text("cmd.nothing_to_close"),
            text("cmd.no_open_place"),
            &tr!("cmd.open_next_first", names = names(&openable)),
            "gil open",
        )),
        Place::Cycle(_) => Err(refusal(
            text("cmd.nothing_to_close"),
            text("cmd.cycle_already_closed"),
            text("cmd.open_next_cycle"),
            text("cmd.run_open_kind"),
        )),
        Place::Branch(openable) => Err(refusal(
            text("cmd.nothing_to_close"),
            text("cmd.revisited_no_cycle"),
            text("cmd.open_cycle_below"),
            &format!("gil open {}", cycle_names(&openable)),
        )),
        Place::Nothing(why) => Err(refusal(
            text("cmd.nothing_to_close"),
            &why,
            text("cmd.check_where"),
            "gil status",
        )),
    }
}

/// Printed only for a visual-format project. The number is that project's own format.
fn typed_verify_hint(project: &crate::Project, here: crate::StepRef) -> String {
    tr!("cmd.typed_verify_hint", here = here, format = crate::store::format_of(project))
}

#[cfg(feature = "self-model")]
type StepSelf<'a> = Option<&'a crate::self_model::SelfUpdate>;
#[cfg(not(feature = "self-model"))]
type StepSelf<'a> = Option<&'a ()>;

fn close_step(ctx: &Invocation<'_>, session: &mut Session, unachieved: Option<crate::WillRef>, self_update: StepSelf<'_>) -> Result<String, String> {
    let cycle = session.project().cycles().current();
    let node = cycle
        .steps()
        .current()
        .and_then(|id| cycle.steps().node(id))
        .expect("열려 있는 자리가 있다");
    let kind = node.kind;
    let here = cycle.step_ref(node.id);
    let contract = step_contract(cycle)
        .expect("열린 자리의 종류는 문법이 선언한 것이다");
    let mut hint = skeleton_for(&contract, cycle, Some(ctx), Some(session.project()));
    if kind == crate::NodeKind::Verify && session.project().visual_state.is_some() {
        hint.push_str(&typed_verify_hint(session.project(), here));
    }

    let report = read_report(ctx, &hint)?;
    // **한 번에 확정된다** — Report·Closed·Will Done·Journey 판이 함께 눕거나, 아무것도
    // 눕지 않는다. 거절되면 열린 자리도 걸린 행동도 그대로다.
    #[cfg(feature = "self-model")]
    let closing = match self_update {
        Some(update) => session.close_step_with_self(report, unachieved, update),
        None => match unachieved {
            Some(will) => session.close_step_unachieved(report, will),
            None => session.close_step(report),
        },
    };
    #[cfg(not(feature = "self-model"))]
    let closing = {
        let _ = self_update;
        match unachieved {
            Some(will) => session.close_step_unachieved(report, will),
            None => session.close_step(report),
        }
    };
    let closed = closing.map_err(|err| {
        // 세계 쪽 거절은 **이미 완결된 receipt** 다 — 무엇이·왜·다음에 무엇을 까지 스스로
        // 말한다. 그것을 다시 감싸면 이유 안에 또 이유가 들어간다.
        //
        // 승인 계획이 막은 것은 Report 를 고쳐 다시 보내도 풀리지 않는다. 골격을 보여 주면
        // 읽는 쪽은 그것을 고쳐 다시 보내므로, 여기서는 승인 상태를 읽는 길만 말한다.
        let said = match (err.is_receipt(), plan_refused(&err)) {
            (true, _) => err.to_string(),
            // 미달성 실험의 Outcome 은 Report 의 다른 칸이 아니라 **판정과 방향**을 고쳐야 한다.
            (false, _) if matches!(&err, SessionError::Action(crate::ActionError::UnachievedExperimentMustFail { .. }
                | crate::ActionError::UnachievedOutsideExperiment { .. })) => refusal(
                &tr!("cmd.cannot_close", here = here, kind = kind),
                &err.to_string(),
                text("cmd.unachieved.read_state"),
                "gil status",
            ),
            (false, true) => refusal(
                &tr!("cmd.cannot_close", here = here, kind = kind),
                &err.to_string(),
                plan_todo(ctx),
                "gil close",
            ),
            // Only the self update was refused: the Report is not the thing to rewrite, so no Report
            // skeleton is shown — it would send the reader to the wrong field.
            (false, false) if matches!(&err, SessionError::Action(crate::ActionError::SelfModel(_))) => refusal(
                &tr!("cmd.cannot_close", here = here, kind = kind),
                &err.to_string(),
                if matches!(ctx.input, Input::Body(_)) { text("cmd.self.todo_mcp") } else { text("cmd.self.todo") },
                if matches!(ctx.input, Input::Body(_)) { "gil_close(project_root, report, self)" } else { "gil close" },
            ),
            (false, false) => refusal(
                &tr!("cmd.cannot_close", here = here, kind = kind),
                &err.to_string(),
                &format!("{}\n\n{hint}", fix_it(ctx)),
                "gil close",
            ),
        };
        // **오류가 Manual 의 router 다.** 복구할 Topic 이 있으면 그 주소 한 줄만 더한다.
        with_help(&Refusal::Session(&err), said)
    })?;
    write(&session)?;
    #[allow(unused_mut)]
    let mut said = closed_step(session, &closed);
    // The self pool's short-term items are kept until a later decision: the receipt names them.
    #[cfg(feature = "self-model")]
    if let Some(receipt) = crate::context::self_receipt(session.project(), failed_outcome(session.project(), &closed)) {
        said.push('\n');
        said.push_str(&receipt);
    }
    Ok(said)
}

fn close_cycle(ctx: &Invocation<'_>, session: &mut Session) -> Result<String, String> {
    let cycle = session.project().cycles().current();
    let here = cycle.id().to_ref();
    let kind = cycle.kind();
    let contract = cycle.close_contract().expect("문법이 이 Cycle Kind 를 선언했다");
    let hint = skeleton_for(&contract, cycle, Some(ctx), Some(session.project()));

    let report = read_report(ctx, &hint)?;
    let closed = session.close_cycle(report).map_err(|err| {
        let said = match err.is_receipt() {
            true => err.to_string(),
            false => refusal(
                &tr!("cmd.cannot_close", here = here, kind = kind),
                &err.to_string(),
                &format!("{}\n\n{hint}", fix_it(ctx)),
                "gil close",
            ),
        };
        with_help(&Refusal::Session(&err), said)
    })?;
    write(&session)?;
    let receipt = closed_cycle(session, &closed);
    #[cfg(feature = "self-model")]
    if kind == CycleKind::Experiment && let Some(review) = crate::context::closing_review(session.project()) {
        return Ok(format!("{receipt}\n{review}"));
    }
    Ok(receipt)
}

/// `gil restore` — **명령 실행 자체가 복원 의사다.**
///
/// 인수를 받지 않는다. 목표는 지금 위치가 이미 정했고(Artifact Model §8.1), 파일을 골라
/// 되돌리는 것은 **부분 복원**이라 어느 Snapshot 에도 속하지 않는 세계를 만든다.
/// 확인 절차도 두지 않는다 — 안전성은 물어보는 데서 오지 않고 원자성에서 온다(§8.8).
fn restore(ctx: &Invocation<'_>, extra: Option<&String>) -> Result<String, String> {
    // A product build restores only where the tracked scope is approved: there the files a restore
    // may touch are exactly the tracked ones. A whole-folder project is still refused before anything.
    #[cfg(feature = "product-safety")]
    {
        #[cfg(all(feature = "tracking-policy", unix))]
        let tracked = open_session(ctx).is_ok_and(|session| session.project().tracking().is_some());
        #[cfg(not(all(feature = "tracking-policy", unix)))]
        let tracked = false;
        if !tracked { return Err(product_artifact_rollback_refusal("restore")); }
    }
    if let Some(extra) = extra {
        // Domain 명령이 서기 전의 거절도 복구할 Topic 이 있다 — 사용법 하나면 풀린다.
        // The refusal changed nothing, and its next command must not either: following it must
        // never restore (and delete) files the caller only wanted to inspect.
        let what = match extra.as_str() {
            "--dry-run" => text("cmd.restore_no_dry_run").to_string(),
            _ => tr!("cmd.restore_no_arg", extra = format!("{extra:?}")),
        };
        return Err(with_help(
            &Refusal::Usage(Usage::RestoreTakesNoArgument),
            refusal(&what, text("cmd.restore_why"), text("cmd.restore_args_todo"), "gil help artifact/restore"),
        ));
    }

    let session = open_session(ctx)?;
    let done = session.restore().map_err(|err| {
        let said = match err.is_receipt() {
            true => err.to_string(),
            false => refusal(
                text("cmd.restore_failed"),
                &err.to_string(),
                text("cmd.check_where"),
                "gil status",
            ),
        };
        with_help(&Refusal::Session(&err), said)
    })?;
    // **저장하지 않는다.** 복원은 논리 상태를 바꾸지 않는다.
    Ok(restored(&session, &done))
}

/// 복원의 receipt — **개수와 목표, 그리고 그대로 남은 자리.**
///
/// 개별 파일 목록을 기본 출력에 늘어놓지 않는다. 되돌린 파일이 수백 개일 때 그 목록은
/// 다음 수를 가린다. raw manifest·blob 주소도 내보이지 않는다 — 공개 표면은 `snapshot:A*` 다.
fn restored(session: &Session, done: &crate::Restored) -> String {
    let mut out = match done.no_op {
        true => tr!("cmd.restore_noop", world = done.world),
        false => {
            let mut out = tr!("cmd.restored_to", world = done.world);
            for (label, count) in [
                (text("cmd.count.replaced"), done.replaced),
                (text("cmd.count.created"), done.created),
                (text("cmd.count.deleted"), done.deleted),
            ] {
                if count > 0 {
                    out.push_str(&tr!("cmd.count_line", label = label, count = count));
                }
            }
            out
        }
    };
    if let Some(kept) = &done.kept {
        out.push_str(&tr!("cmd.restore_kept", path = kept.display()));
    }

    // **없는 것을 지어내지 않는다.** 열린 자리가 없는 합법적 경계면 Cycle 만 말한다.
    out.push_str(text("cmd.current_position"));
    let cycle = session.project().cycles().current();
    match here_ref(cycle) {
        Some(here) => {
            let kind = cycle
                .step_now_open()
                .and_then(|at| cycle.steps().node(at))
                .map(|node| node.kind.to_string())
                .unwrap_or_default();
            out.push_str(&format!("  {here} · {kind} · open\n"));
        }
        None => out.push_str(&format!("  {} · {}\n", cycle.id().to_ref(), cycle.kind())),
    }
    match session.project().active_will() {
        Some(will) => out.push_str(&tr!("cmd.will_kept", will = will.id())),
        None => {}
    }
    out
}

/// `gil revisit` — **어느 계층을 되돌아가는지는 GIL 이 판정한다.**
///
/// ```text
/// 열린 Cycle 안, 닫힌 Outcome 에 되돌아감이 적혀 있다  → Step 계층
/// 닫힌 Cycle 의 Cycle Report 에 되돌아감이 적혀 있다   → Cycle 계층
/// ```
///
/// **인수를 받지 않는다.** 어디로 갈지는 닫는 순간 Report 에 이미 확정됐고, 여기서 다시
/// 고르게 하면 근거와 이동이 갈린다 — Snapshot 을 고를 수 없는 것과 같은 까닭이다.
#[cfg(feature = "product-safety")]
fn revisit(ctx: &Invocation<'_>, extra: Option<&String>) -> Result<String, String> {
    if extra.is_some() { return Err(text("cmd.revisit_no_arg_short").into()); }
    let mut session = open_session(ctx)?;
    // A closed Outcome inside the open Cycle that recorded a revisit goes back inside this Cycle.
    let cycle = session.project().cycles().current();
    if !cycle.is_closed() && cycle.clone().revisit_step().is_ok() {
        return revisit_step_product(ctx, session);
    }
    let result = session.resume_revisit()?;
    Ok(tr!("cmd.revisited_preserved", result = result))
}

/// Going back inside the open Cycle: the position returns to the Step the Outcome named and the
/// tracked files to that position's world, keeping a copy of what the restore takes away. The move is
/// written only after the files are back, so a refused restore leaves the record where it was.
#[cfg(feature = "product-safety")]
fn revisit_step_product(ctx: &Invocation<'_>, mut session: Session) -> Result<String, String> {
    #[cfg(all(feature = "tracking-policy", unix))]
    let tracked = session.project().tracking().is_some();
    #[cfg(not(all(feature = "tracking-policy", unix)))]
    let tracked = false;
    if !tracked { return Err(text("cmd.step_revisit_untracked").into()); }
    // Both ends are closed Steps (the Outcome left, the Define returned to), so name the position as it is.
    let position = |cycle: &crate::Cycle| cycle.steps().current().map(|id| cycle.step_ref(id).to_string()).unwrap_or_default();
    let from = position(session.project().cycles().current());
    session.revisit_step().map_err(say)?;
    let target = position(session.project().cycles().current());
    let done = session.restore().map_err(|err| err.to_string())?;
    write(&session)?;
    let _ = ctx;
    let mut out = tr!("cmd.step_revisited", marker = text("receipt.marker.step_revisited"), from = from, target = target);
    out.push_str(&restored(&session, &done));
    out.push_str(&next_block(session.project()));
    Ok(out)
}

#[cfg(not(feature = "product-safety"))]
fn revisit(ctx: &Invocation<'_>, extra: Option<&String>) -> Result<String, String> {
    if let Some(extra) = extra {
        return Err(with_help(
            &Refusal::Usage(Usage::RevisitTakesNoArgument),
            refusal(
                &tr!("cmd.revisit_no_arg", extra = format!("{extra:?}")),
                text("cmd.revisit_why"),
                text("cmd.run_without_args"),
                "gil revisit",
            ),
        ));
    }

    let mut session = open_session(ctx)?;
    // **닫힌 Cycle 이면 Cycle 계층이다.** 그 안에는 되돌아갈 Step 자리가 없다.
    if session.project().cycles().current().is_closed() {
        return revisit_cycle(&mut session);
    }
    session.revisit_step().map_err(say)?;
    write(&session)?;
    Ok(where_now(ctx, &session))
}

#[cfg(feature = "product-safety")]
fn product_artifact_rollback_refusal(command: &str) -> String {
    refusal(
        &tr!("cmd.product_rollback.what", command = command),
        text("cmd.product_rollback.why"),
        text("cmd.product_rollback.todo"),
        "gil status",
    )
}

/// Cycle 계층의 되돌아감 — **논리 이동과 세계 복원이 한 명령이다.**
///
/// 저장은 이 안에서 이미 끝난다(②→③ 순서). 그래서 여기서 `write` 를 다시 부르지 않는다 —
/// 부르면 복원이 끝난 뒤 같은 상태를 한 번 더 쓰는 셈이고, 그 사이의 의미가 흐려진다.
#[cfg(not(feature = "product-safety"))]
fn revisit_cycle(session: &mut Session) -> Result<String, String> {
    let done = session.revisit_cycle().map_err(say)?;
    Ok(revisited(session, &done))
}

/// 되돌아감의 receipt — **어디서 갈라졌고, 어디에 섰고, 세계는 어떻게 됐는가.**
///
/// 파일 목록도 내부 주소도 전체 Context 도 내지 않는다. Existence 와 판은 **지금 값을 읽어**
/// 보일 뿐이며, 되돌아감이 새 판을 만든 것처럼 말하지 않는다 — 만들지 않았다.
#[cfg(not(feature = "product-safety"))]
fn revisited(session: &Session, done: &crate::CycleRevisited) -> String {
    let cycles = session.project().cycles();
    let mut out = String::from(text("cmd.revisited_head"));

    let from = cycles
        .node(done.moved.from.into())
        .expect("방금 떠나온 자리는 실재한다");
    let verdict = from
        .report()
        .and_then(|report| report.get("verdict"))
        .unwrap_or(text("cmd.no_verdict"));
    out.push_str(&tr!("cmd.revisit_source", from = done.moved.from, kind = from.kind(), verdict = verdict));
    out.push_str(&tr!("cmd.revisit_target", target = done.moved.target, status = cycles.current().status()));

    out.push_str(text("cmd.artifact_world_head"));
    match done.world.no_op {
        true => out.push_str(&tr!("cmd.world_noop", world = done.world.world)),
        false => {
            out.push_str(&tr!("cmd.world_restored", world = done.world.world));
            for (label, count) in [
                (text("cmd.count.replaced"), done.world.replaced),
                (text("cmd.count.created"), done.world.created),
                (text("cmd.count.deleted"), done.world.deleted),
            ] {
                if count > 0 {
                    out.push_str(&tr!("cmd.count_line_indented", label = label, count = count));
                }
            }
        }
    }

    let existence = session.project().current_existence();
    out.push_str(&tr!("cmd.existence_line", existence = existence.id(), journey = existence.current_journey()));
    out.push_str(&branch_block());
    out
}

/// 되돌아온 자리에서 **지금 실제로 밟을 수 있는 수** — 갈래를 여는 것 하나뿐이다.
#[cfg(not(feature = "product-safety"))]
fn branch_block() -> String {
    let openable = CycleKind::ALL.to_vec();
    tr!("cmd.branch_block", commands = openable
            .iter()
            .map(|kind| format!("gil open {}", kind.as_str()))
            .collect::<Vec<_>>()
            .join("\n  "))
}

/// `gil monitor` — **사람이 지금 상태와 그 근거를 읽는 화면.**
///
/// 순서가 계약이다.
///
/// ```text
/// ProjectSession::open   잠그고 · 복구하고 · 검증된 판을 읽는다
/// session.monitor()      세계를 한 번 관측해 불변 Snapshot 을 만든다
/// drop(session)          ← **여기서 잠금이 풀린다**
/// render_monitor_text    Snapshot 하나만 보고 글을 짓는다
/// ```
///
/// 그리는 동안 프로젝트를 쥐고 있지 않는다. 화면 하나를 만드는 데 걸리는 시간만큼 다른
/// GIL 명령이 막히면, 사람이 보는 창이 곧 도구를 멈추는 자물쇠가 된다.
///
/// **아무것도 바꾸지 않는다.** 저장하지 않고, 세계를 확정하지 않고, 작업 파일을 만지지
/// 않는다 — 프로젝트를 여는 순간의 중단 복구는 Storage Model 의 원자성 복구이지 이 명령의
/// 쓰기가 아니다.
fn monitor(ctx: &Invocation<'_>, extra: Option<&String>) -> Result<String, String> {
    // 세 가지뿐이다 — 한 번 읽기, 저장해 열 문서 하나, 그리고 계속 지켜보기.
    let html = match extra.map(String::as_str) {
        None => false,
        Some("--html") => true,
        Some("--serve") => return watch_here(ctx),
        Some(other) => {
            return Err(refusal(
                &tr!("cmd.monitor_no_arg", other = format!("{other:?}")),
                text("cmd.monitor_why"),
                text("cmd.monitor_todo"),
                "gil monitor · gil monitor --html · gil monitor --serve",
            ));
        }
    };

    // **Snapshot 을 손에 쥐고 세션을 놓는다.** 값은 소유한 것이라 세션보다 오래 산다.
    //
    // 그리는 것은 잠금 밖에서 일어난다 — 두 표현 모두 같은 순서를 지킨다.
    let seen = {
        let session = open_session(ctx)?;
        session.monitor().map_err(say)?
    };
    Ok(match html {
        true => render_monitor_html(&seen),
        false => render_monitor_text(&seen),
    })
}

/// `gil monitor --serve` — **사람이 browser 로 계속 지켜본다.**
///
/// 앞에서 도는 명령이다. 주소를 한 번 적고, 사람이 끝낼 때까지 돈다.
///
/// **browser 를 열어 주지 않는다.** 어느 browser 를 어떤 profile 로 열지는 이 도구가 정할
/// 일이 아니고, 자동으로 열면 그 주소가 그 browser 의 기록에 남는다.
fn watch_here(ctx: &Invocation<'_>) -> Result<String, String> {
    let path = match find_gil(ctx)? {
        Some(Found::State(path)) => path,
        Some(Found::Legacy(path)) => {
            return Err(StoreError::LegacyFormat {
                path: ctx.said_path(&path),
            }
            .to_string());
        }
        None => {
            return Err(tr!("cmd.no_walk_found", path = crate::STATE_PATH));
        }
    };
    let mut server = crate::serve_monitor(rules()?, &path)?;

    // **주소 한 줄뿐이다.** token 을 따로 되풀이하지 않고, 프로젝트 경로도 `.gil` 자리도
    // 창고 주소도 적지 않는다 — 사람이 이 화면을 그대로 붙여 넣을 자리가 있기 때문이다.
    println!("{}", text("cmd.serve.intro"));
    println!("{}", server.url());
    println!();
    if server.blind().is_some() {
        println!("{}", text("cmd.serve.blind"));
        println!();
    }
    println!("{}", text("cmd.serve.valid"));
    println!("{}", text("cmd.serve.quit"));

    server.wait().map_err(|said| {
        refusal(
            &tr!("cmd.serve_busy", said = said),
            text("cmd.serve_busy_why"),
            text("cmd.serve_busy_todo"),
            "gil monitor --serve",
        )
    })?;
    Ok(String::new())
}

/// `gil mcp --serve` — **Agent 가 부를 MCP stdio 표면.**
///
/// 여기서 돌아오면 프로세스가 끝난다. stdout 은 이미 JSON-RPC 가 다 썼으므로 **빈 글자**를
/// 준다 — 한 글자라도 더 적으면 마지막 frame 뒤에 쓰레기가 붙는다.
fn mcp(sub: Option<&str>) -> Result<String, String> {
    match sub {
        Some("--serve") => crate::mcp::serve_stdio().map(|()| String::new()),
        Some(other) => Err(refusal(
            &tr!("cmd.mcp_unknown", other = format!("{other:?}")),
            text("cmd.mcp_only_serve"),
            text("cmd.mcp_agent_door"),
            "gil mcp --serve",
        )),
        None => Err(refusal(
            text("cmd.mcp_missing"),
            text("cmd.mcp_missing_why"),
            text("cmd.mcp_missing_todo"),
            "gil mcp --serve",
        )),
    }
}

fn status(ctx: &Invocation<'_>) -> Result<String, String> {
    // 이름 있는 변수로 받는다 — 임시 값으로 두면 잠금이 언제 떨어지는지가 식(式)의 모양에
    // 달리게 된다. 읽기만 하는 명령도 같은 exclusive 잠금을 **짧게** 쓴다.
    let session = open_session(ctx)?;
    Ok(where_now(ctx, &session))
}

/// `gil cycle …` — 옛 자리. `gil open`·`gil close` 가 두 계층을 함께 판정하므로 더는
/// 기본 경로가 아니지만, 이미 이 이름을 쓰던 손을 끊지 않으려고 남겨 둔다.
fn cycle(ctx: &Invocation<'_>, sub: Option<&str>, argument: Option<&String>) -> Result<String, String> {
    match sub {
        Some("close") => close(ctx, &[]),
        Some("open") => {
            let mut session = open_session(ctx)?;
            match place(&session) {
                Place::Cycle(openable) => open_cycle(ctx, &mut session, argument, &openable, false),
                Place::Branch(openable) => open_cycle(ctx, &mut session, argument, &openable, true),
                // 이미 잠근 것을 넘긴다 — `open()` 을 부르면 같은 프로세스가 잠금을
                // 두 번 잡으려다 스스로를 거절한다.
                _ => open_with(ctx, session, argument),
            }
        }
        Some(other) => Err(refusal(
            &tr!("cmd.cycle_unknown", other = format!("{other:?}")),
            text("cmd.cycle_only"),
            text("cmd.cycle_short_names"),
            "gil open · gil close",
        )),
        None => Err(refusal(
            text("cmd.cycle_missing"),
            text("cmd.cycle_missing_why"),
            text("cmd.cycle_short_names"),
            "gil open · gil close",
        )),
    }
}

// ── 상태에 민감한 도움말 — 읽기만 한다 ────────────────────────────────────

/// `gil close --help` — **지금 자리의 Close 계약만.**
///
/// 이 명령은 상태를 한 글자도 바꾸지 않는다. 저장하지 않고, Report 를 읽지 않고,
/// stdin 을 기다리지 않는다. 그래서 `Session::write` 로 가는 길이 여기엔 없다.
///
/// 실사용 M2C 에서 `gil close --help` 가 **stdin 없는 실제 Close** 로 처리됐다 —
/// 계약을 물어본 사람이 빈 Report 를 낸 것으로 거절당했다. 그 자리가 여기다.
fn close_help(ctx: &Invocation<'_>) -> Result<String, String> {
    let Some(session) = session_for_help(ctx)? else {
        return Ok(no_project_yet("gil close"));
    };
    let cycle = session.project().cycles().current();

    let contract = match place(&session) {
        Place::CloseThisStep => step_contract(cycle),
        Place::CloseThisCycle => cycle_contract(cycle),
        Place::CloseThisChain => {
            let hint = chain_hint(session.project());
            return Ok(if matches!(ctx.input, Input::Body(_)) {
                hint.replacen(&format!("{}.", text("receipt.marker.chain_report")), text("cmd.chain_report_mcp"), 1)
            } else { hint });
        },
        // 닫을 자리가 아니면 **무엇을 먼저 해야 하는지**를 말한다.
        Place::Step(openable) => {
            return Ok(tr!("cmd.help_not_close_step", names = names(&openable)));
        }
        Place::Cycle(_) => {
            return Ok(text("cmd.help_not_close_cycle").to_string());
        }
        Place::Branch(_) => {
            return Ok(text("cmd.help_not_close_branch").to_string());
        }
        Place::Nothing(why) => {
            return Ok(tr!("cmd.help_not_close_nothing", why = why));
        }
    };

    let Some(contract) = contract else {
        return Ok(text("cmd.help_no_contract").to_string());
    };
    let mut skeleton = skeleton_for(&contract, cycle, Some(ctx), Some(session.project()));
    if session.project().visual_state.is_some() {
        if let Some(id) = cycle.step_now_open().filter(|id| cycle.steps().node(*id).is_some_and(|n| n.kind == NodeKind::Verify)) {
            skeleton.push_str(&typed_verify_hint(session.project(), cycle.step_ref(id)));
        }
    }
    let mut out = tr!("cmd.help_close",
        subject = contract.subject(),
        constraints = contract.constraints("  "),
        skeleton = skeleton,
        extra = if session.can_confirm_artifact() { text("cmd.help_close_evidence") } else { "" }
    );
    // 종료 결과를 기록하는 형식(8/9)의 Experiment 자리에서만: 약속을 수행하지 못했을 때 닫는 법.
    // 형식 4–7 과 Interview 의 화면은 이전과 같다 — 쓸 수 없는 입력을 안내하지 않는다.
    if session.project().records_end_results() && cycle.kind() == CycleKind::Experiment {
        if let (Place::CloseThisStep, Some(will)) = (place(&session), session.project().active_will()) {
            out.push_str(&tr!("cmd.help_close_unachieved", will = will.id()));
        }
        // 이미 미달성 종료가 있는 실험이면 Outcome 과 Cycle Report 가 어떻게 닫히는지도 말한다.
        if let Some(ended) = session.project().unachieved_in(cycle.id().to_ref()) {
            out.push_str(&format!("\n{}\n", tr!("guide.unachieved_experiment", will = ended.will().id(), target = ended.will().target())));
        }
    }
    Ok(out)
}

/// `gil open --help` — **지금 자리에서 열 수 있는 것과 그 계약만.**
///
/// 마찬가지로 아무것도 바꾸지 않고 stdin 을 기다리지 않는다.
fn open_help(ctx: &Invocation<'_>) -> Result<String, String> {
    let Some(session) = session_for_help(ctx)? else {
        return Ok(no_project_yet("gil open"));
    };
    let cycle = session.project().cycles().current();

    match place(&session) {
        // 열린 자리가 있으면 여는 법이 아니라 **먼저 할 일**을 말한다.
        Place::CloseThisStep => {
            let here = here_ref(cycle).expect("열려 있는 자리가 있다");
            let will = session.project().active_will();
            let mut out = tr!("cmd.help_not_open_step", here = here);
            if let Some(will) = will {
                out.push_str(&tr!("cmd.help_todo", text = indent(will.next_action())));
                out.push_str(&tr!("cmd.help_done_when", text = indent(will.done_when())));
            }
            out.push_str(text("cmd.help_close_first"));
            Ok(out)
        }
        Place::CloseThisChain => Ok(chain_hint(session.project())),
        Place::CloseThisCycle => Ok(text("cmd.help_not_open_cycle").to_string()),
        Place::Nothing(why) => Ok(tr!("cmd.help_not_open_nothing", why = why)),
        // 실행형 Step — **행동 계약이 필요하다.**
        Place::Step(openable) => {
            let mut out = String::from(text("cmd.help_openable_head"));
            match openable.as_slice() {
                [only] => {
                    out.push_str(&format!("  {only}  {}\n", step_description(cycle, *only)));
                    out.push_str(&tr!("cmd.help_contract", skeleton = action_skeleton(None)));
                }
                many => {
                    out.push_str(&format!("  {}\n", choices(cycle, many)));
                    out.push_str(&tr!("cmd.help_contract", skeleton = action_skeleton(Some(text("cmd.kind_placeholder")))));
                }
            }
            out.push_str(text("cmd.help_you_write"));
            Ok(out)
        }
        // 컨테이너 Cycle — **행동 계약이 필요 없다.**
        Place::Cycle(openable) => Ok(tr!("cmd.help_open_cycle", choices = cycle_choices(&session, &openable))),
        // 되돌아온 자리 — 같은 명령이 **갈래**를 연다.
        Place::Branch(openable) => Ok(tr!("cmd.help_open_branch", choices = cycle_choices(&session, &openable))),
    }
}

/// 저장이 있으면 세우고, 아직 없으면 없다고 답한다 — help 는 없다고 실패하지 않는다.
fn session_for_help(ctx: &Invocation<'_>) -> Result<Option<Session>, String> {
    // MCP's explicit root uses the product record resolver, including Windows private
    // app-data storage. An inline-only existence probe would hide a real Project.
    if let Root::Exact(root) = ctx.root {
        return match crate::open_project_root(rules()?, root) {
            Ok(session) => Ok(Some(session)),
            Err(crate::RootError::NoProjectHere) => Ok(None),
            Err(error) => Err(error.to_string()),
        };
    }
    match find_gil(ctx)? {
        None => Ok(None),
        Some(_) => open_session(ctx).map(Some),
    }
}

/// 아직 프로젝트가 없다 — 일반적인 사용법과 시작하는 법.
fn no_project_yet(command: &str) -> String {
    tr!("cmd.no_project_yet", path = crate::STATE_PATH, command = command)
}

// ── 명령이 돌려주는 영수증 ─────────────────────────────────────────────────

/// 방금 연 자리 — **무엇을 열었고, 닫으려면 무엇이 필요하고, 다음에 무엇을 하는가.**
///
/// 전체 Journey 도 과거 Report 도 여기 다시 싣지 않는다(Agent UX Model §3). 같은 대화에는
/// 이미 있는 것이고, 없다면 그것은 `gil context` 의 몫이다.
fn opened_step(session: &Session, opened: crate::Opened) -> String {
    #[cfg(feature = "world-cycles")]
    let static_files = session.project().world_first() && crate::context::handoff::static_output(
        &session.project().explored("only_at_run_time").unwrap_or_default(),
        &session.project().planned("needs_running").unwrap_or_default());
    #[cfg(not(feature = "world-cycles"))]
    let static_files = false;
    let cycle = session.project().cycles().current();
    let contract = step_contract(cycle);
    let will = session
        .project()
        .active_will()
        .expect("실행형 자리는 Will 과 함께 열린다");

    // `지금 할 일` 과 `완료 조건` 은 방금 저장한 Will 에서 **투영한다** — 여기서 다시 쓰지
    // 않는다. `objective` 는 저장하되 무조건 되풀이하지 않는다(Agent UX Model §4.2).
    let mut out = format!("{}{} · {}\n", text("receipt.opened_lead"), opened.step, opened.kind);
    out.push_str(&tr!("cmd.help_todo", text = indent(will.next_action())));
    out.push_str(&tr!("cmd.help_done_when", text = indent(will.done_when())));
    out.push_str(text("cmd.opened_boundary"));
    if opened.kind == crate::NodeKind::Verify {
        if session.project().visual_state.is_some() {
            out.push_str(&typed_verify_hint(session.project(), opened.step));
        }
        out.push_str(text("cmd.opened_verify_evidence"));
        out.push_str(text("cmd.opened_verify_do"));
    } else {
        out.push_str(text("cmd.opened_no_artifacts"));
    }
    #[cfg(feature = "approved-plan")]
    if opened.kind == crate::NodeKind::Synthesis && session.project().exploration_contract() {
        out.push_str(&tr!("cmd.opened_synthesis_requirements", marker = text("receipt.marker.exploration")));
        // The plan is drawn from the top: the major problems the Interpretation listed are put back
        // here, each to become an item (or a few where the request judges its parts separately).
        // Smaller steps are not items: each Experiment's Define takes the smallest act toward one.
        // Splitting items down to atomic pieces (2026-11-27/28) made many tiny Experiments whose
        // successes each saw only part of an item (round 4, 2026-11-30).
        if !session.project().plan_approved_in_chain() && let Some(listed) = session.project().listed_major_problems() {
            out.push_str(&tr!("cmd.opened_synthesis_tree", majors = indent(listed.trim())));
        }
    }
    // A later Interview's Interpretation sees what is still unsolved and what each last attempt
    // reflected, where it is asked what has not been tried.
    #[cfg(feature = "approved-plan")]
    if opened.kind == crate::NodeKind::Interpretation && session.project().exploration_contract() && session.project().plan_approved_in_chain() {
        let unsolved = session.project().unsolved_items();
        if !unsolved.is_empty() {
            let cycles = session.project().cycles();
            let lines: String = unsolved.iter().map(|(item, last)| {
                let place = if item.part_of.is_empty() { String::new() } else { format!(" [{}]", item.part_of) };
                let tried = last.and_then(|at| cycles.nodes().iter().find(|cycle| cycle.id().to_ref() == at)).map(|cycle| {
                    let report = cycle.report();
                    let said = |field: &str| report.and_then(|r| r.get(field)).map(|v| v.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect::<String>()).unwrap_or_default();
                    format!("{} {}: {}", cycle.id().to_ref(), said("verdict"), said("reflection"))
                }).unwrap_or_else(|| "no Experiment".into());
                // A failure on the item's own observation is told apart from one on an input the
                // work made: only the first shows the item unmet.
                let on_item = session.project().failures_on_item(&item.id);
                let made: Vec<_> = session.project().failures_seen(&item.id).into_iter().filter(|at| !on_item.contains(at)).collect();
                let refs = |list: &[crate::StepRef]| list.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
                let mut failed = if on_item.is_empty() { String::new() } else { tr!("cmd.unsolved_failed_here", refs = refs(&on_item)) };
                if !made.is_empty() { failed.push_str(&tr!("cmd.unsolved_failed_made", refs = refs(&made))); }
                // What each Experiment since the last Interview said its next question was for and
                // what it gave up, read together here where the direction is chosen.
                let short = |said: &str| said.chars().take(160).collect::<String>();
                let directions: String = session.project().directions_since_interview(&item.id).iter().map(|(cycle, verdict, next_from, gave_up)|
                    tr!("cmd.unsolved_direction", cycle = cycle, verdict = verdict, next_from = short(next_from), gave_up = short(gave_up))).collect();
                format!("  {}{place}: {}\n    {tried}\n{failed}{directions}", item.id, item.question)
            }).collect();
            out.push_str(&tr!("cmd.opened_interpretation_unsolved", lines = lines));
        }
        // Before the Chain goes on or closes, the work is looked at as a whole: what each item's
        // Experiments showed, and what the folder holds that the record does not. Item checks one
        // at a time left a method the grader calls unwritten, and a folder left in the project made
        // the submission refused (2026-11-29).
        let outside = session.outside_record();
        let outside = if outside.is_empty() { text("cmd.outside_record_none").to_owned() }
            else { outside.iter().map(|path| format!("    {path}\n")).collect() };
        out.push_str(&chain_ledger(session.project()));
        if static_files {
            out.push_str(&tr!("cmd.static_whole", outside = outside));
        } else {
            out.push_str(&tr!("cmd.opened_interpretation_whole", outside = outside));
        }
    }
    #[cfg(feature = "approved-plan")]
    if opened.kind == crate::NodeKind::Define && session.project().exploration_contract() {
        if let Some(item) = session.project().current_plan_item() {
            out.push_str(&tr!("cmd.opened_define_requirement", marker = text("receipt.marker.exploration"), item = item.id));
            // The item this Define serves, in full: a plan view outside a Synthesis names items by
            // id, place and question only.
            out.push_str(&tr!("cmd.opened_define_item", question = item.question, observation = item.done_when,
                command = if item.command.is_empty() { "—" } else { &item.command }, source = if item.source.is_empty() { "—" } else { &item.source }));
        }
    }
    #[cfg(feature = "approved-plan")]
    if opened.kind == crate::NodeKind::Analysis && session.project().exploration_contract() && cycle.kind() == CycleKind::Experiment {
        out.push_str(text("cmd.opened_analysis_boolean"));
        // The item this Experiment serves, as approved: what was seen is set beside it.
        if let Some(item) = session.project().current_plan_item() {
            if static_files {
                out.push_str(&tr!("cmd.static_item", item = item.id, observation = item.done_when));
            } else {
                out.push_str(&tr!("cmd.opened_analysis_item", item = item.id, observation = item.done_when));
            }
        }
    }
    #[cfg(feature = "approved-plan")]
    if matches!(opened.kind, crate::NodeKind::Verify | crate::NodeKind::Analysis) && session.project().exploration_contract() && cycle.kind() == CycleKind::Experiment {
        out.push_str(text("guide.report_fields"));
    }
    #[cfg(feature = "approved-plan")]
    if session.project().exploration_contract() {
        match opened.kind {
            crate::NodeKind::Verify if cycle.kind() == CycleKind::Experiment => out.push_str(text("guide.verify_change")),
            crate::NodeKind::Outcome if cycle.kind() == CycleKind::Experiment => {
                out.push_str(text("guide.outcome_changed"));
                // Asked at every Outcome, not once: where the next question comes from and what
                // this Experiment traded away. A KS trial closed 44 Experiments as successes while
                // raising one cutoff 40 → 176 against inputs it made just past the last cutoff, and
                // cut its time steps 8192 → 512 to stay under the limit (2026-12-06).
                out.push_str(text("guide.outcome_direction"));
            }
            _ => {}
        }
        if opened.kind == crate::NodeKind::Hypothesis { out.push_str(text("guide.hypothesis_change")); }
    }
    if cycle.kind() == CycleKind::Interview {
        out.push_str(text("cmd.opened_interview_note"));
        // 실행된 Experiment 뒤의 Interview(Closing·재인터뷰)는 결과물을 먼저 보여 준다(Cycle Model §18).
        // 첫 Question 에만 붙인다 — 그 질문이 사용자가 결과를 보고 종료를 판단하는 메시지다.
        if opened.kind == NodeKind::Question && session.project().cycles().has_closed_experiment() {
            out.push_str(text("cmd.opened_closing_note"));
        }
        match opened.kind {
            // Cycle Model §5.1 / §16: the interview deepens a vague wish, the interpretation sorts
            // confirmed facts from the agent's reading, and the proposal is short with small items.
            NodeKind::Question => out.push_str(text("cmd.opened_question_note")),
            NodeKind::Interpretation => out.push_str(text("cmd.opened_interpretation_note")),
            NodeKind::Synthesis if session.project().exploration_contract() =>
                out.push_str(text("cmd.opened_exploration_synthesis")),
            NodeKind::Synthesis => out.push_str(text("cmd.opened_synthesis_note")),
            NodeKind::Outcome => out.push_str(text("cmd.opened_interview_outcome_note")),
            _ => {},
        }
    } else if opened.kind == NodeKind::Define {
        out.push_str(text("cmd.opened_define_note"));
    }
    // World-first order: what the work itself wrote is said again where it is used, in its own
    // words. The first plan is drawn where the work will be judged; a question after it and every
    // check of an item are set beside what that plan said must be running; a Hypothesis reads
    // what the Explore saw happen before the judged part, and after a failure the ways the first
    // Hypothesis named. A general sentence shown 22 times moved nothing (2026-12-09).
    #[cfg(feature = "world-cycles")]
    if session.project().world_first() {
        let project = session.project();
        crate::context::handoff::write(&mut out, project, opened.kind);
        let none = |said: &str| crate::approved_plan::said_none(said).is_some();
        let planned = project.planned("needs_running");
        if cycle.kind() == CycleKind::Interview && opened.kind == NodeKind::Interpretation && !project.plan_approved_in_chain() && project.explored("input_kinds").is_some() {
            out.push_str(text("cmd.opened_world_plan_note"));
        }
        if cycle.kind() == CycleKind::Interview && opened.kind == NodeKind::Synthesis && project.plan_approved_in_chain() {
            out.push_str(text("cmd.opened_synthesis_kept"));
        }
        if cycle.kind() == CycleKind::Interview && opened.kind == NodeKind::Question && project.plan_approved_in_chain() {
            if let Some(planned) = &planned { out.push_str(&tr!("cmd.opened_question_planned", planned = planned.trim())); }
            // By when the work is needed, in the user's words: a Chain closed with an hour left
            // and no word of the time in sight since its first minute (2026-12-09).
            if let Some(deadline) = project.surveyed("deadline").filter(|said| !none(said)) {
                out.push_str(&tr!("cmd.opened_question_deadline", deadline = deadline.trim()));
            }
        }
        if cycle.kind() == CycleKind::Experiment {
            if let Some(item) = project.current_plan_item() {
                let failures = project.failures_seen(&item.id);
                let refs = failures.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
                match opened.kind {
                    // Analysis can only cite evidence already saved by this Verify.
                    NodeKind::Verify => out.push_str(text("cmd.opened_verify_check")),
                    NodeKind::Hypothesis => {
                        if let Some(before) = project.explored("before_judged").filter(|said| !none(said)) {
                            out.push_str(&tr!("cmd.opened_hypothesis_before", before = before.trim()));
                        }
                        match project.first_way(&item.id, "other_ways") {
                            None => out.push_str(text("cmd.opened_hypothesis_ways")),
                            Some(ways) if !failures.is_empty() => out.push_str(&tr!("cmd.opened_hypothesis_own_ways", refs = refs, ways = ways.trim(),
                                switch = project.first_way(&item.id, "switch_when").unwrap_or_default().trim())),
                            Some(_) => {}
                        }
                        // What the Explore saw only at run time, and what the plan said the work
                        // measures then, are read where a method is taken.
                        if let Some(at_run_time) = project.explored("only_at_run_time").filter(|said| !said.trim().is_empty() && !none(said)) {
                            match project.first_way(&item.id, "on_arrival") {
                                None => out.push_str(&tr!("cmd.opened_hypothesis_arrival", at_run_time = at_run_time.trim(),
                                    checks = project.planned("checks_itself").unwrap_or_default().trim(),
                                    how_much = project.explored("how_much").unwrap_or_default().trim())),
                                Some(arrival) if !failures.is_empty() => out.push_str(&tr!("cmd.opened_hypothesis_own_arrival", arrival = arrival.trim())),
                                Some(_) => {}
                            }
                        }
                    }
                    NodeKind::Analysis => {
                        if let Some(said) = cycle.steps().nodes().iter().rev().find(|node| node.kind == NodeKind::Verify && node.is_closed())
                            .and_then(|node| node.report.as_ref()?.get("changed_unplanned")).filter(|said| !said.trim().is_empty() && !none(said)) {
                            out.push_str(&tr!("cmd.opened_analysis_unplanned", said = said.trim()));
                        }
                        if let Some(arrival) = project.first_way(&item.id, "on_arrival").filter(|said| !none(said)) {
                            out.push_str(&tr!("cmd.opened_analysis_arrival", arrival = arrival.trim()));
                        }
                        if let Some(planned) = &planned { out.push_str(&tr!("cmd.opened_analysis_planned", planned = planned.trim())); }
                        out.push_str(text("cmd.opened_analysis_scope"));
                        out.push_str(text("cmd.opened_analysis_check"));
                        // What the Explore read of how the work is met where it is judged, beside
                        // the request's own sentence: the check is held against these.
                        let read = |field: &str| project.explored(field).filter(|said| !said.trim().is_empty()).unwrap_or_else(|| "—".into());
                        out.push_str(&tr!("cmd.opened_analysis_differs", source = if item.source.is_empty() { "—" } else { item.source.trim() },
                            before = read("before_judged").trim(), at_run_time = read("only_at_run_time").trim(), how_much = read("how_much").trim()));
                    }
                    _ => {}
                }
            }
        }
    }
    match (cycle.kind(), opened.kind) {
        (CycleKind::Survey, NodeKind::Question) => out.push_str(text("cmd.opened_survey_question_note")),
        (CycleKind::Survey, NodeKind::Interpretation) => out.push_str(text("cmd.opened_survey_noting_note")),
        (CycleKind::Explore, NodeKind::Verify) => out.push_str(text("cmd.opened_explore_observe_note")),
        (CycleKind::Explore, NodeKind::Analysis) => out.push_str(text("cmd.opened_explore_reading_note")),
        _ => {}
    }
    if opened.kind == NodeKind::Outcome {
        if cycle.kind().reads_world() {
            out.push_str(text("cmd.opened_world_outcome_note"));
        }
        out.push_str(text("cmd.opened_outcome_note"));
    }
    // **닫기 전에 계약을 미리 알려 준다.** 허용값을 오류로 알아내게 두지 않는다
    // (실사용 M2C 보고). 말은 여기서 짓지 않고 문법에서 읽는다.
    if let Some(contract) = &contract
        && !contract.fields().is_empty()
    {
        out.push_str(text("cmd.opened_close_needs"));
        out.push_str(&contract.constraints("  "));
        // What the exploration contract asks beyond the grammar is listed here too: left out, every
        // trial was refused for the same fields on its first Experiment and again after each
        // context compaction (2026-11-30).
        write_extra_fields(&mut out, &contract, opened.kind, session.project());
    }
    // What the self holds long-term, where it can change the next check (decided 2026-12-15).
    #[cfg(feature = "self-model")]
    if let Some(said) = crate::context::self_open(session.project(), opened.kind) {
        out.push_str(&said);
    }
    // **`실행` 블록을 두지 않는다.** 여기서 `gil close` 를 강조하면 실제 작업 전에 Node 부터
    // 닫는 오류가 난다(Agent UX Model §4.2) — 다음 수는 CLI 가 아니라 실제 세계에 있다.
    out
}

/// Whether the Step just closed is an Outcome whose verdict is failure.
#[cfg(feature = "self-model")]
fn failed_outcome(project: &crate::Project, closed: &crate::Closed) -> bool {
    if closed.kind != NodeKind::Outcome {
        return false;
    }
    let Some(cycle) = project.all_cycles().find(|cycle| cycle.id().to_ref() == closed.step.cycle()) else { return false };
    cycle.steps().nodes().iter()
        .find(|node| cycle.step_ref(node.id) == closed.step)
        .and_then(|node| node.report.as_ref())
        .and_then(|report| report.get("verdict"))
        .is_some_and(|verdict| verdict.trim().starts_with("failure"))
}

fn opened_cycle(session: &Session) -> String {
    let cycles = session.project().cycles();
    let cycle = cycles.current();
    let mut out = format!("{}{} · {}", text("receipt.opened_lead"), cycle.id().to_ref(), cycle.kind());
    match cycle.parent() {
        Some(parent) => out.push_str(&tr!("cmd.parent_suffix", parent = parent.to_ref())),
        None => out.push('\n'),
    }
    // **갈래로 열렸다면 그 사실을 말한다.** 부모만 보면 평범하게 이어 난 것과 구별되지
    // 않는데, 이 Cycle 은 어느 실패에서 갈라진 것이다.
    if let Some(from) = cycle.revisit_from() {
        out.push_str(&tr!("cmd.branch_source", from = from.to_ref()));
    }
    #[cfg(feature = "world-cycles")]
    crate::context::handoff::write(&mut out, session.project(), NodeKind::CycleEntry);
    if cycle.kind() == CycleKind::Experiment {
        out.push_str(text("cmd.opened_experiment_scope"));
    }
    #[cfg(feature = "approved-plan")]
    if let Some(item) = session.project().current_plan_item() {
        match session.project().exploration_contract() {
            // 탐색 계약: 이 Experiment 는 승인 요구에 **기여하는** 작은 질문이다. 항목 큐 계약의
            // 「항목과 같은 문제·완료 범위」 안내는 여기에 쓰지 않는다.
            true => out.push_str(&tr!("cmd.opened_requirement", marker = text("receipt.marker.exploration"), item = item.id)),
            false => out.push_str(&tr!("cmd.opened_plan_item", item = item.id)),
        }
    }
    out.push_str(&tr!("cmd.entry_world", snapshot = cycle.entry_snapshot()));
    out.push_str(&visual_project(session.project()));
    out.push_str(&next_block(session.project()));
    out
}

/// One line for a project that keeps image reports, and nothing for one that does not: the
/// guidance on citing images rides on this line. Told in every project, it led agents to send
/// expected_owner where no image is kept (2026-11-30).
fn visual_project(project: &crate::Project) -> String {
    if project.visual_state.is_none() { return String::new(); }
    tr!("cmd.visual_project", marker = text("receipt.marker.visual_project"), format = crate::store::format_of(project))
}

fn closed_step(session: &Session, closed: &crate::Closed) -> String {
    let project = session.project();
    // 방금 낸 판을 한 줄로 적는다 — 방금 제출한 Report 도 Will 전체도 되풀이하지 않는다.
    let next = format!("{}{}", visual_project(project), next_block(project));
    #[cfg(feature = "world-cycles")]
    let next = if project.world_first() && closed.kind == NodeKind::Analysis {
        let key = if project.cycles().current().kind() == CycleKind::Explore { "handoff.observe" } else { "handoff.next" };
        format!("{}{next}", text(key))
    } else { next };
    match closed.result {
        // 형식 4–7 과 달성 닫기의 receipt 는 이전과 같은 글자다.
        crate::EndResult::Achieved => tr!("cmd.closed_step", lead = text("receipt.closed_lead"), step = closed.step, kind = closed.kind, journey = closed.journey, next = next),
        // 미달성은 **무엇이 어떻게 끝났는지**와, 이 실험이 이제 어떻게 닫히는지를 함께 말한다.
        crate::EndResult::Unachieved => tr!("cmd.closed_step_unachieved", lead = text("receipt.closed_lead"), step = closed.step, kind = closed.kind,
            will = closed.will, journey = closed.journey, cycle = closed.step.cycle(), next = next),
    }
}

fn closed_cycle(session: &Session, closed: &crate::ClosedCycle) -> String {
    let (here, kind) = (closed.cycle, closed.kind);
    let cycles = session.project().cycles();
    let cycle = cycles.current();
    let verdict = cycle
        .report()
        .and_then(|report| report.get("verdict"))
        .unwrap_or("");

    // 컨테이너는 판을 만들지 않는다 — 그때 서 있던 판을 그대로 provenance 로 적었다.
    let mut out = tr!("cmd.closed_cycle_head", lead = text("receipt.closed_lead"), here = here, kind = kind, verdict = verdict, journey = closed.journey);
    if let Some(chain) = session.project().current_chain().filter(|chain| chain.awaiting_report()) {
        out.push_str(&chain.close_hint());
        return out;
    }
    // 탐색 계약의 Chain 이면 닫힌 자리마다 그 계약의 다음 수를 한 줄로 덧붙인다. 항목 큐
    // 계약과 승인 원장 없는 Chain 의 receipt 는 그대로다.
    let exploration = session.project().exploration_contract();
    let note = |key: &str| crate::locale::fill(text(key), &[("marker", &text("receipt.marker.exploration") as &dyn std::fmt::Display)]);
    // **적어 둔 방향이 곧 다음 수다.** 되돌아감도 자식을 여는 것과 같은 자격으로 밟는다.
    if cycles.can_revisit() {
        if cfg!(feature = "product-safety") {
            out.push_str(&tr!("cmd.closed_cycle_revisit_product", marker = text("receipt.marker.revisit")));
        } else {
            out.push_str(&tr!("cmd.closed_cycle_revisit_dev", marker = text("receipt.marker.revisit")));
        }
        if exploration { out.push_str(&note("cmd.exploration_after_failure")); }
        return out;
    }
    match cycles.why_not_open_child() {
        None => {
            match kind {
                CycleKind::Interview => out.push_str(text("cmd.closed_interview_note")),
                CycleKind::Survey => out.push_str(text("cmd.closed_survey_note")),
                CycleKind::Explore => out.push_str(text("cmd.closed_explore_note")),
                CycleKind::Experiment => {}
            }
            out.push_str(&tr!("cmd.closed_openable", heading = text("receipt.openable_heading"), choices = cycle_choices(session, &session.project().offered_cycle_kinds())));
            if exploration {
                match kind {
                    CycleKind::Interview => out.push_str(&note("cmd.exploration_after_interview")),
                    CycleKind::Experiment => out.push_str(&note("cmd.exploration_after_success")),
                    CycleKind::Survey | CycleKind::Explore => {}
                }
            }
        }
        Some(why) => {
            out.push_str(&tr!("cmd.closed_blocked", why = why));
        }
    }
    out
}

/// 다음에 열 수 있는 것 — 하나면 `gil open`, 여럿이면 고르라고 한다.
///
/// 열 수 있는 종류는 [`Project::openable_here`](crate::Project::openable_here) 에게 묻는다 —
/// 미달성 종료가 있는 실험에서 Analysis 뒤에 `hypothesis` 를 권하지 않는다.
fn next_block(project: &crate::Project) -> String {
    let cycle = project.cycles().current();
    let openable = project.openable_here();
    let mut out = String::new();
    if cycle.kind() == CycleKind::Interview {
        // A Closing Interview leads to the Chain Report, never to execution work. Which one this
        // is comes from the approved Synthesis on record, not from a guess.
        match (cycle.approved_chain_verdict(), cycle.can_close(), openable.as_slice() == [NodeKind::Outcome]) {
            (Some((_, verdict)), true, _) => out.push_str(&tr!("cmd.next_interview_wrap_cycle_closing", verdict = verdict)),
            (Some((target, verdict)), false, true) => out.push_str(&tr!("cmd.next_interview_wrap_outcome_closing", target = target, verdict = verdict)),
            (None, true, _) => out.push_str(text("cmd.next_interview_wrap_cycle")),
            (None, false, true) => out.push_str(text("cmd.next_interview_wrap_outcome")),
            _ => {}
        }
    }
    // A closed Outcome that recorded a revisit inside this Cycle: going back is the next move.
    if !cycle.is_closed() && cycle.clone().revisit_step().is_ok() {
        let target = cycle.steps().current().and_then(|at| cycle.steps().node(at)).and_then(|node| node.report.as_ref())
            .and_then(|report| report.get("next_direction.target_node_ref")).unwrap_or_default().to_string();
        out.push_str(&tr!("cmd.next_step_revisit", marker = text("receipt.marker.revisit"), target = target));
        return out;
    }
    // A failed Outcome that chose to keep the world: the next move is a new Hypothesis below it.
    if !cycle.is_closed() && cycle.steps().carried_forward_here() && openable.as_slice() == [NodeKind::Hypothesis] {
        out.push_str(&tr!("cmd.next_carry_forward", marker = text("receipt.marker.carry_forward")));
        return out;
    }
    out.push_str(&match openable.as_slice() {
        [] if cycle.can_close() => {
            let report = cycle.close_contract().map(|contract| skeleton_for(&contract, cycle, None, Some(project))).unwrap_or_default();
            let report = if cycle.kind().reads_world() {
                format!("{}{}", text("cmd.next_world_wrap_cycle"), report)
            } else { report };
            tr!("cmd.next_close_cycle", marker = text("receipt.marker.close_cycle"), report = report)
        }
        [] => tr!("cmd.next_blocked", marker = text("receipt.marker.blocked")),
        [_only] => tr!("cmd.next_open_one", prefix = text("receipt.openable_prefix"), names = names(&openable)),
        many => tr!("cmd.next_open_many", heading = text("receipt.openable_heading"), choices = choices(cycle, many)),
    });
    out
}

/// 여러 종류가 가능할 때 — 이름과 **그 자리가 무엇을 하는 자리인지.**
///
/// 설명을 여기 옮겨 적지 않는다. Kind 가 늘면 `gil-spec.yaml` 한 자리만 고치면 화면도
/// 함께 는다(Agent UX Model §4.2) — Cycle Kind 를 고르는 자리와 같은 규칙이다.
fn choices(cycle: &crate::Cycle, kinds: &[NodeKind]) -> String {
    let width = kinds
        .iter()
        .map(|kind| kind.as_str().len())
        .max()
        .unwrap_or(0);
    kinds
        .iter()
        .map(|kind| {
            format!(
                "{:<width$}  {}",
                kind.as_str(),
                step_description(cycle, *kind),
                width = width
            )
        })
        .collect::<Vec<_>>()
        .join("\n  ")
}

/// 그 Step Kind 가 무엇을 하는 자리인지 — **문법이 갖는 한 줄.**
fn step_description(cycle: &crate::Cycle, kind: NodeKind) -> &str {
    cycle
        .rules()
        .rules(cycle.kind(), kind)
        .map(|rules| crate::locale::spec(&rules.description))
        .unwrap_or_default()
}

/// 거절 — **무엇이 · 왜 · 지금 무엇을 · 다음 명령.** 넷을 늘 갖춘다.
///
/// 짧게 만들려고 까닭이나 복구를 빼지 않는다(Agent UX Model §9). 전체 문맥을 붙이지도
/// 않는다 — 복구에 필요한 국소 정보만.
fn refusal(what: &str, why: &str, todo: &str, run: &str) -> String {
    tr!("cmd.refusal", what = what, why = indent(why), todo = indent(todo), run = run)
}

/// 여러 줄짜리 토막을 한 단 들여쓴다 — 뒷줄이 제목처럼 보이지 않게.
fn indent(text: &str) -> String {
    text.lines()
        .map(|line| match line.is_empty() {
            true => String::new(),
            false => format!("  {line}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 지금 열려 있는 Step 을 닫는 계약. 열린 자리가 없으면 없다.
fn step_contract(cycle: &crate::Cycle) -> Option<CloseContract> {
    let walk = cycle.steps();
    let node = walk.node(walk.current()?)?;
    if node.is_closed() { return None; }
    let mut contract = cycle.step_contract(node.id, node.kind)?;
    if node.kind == NodeKind::Verify { contract.include_evidence_files(); }
    Some(contract)
}

/// Cycle 자신을 닫는 계약 — `outcome_ref` 는 **가리켜야 하는 그 주소**가 이미 정해져 있다.
fn cycle_contract(cycle: &crate::Cycle) -> Option<CloseContract> {
    cycle.close_contract()
}

/// The Chain Report as it is to be written here: the grammar's own fields, and under the exploration
/// contract the shared form (analysis, reflection, direction) with what the record shows per item.
fn chain_hint(project: &crate::Project) -> String {
    let mut hint = project.current_chain().unwrap().close_hint();
    #[cfg(feature = "approved-plan")]
    if project.exploration_contract() {
        hint.push_str(text("chain.close_hint_more"));
        hint.push_str(&closing_statement(project, None));
        hint.push_str(&chain_ledger(project));
    }
    hint
}

/// Read only this Chain's accepted closing Synthesis. No proposed or rejected drafts.
#[cfg(feature = "approved-plan")]
pub(crate) fn closing_statement(project: &crate::Project, basis: Option<&str>) -> String {
    let Some(chain) = project.current_chain() else { return String::new() };
    for cycle in chain.cycles().nodes().iter().rev() {
        for node in cycle.steps().nodes().iter().rev() {
            if node.kind != crate::NodeKind::Synthesis { continue; }
            let Some(report) = &node.report else { continue };
            let step = cycle.step_ref(node.id).to_string();
            if basis.is_some_and(|wanted| wanted != step) || report.get("approved") != Some("yes")
                || !matches!(report.get("chain_verdict"), Some("success" | "failure")) { continue; }
            if let Some(statement) = report.get("statement") {
                return format!("  > {step} · closing.statement = {}\n", statement.replace('\n', "\n  > "));
            }
        }
    }
    String::new()
}

/// Rebuild from accepted records only. A closing decision is separate from external evaluation.
#[cfg(feature = "approved-plan")]
pub(crate) fn final_review(project: &crate::Project, include_summary: bool) -> String {
    let Some((state, chain)) = project.approved_plan().zip(project.current_chain()) else { return String::new() };
    let Some(report) = chain.report() else { return String::new() };
    let basis = report.get("closing_synthesis_ref").unwrap_or("");
    let approved = state.proposals.iter().rev().find(|p| p.synthesis_ref == basis
        && p.receipt.as_ref().is_some_and(|r| r.decision == crate::approved_plan::Decision::Approve));
    let source = approved.and_then(|p| p.receipt.as_ref()).map(|r| r.source.as_str()).unwrap_or("?");
    let mut out = format!("\n{}\n  > {basis} · receipt.source = {source}\n", text("chain.final_limits"));
    if let Some(verdict) = report.get("verdict") {
        out.push_str(&format!("  > chain_verdict = {verdict}\n"));
    }
    // Use the closed step itself. Revision requests can share its reference.
    out.push_str(&closing_statement(project, Some(basis)));
    for key in ["handoff_summary", "analysis", "reflection", "next_direction.reason"] {
        if !include_summary && key == "handoff_summary" { continue; }
        if let Some(value) = report.get(key) {
            out.push_str(&format!("  > {key} = {}\n", value.replace('\n', "\n  > ")));
        }
    }
    out.push_str(&chain_ledger(project));
    for (item, _) in project.unsolved_items() {
        out.push_str(&format!("  > {} · {} · {:?}\n", text("chain.unresolved"), item.id, item.done_when));
    }
    out
}

/// What the record shows for each item of the Chain's plan: the Experiments linked to it and how
/// each was judged. Facts for the Chain Report's analysis; the judgment stays the agent's.
#[cfg(feature = "approved-plan")]
fn chain_ledger(project: &crate::Project) -> String {
    let Some((state, chain)) = project.approved_plan().zip(project.current_chain()) else { return String::new() };
    let Some(plan) = state.active(chain) else { return String::new() };
    let mut lines = String::new();
    for item in &plan.draft.items {
        let judged: Vec<String> = state.linked(&item.id).filter_map(|link| {
            let cycle = chain.cycles().nodes().iter().find(|cycle| cycle.id().to_ref().to_string() == link.cycle_ref)?;
            let mut row = format!("{} {} (rev {})", link.cycle_ref, cycle.report().and_then(|report| report.get("verdict")).unwrap_or("open"), link.revision);
            if let Some(here) = cycle.steps().current() {
                if let Some(node) = cycle.steps().lineage(here).unwrap_or_default().into_iter().rev()
                    .find(|node| node.kind == crate::NodeKind::Analysis && node.report.is_some()) {
                    row.push_str(&format!(" {}", cycle.step_ref(node.id)));
                    for (key, label) in [("against_item", "against the item"), ("unverified", "unverified")] {
                        if let Some(value) = node.report.as_ref().and_then(|r| r.get(key)) {
                            row.push_str(&format!(" — {label}: {}", value.split_whitespace().collect::<Vec<_>>().join(" ")));
                        }
                    }
                }
            }
            Some(row)
        }).collect();
        let place = if item.part_of.is_empty() { String::new() } else { format!(" [{}]", item.part_of) };
        lines.push_str(&format!("  {}{place}: {}\n", item.id, if judged.is_empty() { "no Experiment".to_owned() } else { judged.join(", ") }));
    }
    tr!("chain.close_ledger", lines = lines)
}

pub(crate) fn write_extra_fields(out: &mut String, contract: &CloseContract, kind: NodeKind, project: &crate::Project) {
    let mut extra = serde_json::json!({});
    exploration_fields(&mut extra, kind.as_str(), Some(project));
    let listed = contract.field_names();
    if let Some(extra) = extra.as_object() {
        for (field, hint) in extra.iter().filter(|(field, _)| !listed.contains(&field.as_str())) {
            out.push_str(&format!("  {field}: {}\n", hint.as_str().unwrap_or_default().replace('\n', " ")));
        }
    }
}

/// The fields an exploration Chain asks of a Verify and an Analysis beyond the grammar's own, shown
/// in the skeleton a refusal carries: an agent rewrites its Report from that skeleton, so a field
/// that is required but missing from it is left out again and again.
fn exploration_fields(report: &mut serde_json::Value, subject: &str, project: Option<&crate::Project>) {
    #[cfg(feature = "approved-plan")]
    if let (Some(project), Some(fields)) = (project.filter(|p| p.exploration_contract()), report.as_object_mut()) {
        let interview = project.current_cycle().kind() == CycleKind::Interview;
        // The two world-reading kinds say in the skeleton what each field holds.
        match (project.current_cycle().kind(), subject) {
            (CycleKind::Survey, kind) if kind.contains("interpretation") => {
                fields.insert("told_given".into(), "none | what the user said is given: data, code, how it is run, where the real input comes from".into());
                fields.insert("real_input".into(), "none | what the user said about the input the delivered work will really receive: who makes it, its kinds and sizes".into());
                fields.insert("judged_by".into(), "none | what the user said will run the delivered work and decide the result, and by what measure".into());
                fields.insert("reference".into(), "none | what the user named to compare against or build on (a library and version, a tool, an earlier result) and where it can be got".into());
                fields.insert("look_first".into(), "none | where the user said to look first".into());
                fields.insert("keep_out".into(), "none | traps the user named and what must not be touched".into());
                fields.insert("deadline".into(), "none: the user was asked and named no time | by when the user needs the work or how long there is, in their words, and what they said is taken as the result when the time runs out".into());
                fields.insert("user_unknown".into(), "none | what the user said they do not know".into());
            }
            (CycleKind::Explore, kind) if kind.contains("analysis") => {
                fields.insert("given".into(), "files, tools, reference implementation, existing test setup".into());
                fields.insert("ran".into(), "what was run and what it showed, citing the evidence files".into());
                fields.insert("reference".into(), "none named | what the request names to compare against or build on, where it was got (outside the project folder) and what running it showed".into());
                fields.insert("only_at_run_time".into(), "none for static files | for a running process, what exists only when the delivered work runs, and what the delivered work itself can call or measure of it then; what calls its entry point when it is judged, from where, and what is not running there".into());
                fields.insert("before_judged".into(), "none: nothing of the delivered work runs before the part that is judged | what happens before the judged or measured part begins in which the delivered work is already called or its inputs are built through it (objects constructed through its classes, set-up, loading), and what it could have ready by then".into());
                fields.insert("how_much".into(), "not said: the request does not say how much the work is handed when it is judged | what the request says of it (how many, how many different values, how large), in its words".into());
                fields.insert("input_kinds".into(), "one line per kind of real input the request's words allow (each answer of a yes/no, each form, each size): <kind> — seen in <evidence file> | not seen".into());
                fields.insert("by_answer".into(), "none: the delivered work returns no fixed set of answers | one line per answer it can return on the real input (True / False, accept / reject, each class): <answer> — an input made to give it, seen in <evidence file>, with the request's measure on it | not seen".into());
                fields.insert("measure".into(), "none | for each goal, cite coverage, observed relations, counterexamples and limits. For static files distinguish existing values from ground truth. Per kind, what the request's own measure (time, error, pass or fail) came to on the reference or the existing code; kinds that differ in it are different problems".into());
                fields.insert("not_seen".into(), "none | <unseen input kind> — how the next Verify obtains or builds it here. A missing deliverable does not excuse skipping available inputs. If only a new explanation or method remains to test on observed inputs, write none and test it in Experiment. Check input_kinds and by_answer first.".into());
                fields.insert("cannot_be_seen".into(), "none | <kind> — why nothing here can show it. Use the exact input_kinds or by_answer label for each unavailable kind on its own line".into());
                fields.insert("told_vs_seen".into(), "none | what the Survey was told that was confirmed, seen otherwise, or not checked".into());
                fields.insert("unanswered".into(), "none | what the world does not answer and the user must be asked".into());
            }
            _ => {}
        }
        if subject.contains("verify") {
            fields.insert("command".into(), "…".into());
            fields.insert("observed".into(), "…".into());
            if project.plan_document().is_some() { fields.insert("plan_document".into(), PLAN_DOCUMENT_PATH.into()); }
        }
        if interview && subject.contains("interpretation") && project.plan_approved_in_chain() && !project.unsolved_items().is_empty() {
            fields.insert("untried".into(), "for each unsolved problem, a method not yet tried (a stand-in for a check that cannot be made here counts) | none".into());
            fields.insert("why_nothing_more".into(), "with untried none only: why nothing more can be tried".into());
        }
        if interview && subject.contains("interpretation") && project.plan_approved_in_chain() && project.unsolved_items().is_empty() {
            fields.insert("untried".into(), "nothing is unsolved: leave this out to close the Chain, or name what must still run first (such as the whole check on the final files); it becomes a new item".into());
        }
        if interview && subject.contains("interpretation") && project.plan_approved_in_chain() {
            fields.insert("whole_check".into(), "when this may close the Chain: the cycle:C… of the Experiment that ran the whole deliverable as it will be judged on the files as they are now, and what it showed".into());
            fields.insert("outside_record".into(), "for each path the receipt listed outside the record: belongs in what is delivered or not | none".into());
        }
        if interview && subject.contains("interpretation") && !project.plan_approved_in_chain() {
            fields.insert("major_problems".into(), "M1: <a result the request asks for> — judged by <what shows it is done>\nM2: …".into());
            fields.insert("anti_goals".into(), "what would make this a failure even though it runs".into());
            fields.insert("edge_cases".into(), "inputs and conditions the request implies but does not spell out, one per line".into());
            fields.insert("hardest".into(), "the part most likely to fail, and why".into());
            fields.insert("not_observable_here".into(), "none | what cannot be observed here, what that leaves unknown about the real input, and what the delivered work does about it when it runs (what it measures then, how it adjusts, what margin it keeps)".into());
        }
        #[cfg(feature = "world-cycles")]
        if project.world_first() {
            if interview && subject.contains("interpretation") && !project.plan_approved_in_chain() && project.explored("input_kinds").is_some() {
                fields.insert("needs_running".into(), "none: the delivered work does its work in the process that calls it | everything that must be running or present where it is called (a server, a service, another process, a file made elsewhere), each with whether the Explore's only_at_run_time saw it there".into());
                fields.insert("checks_itself".into(), "what the delivered work measures on its real input when it runs (a residual, a held-out part, a count against what was expected) and what it does when the measure is bad | none — why nothing of the real input can be measured then".into());
            }
            let item = project.current_plan_item().filter(|_| project.current_cycle().kind() == CycleKind::Experiment);
            if let Some(item) = item.filter(|_| subject.contains("hypothesis")) {
                if project.first_way(&item.id, "other_ways").is_none() {
                    fields.insert("asks".into(), "what the problem itself asks of any method, read from its own terms before a method is taken (what makes it stiff, slow, large or ambiguous, what is fixed before the judged part begins)".into());
                    fields.insert("other_ways".into(), "ways of another kind than the one taken, one per line, each with what it would cost and what it would gain | none — why the problem allows one kind only".into());
                    fields.insert("switch_when".into(), "the result that would move this work to which of those ways".into());
                    if project.explored("only_at_run_time").is_some_and(|said| !said.trim().is_empty() && crate::approved_plan::said_none(&said).is_none()) {
                        fields.insert("on_arrival".into(), "what the delivered work measures on the input it first meets when it runs, over the whole of what is judged and not only where it begins; what it does when that measure is bad; how much of the time it is allowed it uses, what its time grows with as it is handed more (per point, per different value), and what it does when that would pass the limit | none — why this item meets nothing first at run time".into());
                    }
                } else if !project.failures_seen(&item.id).is_empty() {
                    fields.insert("switch_answer".into(), "came: <the measure beside what switch_when named>, and the way taken now or why the one in hand stays | not come: <the measure that shows it>".into());
                    fields.insert("largest_left".into(), "of what the failed check still shows (time, error, failing cases), the largest part and where it was measured | none: the failure was not a measure".into());
                }
            }
            if item.is_some() && subject.contains("analysis") {
                if project.planned("needs_running").is_some() {
                    fields.insert("started_or_replaced".into(), "none | everything this check started for itself (a server, a service, another process) or put a stand-in in place of (a mock, a stub, a fake), each by name".into());
                }
                fields.insert("spread".into(), "none: the condition is not a number against a line | the values of the same check run again on the same inputs, lowest to highest; a range that crosses the line is not met".into());
                fields.insert("check_differs".into(), "none: this check meets the work as the request's sentence and the Explore's lines say it is met | each difference: what its input was built through, how much it was handed, what it measured, against what those lines say".into());
                fields.insert("check_checked".into(), "<custom check: known case, expected result, actual result, evidence path> | none: <original check file path or exact item command, only if that is the check>".into());
            }
        }
        if subject.contains("hypothesis") {
            fields.insert("change".into(), "what you will change, in which files".into());
        }
        #[cfg(feature = "world-cycles")]
        if project.world_first() && subject.contains("verify") && project.current_cycle().kind() == CycleKind::Experiment && project.current_plan_item().is_some() {
            fields.insert("changed_unplanned".into(), "none: this Verify changed only the files the Hypothesis's change named | for each other file it changed: what changed and why, and which check ran after it on an input that holds what the change looks at".into());
        }
        if subject.contains("outcome") && project.current_cycle().kind() == CycleKind::Experiment {
            fields.insert("changed".into(), "on failure: what this Experiment changed in the files".into());
            fields.insert("next_from".into(), "the sentence of the request the next question (after a failure: the next Hypothesis) serves, in the request's words | none: it follows only from a test this work made, and why it is still worth doing".into());
            fields.insert("gave_up".into(), "none | what this Experiment gave up for what it gained, and whether the request makes that trade".into());
            // An Outcome hands on to the Cycle Report, or goes back inside this Cycle to its Define to
            // try another Hypothesis; the skeleton offers both, as the grammar does.
            fields.insert("next_direction.action".into(), "close_cycle | revisit | carry_forward".into());
            if let Some(define) = crate::StepRef::new(project.current_cycle().id().to_ref(), 1) {
                fields.insert("next_direction.target_node_ref".into(), format!("with revisit only: {define}").into());
            }
            fields.insert("verdict".into(), "success | failure | inconclusive".into());
        }
        // The Cycle Report repeats the Outcome's verdict, and the verdict decides the direction: a
        // failure goes back to the Cycle this one was opened from, a success hands on.
        let cycle = project.current_cycle();
        if subject.starts_with("cycle:") && cycle.kind() == CycleKind::Experiment
            && let Some(verdict) = cycle.steps().nodes().iter().rev().filter(|node| node.kind == NodeKind::Outcome)
                .find_map(|node| node.report.as_ref()).and_then(|report| report.get("verdict")) {
            fields.insert("verdict".into(), verdict.into());
            fields.insert("analysis".into(), "what was established and what was not, against the Define".into());
            fields.insert("reflection".into(), "why it went that way; what you would do differently".into());
            if verdict == "failure" {
                fields.insert("next_direction.action".into(), "revisit".into());
                if let Some(parent) = cycle.parent() {
                    fields.insert("next_direction.target_cycle_ref".into(), parent.to_ref().to_string().into());
                }
            } else {
                fields.insert("next_direction.action".into(), "open_child".into());
            }
        }
        if subject.contains("analysis") && project.current_cycle().kind() == CycleKind::Experiment {
            for answer in ["problem_solved", "success_condition_met"] { fields.insert(answer.into(), "true | false | unknown".into()); }
            fields.insert("unverified".into(), "none (exactly, put scope notes in interpretation) | what the original Define required but this Verify did not show; no true answer while a gap remains".into());
            if project.current_plan_item().is_some() {
                fields.insert("against_item".into(), "same as the item's observation | what of it this did not show, and how what was seen is weaker or different".into());
            }
        }
    }
    let _ = (report, subject, project);
}

fn skeleton_for(contract: &CloseContract, cycle: &crate::Cycle, ctx: Option<&Invocation<'_>>, project: Option<&crate::Project>) -> String {
    let last = cycle
        .steps()
        .current()
        .map(|id| cycle.step_ref(id).to_string());
    let fill = |field: &str| match field {
        "outcome_ref" => last.clone(),
        "next_direction.action" if cycle.can_close() && cycle.rules().supports_chain_closing()
            && cycle.closing_synthesis(&Report::new().with("verdict", "success").with("next_direction.action", "close_chain")).is_ok() => Some("close_chain".into()),
        _ => None,
    };
    let mut hint = match ctx {
        Some(Invocation { root: Root::Exact(root), input: Input::Body(_) }) => {
            let mut report = crate::mcp::body::to_object(&contract.report_body(fill));
            exploration_fields(&mut report, contract.subject(), project);
            tr!("cmd.skeleton_mcp", json = serde_json::to_string_pretty(&serde_json::json!({"project_root":root,"report":report})).unwrap())
        }
        // The receipt after a close shows the same fields a refusal's skeleton would: without the
        // Cycle Report's analysis and reflection every trial was refused once for them (2026-12-01).
        _ => {
            let mut hint = contract.skeleton(fill);
            if project.is_some() {
                let mut report = crate::mcp::body::to_object(&contract.report_body(fill));
                let grammar: Vec<String> = report.as_object().map(|fields| fields.keys().cloned().collect()).unwrap_or_default();
                exploration_fields(&mut report, contract.subject(), project);
                let more: String = report.as_object().into_iter().flatten().filter(|(name, _)| !grammar.contains(name))
                    .map(|(name, value)| format!("  {name}: {}\n", value.as_str().unwrap_or("…"))).collect();
                if !more.is_empty() { hint = hint.replacen("  EOF", &format!("{more}  EOF"), 1); }
            }
            hint
        }
    };
    if contract.subject().contains("outcome") {
        hint.push_str(text("cmd.skeleton_outcome"));
    } else if contract.subject().starts_with("cycle:") {
        hint.push_str(text("cmd.skeleton_cycle"));
        if cycle.rules().supports_chain_closing() && cycle.kind() == CycleKind::Interview {
            hint.push_str(text("cmd.skeleton_close_chain"));
        }
    }
    if cycle.rules().supports_chain_closing() && cycle.step_now_open()
        .and_then(|id| cycle.steps().node(id)).is_some_and(|node| node.kind == NodeKind::Synthesis) {
        hint.push_str(text("cmd.skeleton_chain_verdict"));
    }
    hint
}

fn names(kinds: &[NodeKind]) -> String {
    kinds
        .iter()
        .map(|kind| kind.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn cycle_names(kinds: &[CycleKind]) -> String {
    kinds
        .iter()
        .map(|kind| kind.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// 지금 열려 있는 자리의 주소.
fn here_ref(cycle: &crate::Cycle) -> Option<crate::StepRef> {
    let walk = cycle.steps();
    let node = walk.node(walk.current()?)?;
    match node.is_closed() {
        true => None,
        false => Some(cycle.step_ref(node.id)),
    }
}

// ── 지금 어디인가 ──────────────────────────────────────────────────────────

/// 지금 어디인가 — 어느 Cycle · 무엇을 이어받았나 · 어느 Step · 다음에 무엇을 할 수 있나.
///
/// 기록이 **서 있는 자리에 없으면** 어느 파일인지를 먼저 말한다. 있으면 말하지 않는다 —
/// 예사로운 일에 줄을 쓰면 정작 알려야 할 때 그 줄이 안 읽힌다.
/// 지금 자리를 사람의 말로 — **문장을 짓는 자리는 lib 하나**(`crate::where_now`).
///
/// CLI 는 서 있는 자리에서 조상을 거슬러 Project 를 찾으므로, 기록이 여기가 아닌 경우를
/// 여기서 판정해 넘긴다. MCP 는 project_root 가 곧 그 자리라 이 물음이 없다.
fn where_now(ctx: &Invocation<'_>, session: &Session) -> String {
    crate::where_now(session, found_above(ctx, session.state_path()))
}

// ── stdin 에서 Report 를 받는다 ────────────────────────────────────────────

/// 거절이 가리키는 복구 — **계약 전체는 여기서 되풀이하지 않는다.**
///
/// 거절은 빠진 값과 고치는 법에 집중하고, 어떤 값을 적을 수 있는지는 `gil close --help` 와
/// Open Receipt 가 같은 문법에서 읽어 말한다. 셋이 각자 설명을 지으면 반드시 갈린다.
fn fix_it(ctx: &Invocation<'_>) -> &'static str {
    if matches!(ctx.input, Input::Body(_)) { text("cmd.fix_it_mcp") } else { text("cmd.fix_it_cli") }
}

/// 이 거절이 **승인 계획의 상태** 때문인가 — Report·계약·종류를 고쳐서는 풀리지 않는 것.
///
/// 제안이 없다·Monitor 응답을 기다린다·승인된 내용과 다르다·승인 전이다·재인터뷰 요청이
/// 보존돼 있다·미실행 항목이 없다. 전부 typed 로 판정한다 — 메시지 글자를 뒤지지 않는다.
fn plan_refused(err: &SessionError) -> bool {
    matches!(
        err,
        SessionError::Action(crate::project::ActionError::Plan(_))
            | SessionError::Cycles(crate::cycles::CyclesError::Plan(_))
            | SessionError::Branch(crate::cycles::OpenAfterRevisitError::Plan(_))
    )
}

/// 승인 요구 연결이 거절됐는가 — 승인 상태가 아니라 **고칠 수 있는 입력**이다.
fn link_refused(err: &SessionError) -> bool {
    plan_refused(err) && crate::approved_plan::is_link_refusal(&err.to_string())
}

/// 탐색 계약의 Experiment 가 들고 여는 승인 요구 연결을 stdin 에서 읽는다.
///
/// 행동 계약과 같은 통로·같은 field 문법이다. 비어 있으면 **이 프로젝트의 실제 승인 판과
/// 요구 id 로 채운 골격**을 보여 준다 — 상관없는 예시를 베끼게 하지 않는다. 상태는 바뀌지 않는다.
fn read_link(ctx: &Invocation<'_>, session: &Session) -> Result<crate::approved_plan::ExperimentLink, String> {
    let project = session.project();
    let active = project.approved_plan().zip(project.current_chain()).and_then(|(plan, chain)| plan.active(chain));
    let skeleton = crate::approved_plan::ExperimentLink::skeleton(active);
    let refuse = |why: String| refusal(
        text("cmd.no_link"),
        &why,
        &tr!("cmd.link_skeleton", skeleton = indent(&skeleton)),
        "gil open experiment",
    );
    // 연결 자체가 없거나 읽히지 않는 것도 **요구 연결의 거절**이다 — 같은 표식을 달아, 안내가
    // 행동 계약을 고치라고 잘못 말하지 않게 한다.
    let marked = |why: &str| refuse(crate::approved_plan::link_refusal(why));
    if ctx.input.is_terminal() {
        return Err(marked(text("cmd.link_stdin_terminal")));
    }
    let body = ctx.input.text()?;
    if body.trim().is_empty() {
        return Err(marked(text("cmd.link_empty")));
    }
    let report = Report::parse(&body).map_err(|err| marked(&err.to_string()))?;
    crate::approved_plan::ExperimentLink::from_report(&report).map_err(refuse)
}

/// 승인 계획 거절 뒤의 「지금 해야 할 일」 — 입력을 고치라고 하지 않는다.
fn plan_todo(ctx: &Invocation<'_>) -> &'static str {
    if matches!(ctx.input, Input::Body(_)) { text("cmd.plan_todo_mcp") } else { text("cmd.plan_todo_cli") }
}


/// Report 는 stdin 으로만 받는다.
///
/// 통로를 하나로 둔다. 같은 것을 플래그로도 받으면 두 통로가 생기고, 그러면 둘이 어긋날 때
/// 무엇이 실제로 실렸는지 아무도 모른다 — 옛 도구가 가장 깊게 물린 상처가 그것이다.
///
/// 보여 주는 꼴은 **지금 이 Node 의 것**이다. 상관없는 예시를 보여 주면 읽는 쪽은 그것을
/// 베끼고, 베낀 것은 또 거절당한다.
fn read_report(ctx: &Invocation<'_>, skeleton: &str) -> Result<Report, String> {
    if ctx.input.is_terminal() {
        return Err(refusal(
            text("cmd.no_report"),
            text("cmd.report_stdin_terminal"),
            &format!("{}\n\n{skeleton}", fix_it(ctx)),
            "gil close",
        ));
    }

    let text = ctx.input.text()?;

    // 빈 글도 그대로 넘긴다 — 무엇이 빠졌는지는 문법이 말한다(여기서 짐작하지 않는다).
    Report::parse(&text).map_err(|err| {
        refusal(
            crate::locale::text("cmd.report_unparsed"),
            &err.to_string(),
            &format!("{}\n\n{skeleton}", fix_it(ctx)),
            "gil close",
        )
    })
}

/// 실행형 자리를 여는 **행동 계약**의 골격.
///
/// GIL 은 Node Kind 만 보고 그 내용을 지어내지 않는다(Will Model §7) — `question` 이라는
/// 이름은 *무엇을* 물을지 모른다. 그래서 값은 비워 두고 칸만 보여 준다.
fn contract_skeleton(kind: NodeKind) -> String {
    action_skeleton(Some(kind.as_str()))
}

/// 행동 계약의 골격 — 종류를 적어야 하는 자리면 그것까지.
fn action_skeleton(kind: Option<&str>) -> String {
    let named = match kind {
        Some(kind) => format!(" {kind}"),
        None => String::new(),
    };
    let mut out = format!("  gil open{named} <<'EOF'\n");
    for field in [crate::OBJECTIVE, crate::NEXT_ACTION, crate::DONE_WHEN] {
        out.push_str(&format!("  {field}: …\n"));
    }
    out.push_str("  EOF");
    out
}

/// 행동 계약은 stdin 으로만 받는다 — Report 와 같은 통로, 같은 문법.
///
/// **여기서 기다리지 않는다.** 터미널이 붙어 있으면 대화형 입력을 열지 않고 골격을 보여
/// 준다(Will Model §11: *"별도 대화형 입력을 암묵적으로 기다리지 않는다"*). 상태는 한 글자도
/// 바뀌지 않는다 — 아직 아무것도 열지 않았다.
fn read_contract(ctx: &Invocation<'_>, skeleton: &str) -> Result<ActionContract, String> {
    let refuse = |why: String| {
        refusal(
            text("cmd.no_contract"),
            &why,
            &tr!("cmd.contract_todo", skeleton = skeleton),
            "gil open",
        )
    };

    if ctx.input.is_terminal() {
        return Err(refuse(text("cmd.contract_stdin_terminal").to_string()));
    }
    let text = ctx.input.text()?;

    // YAML 자체가 깨진 것은 **어느 자리인지 말하지 못하는** parser 오류다. 거기엔 읽을
    // Topic 을 붙이지 않는다.
    let report = Report::parse(&text).map_err(|err| refuse(err.to_string()))?;
    ActionContract::from_report(&report)
        .map_err(|err| with_help(&Refusal::Contract(&err), refuse(err.to_string())))
}

// ── 안내 ───────────────────────────────────────────────────────────────────

/// `gil --help` — **평상시에 외워야 하는 것만.**
///
/// 전체 문법도, 모든 Step Kind 도 여기 늘어놓지 않는다(Agent UX Model §2·§9). 지금 무엇을
/// 열 수 있는지는 **매 명령의 출력이** 말하고, 그것이 이 도구가 가르치는 방식이다.
fn help() -> String {
    text("cmd.help_text").to_string()
}
