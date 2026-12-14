//! One Rust MCP process: ten shared domain actions, native fallback, and the MCP App.
//! stdout belongs exclusively to rmcp; all blocking Core/OS operations use workers.
use rmcp::{ServerHandler, ServiceExt, ErrorData, RoleServer};
use rmcp::model::*;
use rmcp::service::RequestContext;
use std::sync::{Arc, Mutex};
use serde_json::Value;
use crate::locale::{self, Locale, DEFAULT_LOCALE, text};
use crate::tr;
mod monitor;
mod presence;
mod update;
mod bindings;
mod actions;
// Which new-start contract a `gil_start` call takes (one binary may hold two).
mod start_kind;
// gil_open / gil_close bodies are objects on the wire; the Core keeps its Report text.
pub(crate) mod body;
// No Monitor and no person: the runner answers for the user (explicit environment choice only).
mod unattended;
mod hangul;
mod native;
mod surface;
mod visuals;
mod guidance;
pub(crate) use guidance::synthesis_open_guidance;
#[cfg(feature = "product-safety")]
mod recovery;
#[cfg(feature = "approved-plan")]
mod plans;
#[cfg(feature = "exploration-flow")]
mod records;
#[cfg(feature = "visual-authoring")]
mod authoring;
#[cfg(feature = "visual-authoring")]
mod migration;
// Implementation order 1b: explicit 6 → 8 / 7 → 9 transition tools (development profile only).
#[cfg(feature = "will-end-history")]
mod transition;
// Implementation order 4: start preparation and Monitor approval (tracking-policy development profile).
#[cfg(all(feature = "tracking-policy", unix))]
mod start;
// Implementation order 5: scope change, baseline archive retry and archive halt (same development profile).
#[cfg(all(feature = "tracking-policy", unix))]
mod scope;
#[cfg(all(feature = "visual-authoring", windows))]
mod workspace;
use monitor::Monitor;

