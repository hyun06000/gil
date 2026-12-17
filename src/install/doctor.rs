//! `gil doctor` — one line per Host in a fixed form an agent can read mechanically:
//!
//! ```text
//! binary: OK C:\Users\name\AppData\Local\Programs\gil\gil.exe (v0.3.0)
//! claude-desktop: OK
//! codex: OK
//! ```
//!
//! `OK` the entry exists and points at this executable · `NOT_INSTALLED` no Host settings
//! directory was found · `MISSING` the settings directory is here but has no entry · `STALE` the entry points somewhere
//! else or at a file that does not exist · `ERROR` the file could not be read or parsed.
//! The exit code is non-zero when any `MISSING`, `STALE` or `ERROR` appears.

use super::{Registration, claude, codex, paths, paths::Env, same_path};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Ok,
    NotInstalled,
    Missing,
    Stale(String),
    Error(String),
}

impl Status {
    fn healthy(&self) -> bool {
        matches!(self, Status::Ok | Status::NotInstalled)
    }

    fn render(&self) -> String {
        match self {
            Status::Ok => "OK".into(),
            Status::NotInstalled => "NOT_INSTALLED".into(),
            Status::Missing => "MISSING".into(),
            Status::Stale(detail) => format!("STALE {detail}"),
            Status::Error(detail) => format!("ERROR {detail}"),
        }
    }
}

pub struct Report {
    /// Store channel: the binary line names the App Execution Alias.
    pub packaged: bool,
    pub binary: Status,
    pub binary_path: Option<PathBuf>,
    pub version: String,
    pub claude: Status,
    pub codex: Status,
}

impl Report {
    pub fn healthy(&self) -> bool {
        self.binary.healthy() && self.claude.healthy() && self.codex.healthy()
    }

    pub fn render(&self) -> String {
        let path = self.binary_path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        let channel = if self.packaged { " [store]" } else { "" };
        format!(
            "binary: {} {} (v{}){}\nclaude-desktop: {}\ncodex: {}\n",
            self.binary.render(), path, self.version, channel, self.claude.render(), self.codex.render()
        )
    }
}

pub fn report(env: &Env) -> Report {
    report_with_probe(env, super::probe::check_alias)
}

fn report_with_probe(env: &Env, probe: impl FnOnce(&Path) -> Result<(), String>) -> Report {
    let current = std::env::current_exe().ok();
    let (binary, binary_path) = match paths::fixed_exe(env) {
        Err(why) => (Status::Error(why), current.clone()),
        Ok(fixed) => {
            if env.packaged {
                // Store channel: the alias is the registered path; the executable itself lives in
                // the read-only package folder, so "running from elsewhere" is the normal case.
                let status = match probe(&fixed) {
                    Ok(()) => Status::Ok,
                    Err(why) => Status::Error(why),
                };
                (status, Some(fixed))
            } else if !fixed.is_file() {
                (Status::Stale(format!("not installed at {}", fixed.display())), current.clone())
            } else if current.as_deref().is_some_and(|me| same_path(&me.to_string_lossy(), &fixed.to_string_lossy())) {
                (Status::Ok, Some(fixed))
            } else {
                (Status::Stale(format!("running from {} instead of", current.as_ref().map(|p| p.display().to_string()).unwrap_or_default())), Some(fixed))
            }
        }
    };
    let exe = paths::fixed_exe(env).unwrap_or_default();
    Report {
        packaged: env.packaged,
        binary,
        binary_path,
        version: crate::CORE_VERSION.to_owned(),
        claude: claude_status(env, &exe),
        codex: codex_status(env, &exe),
    }
}

/// Optional human-readable diagnostics from the same report as stdout, without probing again.
pub fn details(env: &Env, report: &Report) -> String {
    let mut lines = vec![
        "Scope: Host OK checks configuration files only; it does not verify MCP connection or Monitor display.".to_owned(),
        "범위: Host OK는 설정 파일 등록만 확인합니다. MCP 연결과 Monitor 표시는 Host에서 별도로 확인하세요.".to_owned(),
    ];
    for (host, status) in [("claude-desktop", &report.claude), ("codex", &report.codex)] {
        if matches!(status, Status::NotInstalled) {
            lines.push(format!("{host} (NOT_INSTALLED): no settings folder found; open this Host once, quit it, then run `gil install`."));
            lines.push(format!("{host} (NOT_INSTALLED): 설정 폴더를 찾지 못했습니다. 해당 Host를 한 번 실행하고 완전히 종료한 뒤 `gil install`을 실행하세요."));
        }
    }
    if env.packaged { lines.push("Store binary: checks alias execution and the current Core probe (5 second limit).".into()); }
    match paths::install_log(env) {
        Ok(log) => lines.push(format!("Helper log: {} ({}; historical results, not current connection status)", log.display(), if log.is_file() { "present" } else { "not created" })),
        Err(why) => lines.push(format!("Helper log: unavailable ({why})")),
    }
    for path in paths::claude_configs(env) { lines.push(format!("Claude settings: {}", path.display())); }
    if let Some(path) = paths::codex_config(env) { lines.push(format!("Codex settings: {}", path.display())); }
    lines.join("\n") + "\n"
}

fn claude_status(env: &Env, exe: &Path) -> Status {
    let paths = paths::claude_configs(env);
    if paths.is_empty() { return Status::NotInstalled; }
    let mut worst = Status::Ok;
    for path in &paths {
        if let Err(why) = paths::require_shared_config(env, path) { return Status::Error(why); }
        let status = match claude::load(path) {
            Err(why) => Status::Error(format!("{why} ({})", path.display())),
            Ok(loaded) => match claude::classify(&loaded.root, exe) {
                Registration::Ours => Status::Ok,
                Registration::Missing => Status::Missing,
                Registration::Stale | Registration::Foreign => Status::Stale(format!(
                    "{} runs {:?}", path.display(), claude::entry(&loaded.root).and_then(claude::command_of).unwrap_or("<no command>")
                )),
            },
        };
        worst = worse(worst, status);
    }
    worst
}

fn codex_status(env: &Env, exe: &Path) -> Status {
    let Some(path) = paths::codex_config(env) else { return Status::NotInstalled };
    if let Err(why) = paths::require_shared_config(env, &path) { return Status::Error(why); }
    match codex::load(&path) {
        Err(why) => Status::Error(format!("{why} ({})", path.display())),
        Ok(loaded) => match codex::classify(&loaded.doc, exe) {
            Registration::Ours => Status::Ok,
            Registration::Missing => Status::Missing,
            Registration::Stale | Registration::Foreign => Status::Stale(format!(
                "{} runs {:?}", path.display(), codex::command_of(&loaded.doc).unwrap_or("<no command>")
            )),
        },
    }
}

fn rank(status: &Status) -> u8 {
    match status { Status::Ok => 0, Status::NotInstalled => 0, Status::Missing => 1, Status::Stale(_) => 2, Status::Error(_) => 3 }
}

fn worse(a: Status, b: Status) -> Status {
    if rank(&b) > rank(&a) { b } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_and_exit_follow_the_fixed_form() {
        let report = Report {
            packaged: false, binary: Status::Ok, binary_path: Some(PathBuf::from("/p/gil")), version: "0.3.0".into(),
            claude: Status::NotInstalled, codex: Status::Ok,
        };
        assert_eq!(report.render(), "binary: OK /p/gil (v0.3.0)\nclaude-desktop: NOT_INSTALLED\ncodex: OK\n");
        assert!(report.healthy());
        let report = Report { claude: Status::Missing, ..report };
        assert!(!report.healthy());
        assert!(report.render().contains("claude-desktop: MISSING\n"));
        let report = Report { codex: Status::Stale("x runs \"node\"".into()), ..report };
        assert!(report.render().contains("codex: STALE x runs \"node\"\n"));
    }

    #[test]
    fn host_statuses_come_from_the_files() {
        let root = super::super::tests::scratch("doctor");
        let home = root.join("home");
        let local = root.join("Local");
        std::fs::create_dir_all(home.join(".codex")).unwrap();
        std::fs::create_dir_all(local.join("Packages").join("Claude_x").join("LocalCache").join("Roaming").join("Claude")).unwrap();
        let env = Env { local_app_data: Some(local.clone()), app_data: None, home: Some(home.clone()), codex_home: None, packaged: false };
        let exe = PathBuf::from("/fixed/gil");
        assert_eq!(codex_status(&env, &exe), Status::Missing, "folder exists, file does not");
        assert_eq!(claude_status(&env, &exe), Status::Missing);
        codex::register(&home.join(".codex").join("config.toml"), &exe, false).unwrap();
        assert_eq!(codex_status(&env, &exe), Status::Ok);
        let claude_path = paths::claude_configs(&env)[0].clone();
        claude::register(&claude_path, Path::new("/elsewhere/gil"), false).unwrap();
        assert!(matches!(claude_status(&env, &exe), Status::Stale(_)));
        std::fs::write(&claude_path, "{ broken").unwrap();
        assert!(matches!(claude_status(&env, &exe), Status::Error(_)));
        assert_eq!(worse(Status::Missing, Status::Ok), Status::Missing);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn packaged_binary_requires_successful_alias_execution() {
        let root = super::super::tests::scratch("doctor-store");
        let local = root.join("Local");
        let env = Env { local_app_data: Some(local.clone()), app_data: None, home: None, codex_home: None, packaged: true };
        assert!(matches!(report(&env).binary, Status::Error(_)), "no alias yet");
        let alias = local.join("Microsoft").join("WindowsApps");
        std::fs::create_dir_all(&alias).unwrap();
        std::fs::write(alias.join("gil.exe"), b"alias").unwrap();
        assert!(matches!(report(&env).binary, Status::Error(_)), "a file alone is not a working alias");
        let r = report_with_probe(&env, |path| {
            assert_eq!(path, alias.join("gil.exe"));
            Ok(())
        });
        assert_eq!(r.binary, Status::Ok);
        assert!(r.render().starts_with("binary: OK ") && r.render().contains("[store]"), "{}", r.render());
        let _ = std::fs::remove_dir_all(root);
    }
}