#[derive(Debug, Clone)]
pub struct GilServer {
    monitor: Arc<Monitor>,
    #[cfg(feature = "approved-plan")]
    plan_grants: Arc<plans::Grants>,
    #[cfg(all(feature = "tracking-policy", unix))]
    start_grants: Arc<start::Grants>,
    #[cfg(all(feature = "tracking-policy", unix))]
    scope_grants: Arc<scope::Grants>,
    /// The language named on a tracked-scope `gil_start`, by project root, until the started Project can remember it.
    start_locales: Arc<Mutex<std::collections::BTreeMap<String, Locale>>>,
    native_gate: Arc<Mutex<()>>,
    companion_session: Arc<Mutex<crate::companion_ipc::McpSession>>,
}
impl Default for GilServer { fn default() -> Self { Self::new() } }
impl GilServer {
    pub fn new() -> Self {
        Self::with_companion_endpoint(None)
    }
    /// Deployment/test adapter, not an MCP tool parameter. None discovers an installed cohort;
    /// existing Plugin installs with no cohort receipt remain opted out.
    pub fn with_companion_endpoint(endpoint: Option<std::path::PathBuf>) -> Self {
        Self::with_display(endpoint, false, false)
    }
    /// `unattended` is honored only together with `headless`: a session with a screen has a person.
    fn with_display(endpoint: Option<std::path::PathBuf>, headless: bool, unattended: bool) -> Self {
        let mut monitor = Monitor::default();
        monitor.headless = headless;
        monitor.unattended = headless && unattended;
        Self { #[cfg(feature = "approved-plan")] plan_grants: Arc::new(plans::Grants::default()),
            #[cfg(all(feature = "tracking-policy", unix))] start_grants: Arc::new(start::Grants::default()),
            #[cfg(all(feature = "tracking-policy", unix))] scope_grants: Arc::new(scope::Grants::default()),
            start_locales: Arc::default(),
            monitor: Arc::new(monitor), native_gate: Arc::new(Mutex::new(())),
            companion_session: Arc::new(Mutex::new(crate::companion_ipc::McpSession::new(endpoint))) }
    }
    async fn dispatch_with_session(&self, name: String, mut input: Value) -> CallToolResult {
        // These operations actually open/create a Project on success. Help topics, listing,
        // initialization, workspace planning and native-window requests do not qualify.
        let project_use = input.get("project_root").and_then(Value::as_str).is_some()
            && matches!(name.as_str(), "gil_start" | "gil_status" | "gil_context" | "gil_story"
                | "gil_open" | "gil_close" | "gil_restore" | "gil_revisit" | "gil_cycle"
                | "gil_monitor_prepare" | "gil_report_visuals");
        // The record reads resolve the root the same way; they prepare nothing and are not a
        // Project "use" for the Monitor or Companion.
        #[cfg(feature = "exploration-flow")]
        let record_read = records::NAMES.contains(&name.as_str());
        #[cfg(not(feature = "exploration-flow"))]
        let record_read = false;
        // Use the same resolved root for the action, typed authoring and Monitor preparation.
        // Workspace creation/migration targets are intentionally outside this fallback.
        let normalized_note = if project_use || record_read || actions::NAMES.contains(&name.as_str()) || name == "gil_monitor_status" {
            input.get("project_root").and_then(Value::as_str)
                .filter(|root| std::path::Path::new(root).is_absolute())
                .and_then(|root| actions::resolve_root(root).ok())
        } else { None };
        if let Some((root, _)) = &normalized_note { input["project_root"] = serde_json::json!(root); }
        // The language of this answer: the Agent's explicit choice on gil_start, else what the
        // Project remembers (gil_start > latest App presence), else the Core default. Reading the
        // memory touches the record folder, so it runs on a worker like every other Core read.
        let explicit = if name == "gil_start" { input.get("locale").and_then(Value::as_str).map(Locale::normalize) } else { None };
        let root_named = input.get("project_root").and_then(Value::as_str).map(str::to_owned);
        // A tracked-scope start is only a preparation: there is no Project yet to remember the
        // language beside. Until one exists the choice is kept here, and written beside the
        // record at the first call after the start was confirmed — so the preparation, the
        // approval wait and the started project all speak the language the Agent named.
        let waiting_choice = root_named.as_ref().and_then(|root| self.start_locales.lock().ok().and_then(|kept| kept.get(root).copied()));
        let locale = match (explicit, waiting_choice) {
            (Some(chosen), _) => chosen,
            (None, Some(chosen)) => {
                let (at, kept) = (root_named.clone().expect("a root has a waiting choice"), self.start_locales.clone());
                let _ = tokio::task::spawn_blocking(move || {
                    if locale::remember_start(std::path::Path::new(&at), chosen).is_ok() {
                        if let Ok(mut kept) = kept.lock() { kept.remove(&at); }
                    }
                }).await;
                chosen
            }
            (None, None) => {
                let monitor = self.monitor.clone();
                let (for_name, for_input) = (name.clone(), input.clone());
                tokio::task::spawn_blocking(move || locale_for_call(&monitor, &for_name, &for_input)).await.unwrap_or(DEFAULT_LOCALE)
            }
        };
        // The new-start contract of this call is decided once, here, from the explicit input and
        // from what the (already resolved) folder holds. Deciding reads two entries and creates
        // nothing; the same decision then selects the worker, the Monitor handoff and the hint.
        let start_route = if name == "gil_start" {
            let probe = input.clone();
            Some(tokio::task::spawn_blocking(move || start_kind::route(&probe)).await.unwrap_or(start_kind::UNDECIDED))
        } else { None };
        if let (Some(chosen), Some(start_kind::Route::Preparation), Some(root)) = (explicit, start_route, root_named.as_ref()) {
            if let Ok(mut kept) = self.start_locales.lock() { kept.insert(root.clone(), chosen); }
        }
        // A build with the world Cycles begins every new project with a Survey, by either start kind.
        // begin_with is still accepted as survey from callers that name it and taken off before the
        // start runs; an Interview start is refused, never silently turned into a Survey.
        let survey_first = name == "gil_start" && cfg!(feature = "world-cycles");
        let mut input = input;
        let begin_with = if name == "gil_start" { input.as_object_mut().and_then(|fields| fields.remove(actions::BEGIN_WITH)) } else { None };
        let refused_begin = begin_with.map(|chosen| match chosen.as_str() {
            Some("survey") if cfg!(feature = "world-cycles") => None,
            _ if !cfg!(feature = "world-cycles") => Some("start.world_first_unavailable"),
            _ => Some("start.begin_with_unknown"),
        }).flatten();
        let mut result = if let Some(key) = refused_begin {
            locale::with(locale, || actions::refusal(crate::locale::text(key)))
        } else {
            self.dispatch(name.clone(), input.clone(), locale, start_route).await
        };
        let succeeded = result.is_error != Some(true)
            && result.structured_content.as_ref().is_none_or(|v| v["ok"] != false);
        // A tracked-scope start is a preparation: its own tool prepares the Monitor scope (no Project yet).
        if name == "gil_start" && succeeded && start_route == Some(start_kind::Route::Direct)
            && result.structured_content.as_ref().is_some_and(|v| v["ok"] == true) {
            // Creation is already committed. A display preparation failure must never turn
            // that success into a failed start or encourage a duplicate creation.
            let monitor = self.monitor.clone();
            let root = input["project_root"].as_str().unwrap_or_default().to_owned();
            if let Some(chosen) = explicit {
                // The Agent named the user's language: remember it beside the new record. A
                // failure to write the sidecar never changes the successful start.
                let at = root.clone();
                let _ = tokio::task::spawn_blocking(move || locale::remember_start(std::path::Path::new(&at), chosen)).await;
            }
            if self.monitor.headless {
                let next = crate::locale::text_in(locale, if survey_first { "ctx.next.new_survey" } else { "ctx.next.new_interview" });
                if let Some(fields) = result.structured_content.as_mut() {
                    fields["next_action"] = serde_json::json!(next);
                }
                guidance::prepend(&mut result, next.to_string());
            } else {
                let prepared = monitor::run(move || monitor.prepare(&root)).await;
                locale::with(locale, || {
                    if let Some(scope) = prepared.structured_content.as_ref()
                        .filter(|_| prepared.is_error != Some(true))
                        .and_then(|v| v["scope_id"].as_str()) {
                        let call = format!("show_gil_monitor({})", serde_json::json!({"scope_id": scope}));
                        // Some Hosts expose structuredContent without the surrounding text blocks.
                        // Keep the CLI receipt intact, but carry the same prepared handoff there too.
                        if let Some(fields) = result.structured_content.as_mut().and_then(serde_json::Value::as_object_mut) {
                            fields.insert("next_call".into(), serde_json::json!({
                                "name": "show_gil_monitor", "arguments": {"scope_id": scope}
                            }));
                        }
                        // The handoff also closes the receipt, after the body's `Run: gil open` line, so the
                        // last word of the start receipt is the one next call on every Host. `said` itself
                        // stays byte-identical to the CLI receipt.
                        result.content.push(ContentBlock::text(tr!("mcp.start_handoff", call = call)));
                        guidance::prepend(&mut result, tr!("mcp.start_ok", call = call));
                    } else {
                        let detail = prepared.structured_content.as_ref()
                            .and_then(|v| v["said"].as_str()).unwrap_or(text("mcp.prepare_unknown"));
                        guidance::prepend(&mut result, tr!("mcp.start_monitor_failed", detail = detail));
                    }
                });
            }
        } else if name == "gil_monitor_prepare" && result.is_error != Some(true) {
            if let Some(scope) = result.structured_content.as_ref().and_then(|v| v["scope_id"].as_str()) {
                let hint = locale::with(locale, || tr!("mcp.prepare_next", scope = serde_json::json!({"scope_id": scope})));
                guidance::prepend(&mut result, hint);
            }
        }
        // A preparation is not a project yet: its own answer carries the next step, so the
        // "this folder is now a GIL project" hint of a committed start is not added to it.
        let prepared_only = start_route == Some(start_kind::Route::Preparation) && succeeded;
        if !(prepared_only || self.monitor.headless && name == "gil_start" && succeeded) { locale::with(locale, || guidance::after(&name, &mut result)); }
        if !self.monitor.headless && project_use && succeeded && name != "gil_start" && name != "gil_monitor_prepare" {
            let monitor = self.monitor.clone();
            let root = input["project_root"].as_str().unwrap_or_default().to_owned();
            let health = monitor::run(move || {
                let status = monitor.presence_status(&root)?;
                if status["should_open"] == true { monitor.prepare(&root)?; }
                Ok(status)
            }).await;
            locale::with(locale, || {
                if health.is_error != Some(true) {
                    if let Some(status) = health.structured_content.as_ref() {
                        if status["display_mode"] == "inline" {
                            // The App's own account of its automatic attempt chooses the guidance; the Core never guesses Host policy.
                            let hint = match status["automatic_fullscreen"].as_str() {
                                Some("refused") => text("mcp.inline_refused"),
                                Some("error") => text("mcp.inline_error"),
                                Some("unavailable") => text("mcp.inline_unavailable"),
                                _ => text("mcp.inline_default"),
                            };
                            guidance::prepend(&mut result, hint);
                        } else if status["state"] == "unconfirmed" {
                            guidance::prepend(&mut result, text("mcp.unconfirmed"));
                        } else if status["should_open"] == true {
                            // A lost/Host-rejected start receipt can be recovered through context,
                            // including on Hosts that expose only structuredContent to the model.
                            if name == "gil_context" {
                                if let Some(fields) = result.structured_content.as_mut().and_then(Value::as_object_mut) {
                                    fields.insert("next_call".into(), serde_json::json!({
                                        "name": "show_gil_monitor", "arguments": {"scope_id": status["scope_id"]}
                                    }));
                                }
                            }
                            guidance::prepend(&mut result, tr!("mcp.should_open",
                                state = status["state"], scope = serde_json::json!({"scope_id":status["scope_id"]})));
                        }
                    }
                } else {
                    guidance::prepend(&mut result, text("mcp.status_unknown"));
                }
            });
        }
        if !self.monitor.headless && project_use && succeeded {
            let session = self.companion_session.clone();
            let _ = tokio::task::spawn_blocking(move || {
                if let Ok(mut session) = session.lock() {
                    if let Err(err) = session.used() {
                        // Auxiliary icon failure must not replay or change a successful action.
                        eprintln!("GIL Companion session unavailable ({:?}); Project result unchanged", err.kind());
                    }
                }
            }).await;
        }
        if succeeded {
            if let Some((_, Some(note))) = normalized_note { guidance::prepend(&mut result, note); }
        }
        // Unattended: the answer says each thing once, and at a Cycle boundary names the link the next
        // Experiment opens with, so that the whole plan is not read again for a revision and a digest.
        if self.monitor.unattended && !unattended::NAMES.contains(&name.as_str()) {
            #[cfg(feature = "approved-plan")]
            let copying = match input.get("project_root").and_then(Value::as_str).map(str::to_owned) {
                Some(root) if name.starts_with("gil_plan_") => tokio::task::spawn_blocking(move || plans::copying_items(&root)).await.unwrap_or(true),
                _ => true,
            };
            #[cfg(not(feature = "approved-plan"))]
            let copying = true;
            // In the project's language, as every other text of the answer.
            locale::with(locale, || unattended::concise(&name, &mut result, copying, input.get("project_root").and_then(Value::as_str)));
            #[cfg(feature = "approved-plan")]
            if succeeded && matches!(name.as_str(), "gil_close" | "gil_revisit") {
                if let Some(root) = input.get("project_root").and_then(Value::as_str).map(str::to_owned) {
                    if let Ok(Some(link)) = tokio::task::spawn_blocking(move || plans::next_link(&root)).await {
                        result.content.push(rmcp::model::ContentBlock::text(link));
                    }
                }
            }
        }
        // Unattended: say what now waits for the user, read from the stored records after this call.
        if self.monitor.unattended && !unattended::NAMES.contains(&name.as_str()) {
            if let Some(root) = input.get("project_root").and_then(Value::as_str).map(std::path::PathBuf::from).filter(|root| root.is_absolute()) {
                let waits = tokio::task::spawn_blocking(move || {
                    let Ok(root) = root.canonicalize() else { return Vec::new() };
                    unattended::pending(&root)
                }).await.unwrap_or_default();
                if let Some((said, subjects)) = unattended::note(&waits) {
                    if let Some(fields) = result.structured_content.as_mut().and_then(Value::as_object_mut) {
                        fields.insert("awaiting_user".into(), subjects);
                    }
                    guidance::prepend(&mut result, said);
                }
            }
        }
        result
    }
    pub fn status_said(root: &str) -> Result<String, String> {
        crate::command::action(&["status".into()], Some(std::path::Path::new(root)), "")
    }
    /// Every worker that produces user-facing text runs under `locale`; the receipt and the
    /// guidance that reads it therefore always speak the same language.
    async fn dispatch(&self, name: String, mut input: Value, locale: Locale, start_route: Option<start_kind::Route>) -> CallToolResult {
        if name == "gil_start" {
            // No route means the decision was not made for this call: start nothing.
            match start_route.unwrap_or(start_kind::UNDECIDED) {
                start_kind::Route::Refused { code, key } => return locale::with(locale, || start_kind::refusal(code, key)),
                // The selection is consumed here; the direct start keeps its existing input.
                start_kind::Route::Direct => { if let Some(fields) = input.as_object_mut() { fields.remove(start_kind::INPUT); } }
                start_kind::Route::Preparation => {}
            }
        }
        if unattended::NAMES.contains(&name.as_str()) {
            return tokio::task::spawn_blocking(move || locale::with(locale, || unattended::call(&name, input))).await
                .unwrap_or_else(|_| actions::refusal("The unattended answer did not finish. Read gil_unattended_review before deciding again."));
        }
        if name == "gil_await_user" {
            return tokio::task::spawn_blocking(move || locale::with(locale, || match crate::write_guard::automatic::await_user(
                input["project_root"].as_str().unwrap_or_default(), input["question"].as_str().unwrap_or_default()) {
                Ok(wait) => {
                    let mut result = CallToolResult::success(vec![ContentBlock::text(tr!("mcp.await_user", question = wait["question"].as_str().unwrap_or_default()))]);
                    result.structured_content = Some(serde_json::json!({"ok":true,"handoff":wait})); result
                }
                Err(error) => actions::refusal(error),
            })).await.unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.await_user_failed")));
        }
        #[cfg(feature = "product-safety")]
        if name.starts_with("gil_revisit_") {
            let monitor = self.monitor.clone();
            return tokio::task::spawn_blocking(move || locale::with(locale, || recovery::call(&monitor, &name, input))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.revisit_uncertain")));
        }
        #[cfg(all(feature = "tracking-policy", unix))]
        if start::NAMES.contains(&name.as_str()) && !(name == "gil_start" && start_route == Some(start_kind::Route::Direct)) {
            let monitor = self.monitor.clone();
            let grants = self.start_grants.clone();
            return tokio::task::spawn_blocking(move || locale::with(locale, || {
                if let Some((code, key)) = start_kind::other_record(&name, &input) { return start_kind::refusal(code, key); }
                start::call(&monitor, &grants, &name, input)
            })).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "start_tool.uncertain")));
        }
        #[cfg(all(feature = "tracking-policy", unix))]
        if scope::NAMES.contains(&name.as_str()) {
            let monitor = self.monitor.clone();
            let grants = self.scope_grants.clone();
            // A lost task is not a refusal: the stored record decides. Read gil_scope_status instead of repeating.
            return tokio::task::spawn_blocking(move || locale::with(locale, || scope::call(&monitor, &grants, &name, input))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "scope_tool.uncertain")));
        }
        #[cfg(feature = "approved-plan")]
        if name.starts_with("gil_plan_") {
            let monitor = self.monitor.clone();
            let grants = self.plan_grants.clone();
            return tokio::task::spawn_blocking(move || locale::with(locale, || plans::call(&monitor, &grants, &name, input))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.plan_uncertain")));
        }
        #[cfg(feature = "exploration-flow")]
        if records::NAMES.contains(&name.as_str()) {
            return tokio::task::spawn_blocking(move || locale::with(locale, || records::call(&name, input))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "record_tool.failed")));
        }
        #[cfg(feature = "will-end-history")]
        if transition::NAMES.contains(&name.as_str()) {
            return tokio::task::spawn_blocking(move || locale::with(locale, || transition::call(&name, input))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.transition_uncertain")));
        }
        #[cfg(feature = "visual-authoring")]
        if name.starts_with("gil_migration_") {
            return tokio::task::spawn_blocking(move || locale::with(locale, || migration::call(&name, input))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.migration_uncertain")));
        }
        #[cfg(all(feature = "visual-authoring", windows))]
        if name == workspace::NAME {
            return tokio::task::spawn_blocking(move || locale::with(locale, || workspace::call(input))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.workspace_uncertain")));
        }
        #[cfg(feature = "visual-authoring")]
        if name == "gil_report_visuals" || (name == "gil_close" && input.get("visuals").is_some()) {
            return tokio::task::spawn_blocking(move || locale::with(locale, || authoring::call(&name, input))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.visual_uncertain")));
        }
        if actions::NAMES.contains(&name.as_str()) {
            let headless = self.monitor.headless;
            return tokio::task::spawn_blocking(move || locale::with(locale, || actions::call(&name, &input, headless))).await
                .unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.action_unfinished")));
        }
        if matches!(name.as_str(), "gil_companion_status" | "show_gil_companion") {
            let gate = self.native_gate.clone();
            return tokio::task::spawn_blocking(move || locale::with(locale, || {
                let Ok(_guard) = gate.lock() else { return actions::refusal(text("mcp.companion_unavailable")); };
                native::call(name == "show_gil_companion")
            })).await.unwrap_or_else(|_| actions::refusal(locale::text_in(locale, "mcp.companion_unavailable")));
        }
        let monitor = self.monitor.clone();
        let show = name == "show_gil_monitor";
        let visual = matches!(name.as_str(), "gil_monitor_report_visuals" | "gil_monitor_report_image");
        let mut got = monitor::run(move || locale::with(locale, || {
            let scope = input["scope_id"].as_str().unwrap_or_default();
            match name.as_str() {
                "gil_monitor_report_visuals" => visuals::call(&monitor, &input, false),
                "gil_monitor_report_image" => visuals::call(&monitor, &input, true),
                "gil_monitor_prepare" => monitor.prepare(input["project_root"].as_str().unwrap_or_default()),
                "gil_monitor_read" => monitor.view(scope),
                "show_gil_monitor" => monitor.show(scope),
                "gil_monitor_status" => monitor.presence_status(input["project_root"].as_str().unwrap_or_default()),
                "gil_monitor_detail" => monitor.detail(scope, input["step_ref"].as_str().unwrap_or_default()),
                "gil_monitor_poll" => {
                    let hint = monitor.app_poll(scope, &input)?;
                    // The App's Host locale is remembered for the Project so later Core texts match the
                    // Monitor's language. The Monitor itself stays read-only; this is a display preference
                    // beside the record, never part of it, and its failure never fails the poll.
                    if let Some(tag) = input["locale"].as_str() {
                        if let Ok(root) = monitor.root(scope) { let _ = locale::remember_app(&root, Locale::normalize(tag)); }
                    }
                    Ok(hint)
                }
                _ => Err(monitor::Refusal::new("unavailable", text("mcp.unknown_monitor_action"))),
            }
        })).await;
        if visual { got = visuals::bounded(got); }
        if show && got.is_error != Some(true) {
            got.content = vec![ContentBlock::text(locale::text_in(locale, "mcp.show_monitor"))];
        }
        got
    }
}

/// The Project whose language this call speaks: by `project_root` for model-facing tools, by the
/// App's `scope_id` for Monitor tools. Nothing is prepared or registered here; an unknown scope
/// simply speaks the default.
fn locale_for_call(monitor: &Monitor, name: &str, input: &Value) -> Locale {
    let root = match input.get("project_root").and_then(Value::as_str) {
        Some(root) if std::path::Path::new(root).is_absolute() => Some(std::path::PathBuf::from(root)),
        _ if name.starts_with("gil_monitor_") || name.starts_with("gil_scope_") || matches!(name, "show_gil_monitor" | "gil_plan_review" | "gil_plan_decide" | "gil_revisit_review" | "gil_revisit_apply" | "gil_start_review" | "gil_start_decide" | "gil_start_apply" | "gil_start_list") =>
            input.get("scope_id").and_then(Value::as_str).and_then(|scope| monitor.root(scope).ok()),
        _ => None,
    };
    root.as_deref().map(locale::for_project).unwrap_or(DEFAULT_LOCALE)
}
impl GilServer {
    fn tools(&self) -> &'static [Tool] {
        if !self.monitor.unattended { return surface::connection_tools(self.monitor.headless); }
        static UNATTENDED: std::sync::OnceLock<Vec<Tool>> = std::sync::OnceLock::new();
        UNATTENDED.get_or_init(|| unattended::catalog(surface::connection_tools(true)))
    }
}
/// The self section (Knowledge, Memory, the pool every Step close answers) follows the workflow in a
/// `self-model` build, in every mode; other builds have no `self` field and no such section.
fn with_self(instructions: String) -> String {
    #[cfg(feature = "self-model")]
    return format!("{instructions}\n\n{}", include_str!("mcp/workflow_self.md"));
    #[cfg(not(feature = "self-model"))]
    instructions
}

impl ServerHandler for GilServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().enable_resources().build())
            .with_server_info(Implementation::new("gil", crate::CORE_VERSION))
            .with_instructions(with_self(if self.monitor.unattended {
                unattended::INSTRUCTIONS.to_owned()
            } else if self.monitor.headless {
                format!("This runner selected headless display. Automatic display instructions apply only to desktop sessions. Follow the receipt's next_action, including any wait for an answer or approval.\n\n{}", guidance::INSTRUCTIONS)
            } else { guidance::INSTRUCTIONS.to_owned() }))
    }
    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.tools().iter().find(|t| t.name == name).cloned()
    }
    async fn list_tools(&self, _: Option<PaginatedRequestParams>, _: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        let mut result = ListToolsResult::default();
        result.tools = body::present(self.tools());
        Ok(result)
    }
    async fn call_tool(&self, request: CallToolRequestParams, _: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        let tool = self.get_tool(&request.name).ok_or_else(|| ErrorData::invalid_params("Unknown GIL tool", None))?;
        let mut input = Value::Object(request.arguments.unwrap_or_default());
        body::accept(&request.name, &mut input).map_err(|said| ErrorData::invalid_params(said, None))?;
        #[cfg(feature = "approved-plan")]
        plans::accept(&request.name, &mut input).map_err(|said| ErrorData::invalid_params(said, None))?;
        if !surface::valid_input(&tool, &input) {
            // Spoken in the project's language like every other answer: a refusal made here, before
            // dispatch chose the language, came in the Core's default to an English session (2026-12-01).
            // A language named on gil_start and not yet written beside the record counts first.
            let waiting = input.get("project_root").and_then(Value::as_str)
                .and_then(|root| self.start_locales.lock().ok().and_then(|kept| kept.get(root).copied()));
            let explicit = (request.name == "gil_start").then(|| input.get("locale").and_then(Value::as_str).map(Locale::normalize)).flatten();
            let (monitor, name) = (self.monitor.clone(), request.name.to_string());
            let said = tokio::task::spawn_blocking(move || {
                let locale = explicit.or(waiting).unwrap_or_else(|| locale_for_call(&monitor, &name, &input));
                locale::with(locale, || surface::rejection(&tool, &input))
            }).await
                .unwrap_or_else(|_| "Invalid GIL tool arguments".to_owned());
            return Err(ErrorData::invalid_params(said, None));
        }
        Ok(self.dispatch_with_session(request.name.into_owned(), input).await.into())
    }
    async fn list_resources(&self, _: Option<PaginatedRequestParams>, _: RequestContext<RoleServer>) -> Result<ListResourcesResult, ErrorData> {
        let mut result = ListResourcesResult::default();
        // The only resource is the Monitor App; an unattended session has none.
        if !self.monitor.unattended { result.resources = vec![surface::resource()]; }
        Ok(result)
    }
    async fn read_resource(&self, request: ReadResourceRequestParams, _: RequestContext<RoleServer>) -> Result<ReadResourceResponse, ErrorData> {
        if request.uri != surface::uri() { return Err(ErrorData::resource_not_found("Unknown GIL resource", None)); }
        Ok(ReadResourceResult::new(vec![surface::contents()]).into())
    }
}

/// stdin/stdout 에 서서 EOF 까지 답한다.
///
/// 돌아오는 것은 **사람에게 적을 말이 아니다** — 이 함수가 끝나는 자리는 프로세스의 끝이고,
/// stdout 은 이미 JSON-RPC 가 다 썼다. 그래서 오류만 문자열로 돌려주고, 부르는 쪽이 그것을
/// stderr 로 적는다.
pub fn serve_stdio() -> Result<(), String> {
    // stdin/stdout 은 blocking pool 위에서 돈다 — IO driver(=`net`)는 필요 없다. 다만
    // rmcp 가 요청 수명에 타이머를 쓰므로 시계는 켠다. 끄면 첫 요청에서 패닉한다.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .map_err(|err| tr!("mcp.runtime_failed", err = err))?;

    runtime.block_on(async {
        let headless = std::env::var("GIL_MCP_DISPLAY").as_deref() == Ok("headless");
        // Unattended approval is an explicit choice of whoever starts the process. Any other value,
        // or the choice without a headless display, starts nothing instead of guessing.
        let unattended = match std::env::var(unattended::ENV) {
            Err(_) => false,
            Ok(mode) if mode == unattended::MODE && headless => true,
            Ok(_) => return Err(format!("{}={} requires GIL_MCP_DISPLAY=headless and is the only supported value. Nothing was served.", unattended::ENV, unattended::MODE)),
        };
        let server = GilServer::with_display(std::env::var_os(crate::companion_ipc::ENV_ENDPOINT).map(Into::into), headless, unattended);
        let companion_session = server.companion_session.clone();
        if !headless { server.monitor.reap(); }
        let service = match server.serve(rmcp::transport::stdio()).await {
            Ok(service) => service,
            // **손님이 말없이 떠난 것은 고장이 아니다.** Host 가 server 를 세워 두고
            // 초기화 없이 닫는 일은 흔하다 — 조용히 0 으로 끝낸다.
            Err(rmcp::service::ServerInitializeError::ConnectionClosed(_)) => return Ok(()),
            Err(err) => return Err(tr!("mcp.connect_failed", err = err)),
        };
        // stdin 이 닫히면 여기서 깨끗이 돌아온다. `Closed`·`Cancelled` 는 **끝난 것**이지
        // 실패가 아니다. 매달려 기다리지 않는다.
        let result = match service.waiting().await {
            Ok(_) => Ok(()),
            Err(err) => Err(tr!("mcp.disconnected", err = err)),
        };
        // rmcp handler clones may outlive waiting(); the transport owns this disconnect.
        if let Ok(mut session) = companion_session.lock() { session.close(); }
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 기본 표(`tools.json`)는 20개다. feature 별 등록은 **그 feature 가 켜졌을 때만** 더해진다.
    /// 기본 표와 feature 표를 섞지 않는다 — 각 집합을 따로 고정한다.
    const DEFAULT_SURFACE: [&str; 20] = ["gil_close", "gil_companion_status", "gil_context", "gil_cycle", "gil_help", "gil_monitor_detail", "gil_monitor_poll", "gil_monitor_prepare", "gil_monitor_read", "gil_monitor_report_image", "gil_monitor_report_visuals", "gil_monitor_status", "gil_open", "gil_restore", "gil_revisit", "gil_start", "gil_status", "gil_story", "show_gil_companion", "show_gil_monitor"];
    const VISUAL_SURFACE: [&str; 5] = ["gil_report_visuals", "gil_migration_check", "gil_migration_prepare", "gil_migration_apply", "gil_migration_status"];
    /// M6-D 승인 계획 도구 — 모델이 부르는 셋과 App 전용 결정 둘(src/mcp/plans.rs).
    const PLAN_MODEL_SURFACE: [&str; 3] = ["gil_plan_propose", "gil_plan_read", "gil_plan_request_interview"];
    const PLAN_APP_SURFACE: [&str; 2] = ["gil_plan_review", "gil_plan_decide"];
    /// 원본 기록 조회 둘 — exploration-flow 빌드에서만 등록된다(src/mcp/records.rs).
    const RECORD_READ_SURFACE: [&str; 2] = ["gil_report_read", "gil_evidence_read"];
    /// 형식 6→8·7→9 명시적 전환의 점검·적용 — will-end-history 빌드에서만 등록된다(src/mcp/transition.rs).
    const TRANSITION_SURFACE: [&str; 2] = ["gil_format_transition_check", "gil_format_transition_apply"];
    /// 구현 순서 5번(같은 Chain 범위 변경)의 일곱 도구 — 모델용 둘(제안·조회)과 App 전용 다섯. `tracking-policy` + Unix 빌드에서만
    /// 등록된다(src/mcp/scope.rs). 그 모듈의 목록을 읽지 않고 **여기에 따로 고정한다**: 그 모듈은 그 구성에서만 컴파일되므로, 다른
    /// 구성의 시험이 그 이름을 참조하면 컴파일되지 않는다(`if cfg!(..)` 는 꺼진 본문의 이름 해석을 없애지 않는다).
    const SCOPE_SURFACE: [&str; 7] = ["gil_scope_propose", "gil_scope_status", "gil_scope_review", "gil_scope_decide", "gil_scope_retry", "gil_scope_halt", "gil_scope_release"];

    fn registered_names() -> Vec<String> {
        let mut names: Vec<String> = surface::tools().iter().map(|one| one.name.to_string()).collect();
        names.sort();
        names
    }

    fn visibility(name: &str) -> Vec<String> {
        let tool = surface::tools().iter().find(|t| t.name == name).unwrap_or_else(|| panic!("{name} 가 등록되지 않았다"));
        let value = serde_json::to_value(tool).expect("tool json");
        value["_meta"]["ui"]["visibility"].as_array().unwrap_or_else(|| panic!("{name} 에 visibility 가 없다"))
            .iter().map(|v| v.as_str().expect("visibility 문자열").to_owned()).collect()
    }

    /// 등록된 도구 이름은 feature 별 기대 집합과 **정확히** 같다. 이름 하나가 빠지거나 남으면 실패한다.
    #[test]
    fn the_registered_tool_names_match_the_enabled_features_exactly() {
        let mut expected: Vec<String> = DEFAULT_SURFACE.iter().map(|s| s.to_string()).collect();
        if cfg!(feature = "visual-authoring") {
            expected.extend(VISUAL_SURFACE.iter().map(|s| s.to_string()));
        }
        if cfg!(all(feature = "visual-authoring", windows)) {
            expected.push("gil_prepare_workspace".to_string());
        }
        if cfg!(feature = "approved-plan") {
            expected.extend(PLAN_MODEL_SURFACE.iter().chain(PLAN_APP_SURFACE.iter()).map(|s| s.to_string()));
        }
        if cfg!(feature = "exploration-flow") {
            expected.extend(RECORD_READ_SURFACE.iter().map(|s| s.to_string()));
        }
        if cfg!(feature = "will-end-history") {
            expected.extend(TRANSITION_SURFACE.iter().map(|s| s.to_string()));
        }
        if cfg!(feature = "product-safety") { expected.push("gil_revisit_review".into()); }
        if cfg!(all(feature = "tracking-policy", unix)) {
            // `gil_start` 는 기본 표에 이미 있다 — 이 구성은 그 설명만 바꾸고 일곱 도구를 더한다.
            expected.extend(["gil_start_prepare", "gil_start_status", "gil_start_apply", "gil_start_cancel", "gil_start_review", "gil_start_decide", "gil_start_list"]
                .map(String::from));
            // 구현 순서 5번의 일곱 도구 — 모델용 둘(제안·조회)과 App 전용 다섯.
            expected.extend(SCOPE_SURFACE.iter().map(|s| s.to_string()));
        }
        expected.push("gil_await_user".to_string());
        expected.sort();
        let registered = registered_names();
        assert_eq!(registered, expected);
        // 범위 변경 도구 각각의 등록 여부는 그 구성 조건과 정확히 같다 — 켜진 구성에서는 일곱이 모두 있고, 꺼진 구성에서는 하나도 없다.
        let scope_enabled = cfg!(all(feature = "tracking-policy", unix));
        for name in SCOPE_SURFACE {
            assert_eq!(registered.iter().any(|one| one == name), scope_enabled, "{name} 의 등록 여부가 구성 조건과 다르다");
        }
    }

    /// 기본 표 파일 자체에는 승인 계획 도구가 없다 — 승인 계획은 feature 가 더하는 것이지 기본 계약이 아니다.
    #[test]
    fn the_checked_in_default_catalog_never_lists_plan_or_visual_tools() {
        let catalog: Vec<serde_json::Value> = serde_json::from_str(include_str!("mcp/tools.json")).expect("tools.json");
        let mut names: Vec<&str> = catalog.iter().map(|t| t["name"].as_str().expect("name")).collect();
        names.sort();
        assert_eq!(names, DEFAULT_SURFACE);
        for name in PLAN_MODEL_SURFACE.iter().chain(PLAN_APP_SURFACE.iter()).chain(VISUAL_SURFACE.iter()).chain(RECORD_READ_SURFACE.iter())
            .chain(SCOPE_SURFACE.iter())
        {
            assert!(!names.contains(name), "{name} 이 기본 표에 들어왔다");
        }
    }

    /// gil_open 의 탐색형 링크 안내는 탐색형 Chain 을 열 수 있는 빌드에만 있다.
    /// 기본·승인 계획만의 빌드에는 gil_plan_read.experiment_link 가 없거나 쓸 수 없다.
    #[test]
    fn gil_open_names_the_exploration_link_only_where_exploration_chains_exist() {
        let open = surface::tools().iter().find(|t| t.name == "gil_open").expect("gil_open");
        let description = open.description.as_deref().expect("description");
        let exploration = cfg!(feature = "exploration-flow");
        for phrase in ["gil_plan_read.experiment_link", "contract: exploration", "requirement link STRING"] {
            assert_eq!(description.contains(phrase), exploration, "{phrase}: {description}");
        }
        assert_eq!(description.contains("A Cycle open takes no contract."), !exploration, "{description}");
        assert_eq!(description.contains("Every other Cycle open takes no contract."), exploration, "{description}");
        // The checked-in base catalog never carries the exploration-only sentence.
        let catalog: Vec<serde_json::Value> = serde_json::from_str(include_str!("mcp/tools.json")).expect("tools.json");
        let base = catalog.iter().find(|t| t["name"] == "gil_open").unwrap()["description"].as_str().unwrap();
        assert!(!base.contains("experiment_link") && base.contains("A Cycle open takes no contract."), "{base}");
    }

    /// 원본 기록 조회는 exploration-flow 에서만 등록되고, 모델이 부르는 읽기 전용 도구다.
    /// 승인 계획만의 빌드와 기본 빌드의 도구 표는 그대로다.
    #[test]
    fn record_reads_are_registered_only_in_the_exploration_profile() {
        let names = registered_names();
        for name in RECORD_READ_SURFACE {
            assert_eq!(names.iter().any(|n| n == name), cfg!(feature = "exploration-flow"), "{name}");
            if cfg!(feature = "exploration-flow") {
                assert_eq!(visibility(name), ["model"], "{name} 는 모델이 부른다");
                let tool = surface::tools().iter().find(|t| t.name == name).unwrap();
                assert_eq!(serde_json::to_value(tool).unwrap()["annotations"]["readOnlyHint"], true, "{name}");
            }
        }
    }

    /// 승인 계획 도구는 approved-plan 이 켜질 때만 다섯 개가 등록되고, 그 가시성은 모델 셋 / App 둘이다.
    /// 기본·visual-authoring 만의 빌드에서는 하나도 없다.
    #[test]
    fn plan_tools_are_registered_only_in_the_approved_plan_profile_with_their_visibility() {
        let names = registered_names();
        let present: Vec<&String> = names.iter().filter(|n| n.starts_with("gil_plan_")).collect();
        if cfg!(feature = "approved-plan") {
            assert_eq!(present.len(), 5, "{present:?}");
            for name in PLAN_MODEL_SURFACE {
                assert_eq!(visibility(name), ["model"], "{name} 는 모델만 부른다");
            }
            for name in PLAN_APP_SURFACE {
                assert_eq!(visibility(name), ["app"], "{name} 는 App 전용 결정 도구다");
            }
        } else {
            assert!(present.is_empty(), "approved-plan 없이 승인 계획 도구가 등록됐다: {present:?}");
        }
    }

    /// 기본 표의 가시성은 체크인된 파일 그대로다 — 모델 전용·App 전용·둘 다를 뒤섞지 않는다.
    #[test]
    fn default_surface_visibility_matches_the_checked_in_catalog() {
        let catalog: Vec<serde_json::Value> = serde_json::from_str(include_str!("mcp/tools.json")).expect("tools.json");
        for tool in &catalog {
            let name = tool["name"].as_str().expect("name");
            let declared: Vec<String> = tool["_meta"]["ui"]["visibility"].as_array().expect("visibility")
                .iter().map(|v| v.as_str().unwrap().to_owned()).collect();
            assert_eq!(visibility(name), declared, "{name}");
        }
        for name in ["gil_monitor_read", "gil_monitor_detail", "gil_monitor_poll", "gil_monitor_report_visuals", "gil_monitor_report_image"] {
            assert_eq!(visibility(name), ["app"], "{name}");
        }
        for name in ["gil_start", "gil_open", "gil_close", "gil_context", "gil_status"] {
            assert_eq!(visibility(name), ["model"], "{name}");
        }
    }

    #[test]
    fn the_tool_asks_for_a_project_root() {
        let tools = surface::tools();
        let status = tools.iter().find(|t| t.name == "gil_status").expect("status");
        let schema = serde_json::to_string(&status.input_schema).expect("schema");
        assert!(schema.contains("project_root"), "{schema}");
    }

    /// 판 번호를 두 자리에 적었으므로 **두 자리가 같다는 것**을 시험이 지킨다.
    #[test]
    fn the_version_it_reports_is_the_core_build_version() {
        let info = GilServer::new().get_info();
        assert_eq!(info.server_info.name, "gil");
        assert_eq!(
            info.server_info.version,
            crate::CORE_VERSION,
            "Core 빌드의 판과 MCP 가 말하는 판이 갈렸다"
        );
    }

    #[test]
    fn a_relative_project_root_is_refused() {
        let said = GilServer::status_said("some/where").unwrap_err();
        assert_eq!(said, crate::RootError::NotAbsolute.to_string());
        assert!(!said.contains('/'), "거절문에 경로가 새어 나왔다");
    }

    #[test]
    fn a_place_without_a_project_is_refused() {
        let at = std::env::temp_dir().join(format!("gil-mcp-empty-{}", std::process::id()));
        std::fs::create_dir_all(&at).expect("자리");
        let said = GilServer::status_said(at.to_str().expect("utf-8")).unwrap_err();
        assert_eq!(said, crate::RootError::NoProjectHere.to_string());
        std::fs::remove_dir_all(&at).ok();
    }
}

/// Reuse MCP path resolution (including Hangul normalization) for the optional read-only handoff.
pub(crate) fn resolve_guard_root(root: &str) -> Result<std::path::PathBuf, String> {
    actions::resolve_root(root).map(|(root, _)| std::path::PathBuf::from(root))
}
