//! CLI output compatibility in a disposable profile; no real Host settings are used.
#![cfg(any(windows, target_os = "macos"))]
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

struct Profile(PathBuf);
impl Drop for Profile {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn run(binary: &Path, args: &[&str], root: &Path) -> Output {
    let mut child = Command::new(binary).args(args).current_dir(root)
        .env("HOME", root.join("home")).env("USERPROFILE", root.join("home"))
        .env("LOCALAPPDATA", root.join("Local")).env("APPDATA", root.join("Roaming"))
        .env("CODEX_HOME", root.join("absent-codex"))
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    let started = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() { break; }
        if started.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("installation diagnostic command timed out: {args:?}");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}

fn check_doctor(binary: &Path, root: &Path, claude: &str, codex: &str, success: bool) {
    let plain = run(binary, &["doctor"], root);
    let verbose = run(binary, &["doctor", "--verbose"], root);
    assert_eq!(plain.status.success(), success, "expected Claude {claude}, Codex {codex}; stdout: {}; stderr: {}", String::from_utf8_lossy(&plain.stdout), String::from_utf8_lossy(&plain.stderr));
    assert_eq!(plain.status.code(), verbose.status.code());
    assert_eq!(plain.stdout, verbose.stdout);
    assert!(plain.stderr.is_empty());
    let text = String::from_utf8(plain.stdout).unwrap();
    // Existing parser errors can include continuation lines; verbose preserves them too.
    if claude != "ERROR" && codex != "ERROR" {
        assert_eq!(text.lines().count(), 3);
    }
    assert!(text.starts_with("binary: OK "));
    assert!(text.lines().any(|line| line.starts_with(&format!("claude-desktop: {claude}"))), "{text}");
    assert!(text.lines().any(|line| line.starts_with(&format!("codex: {codex}"))), "{text}");
    let detail = String::from_utf8(verbose.stderr).unwrap();
    assert!(detail.contains("does not verify MCP connection or Monitor display"));
    assert!(detail.contains("not created; historical results"));
    for (host, status) in [("claude-desktop", claude), ("codex", codex)] {
        assert_eq!(detail.contains(&format!("{host} (NOT_INSTALLED): no settings folder found;")), status == "NOT_INSTALLED", "{detail}");
        assert_eq!(detail.contains(&format!("{host} (NOT_INSTALLED): 설정 폴더를 찾지 못했습니다.")), status == "NOT_INSTALLED", "{detail}");
    }
    if claude != "NOT_INSTALLED" && codex != "NOT_INSTALLED" {
        assert!(!detail.contains("NOT_INSTALLED"), "present Hosts must not get missing-folder advice: {detail}");
    }
}

#[test]
fn verbose_doctor_only_guides_absent_hosts_and_preserves_stdout_and_exit_status() {
    let mut random = [0_u8; 8];
    getrandom::fill(&mut random).unwrap();
    let root = Profile(std::env::temp_dir().join(format!("gil-doctor-cli-{:016x}", u64::from_ne_bytes(random))));
    std::fs::create_dir_all(&root.0).unwrap();
    let installed = run(Path::new(env!("CARGO_BIN_EXE_gil")), &["install", "--no-wait"], &root.0);
    assert!(installed.status.success(), "{}", String::from_utf8_lossy(&installed.stderr));
    assert!(String::from_utf8_lossy(&installed.stdout).contains("PENDING is not completed registration"));
    // Match the installer's native separators when writing synthetic registrations.
    let fixed = if cfg!(windows) { root.0.join("Local").join("Programs").join("gil").join("gil.exe") }
        else { root.0.join("home/Library/Application Support/GIL/bin/gil") };
    check_doctor(&fixed, &root.0, "NOT_INSTALLED", "NOT_INSTALLED", true);

    let codex = root.0.join("absent-codex/config.toml");
    std::fs::create_dir_all(codex.parent().unwrap()).unwrap();
    check_doctor(&fixed, &root.0, "NOT_INSTALLED", "MISSING", false);
    assert!(!codex.exists(), "diagnosis must not create settings");

    let claude_dir = if cfg!(windows) { root.0.join("Roaming/Claude") }
        else { root.0.join("home/Library/Application Support/Claude") };
    std::fs::create_dir_all(&claude_dir).unwrap();
    let claude = claude_dir.join("claude_desktop_config.json");
    std::fs::write(&claude, r#"{"theme":"dark"}"#).unwrap();
    let old = root.0.join("old/gil-launcher.exe");
    let stale = format!("[mcp_servers.gil]\ncommand = {}\nargs = ['mcp', '--serve']\n", serde_json::to_string(&old.to_string_lossy()).unwrap());
    std::fs::write(&codex, &stale).unwrap();
    // The real-device regression: Claude is found but unregistered, Codex has an old GIL entry.
    check_doctor(&fixed, &root.0, "MISSING", "STALE", false);
    assert_eq!(std::fs::read_to_string(&claude).unwrap(), r#"{"theme":"dark"}"#);
    assert_eq!(std::fs::read_to_string(&codex).unwrap(), stale);

    std::fs::write(&claude, "{ broken").unwrap();
    std::fs::write(&codex, "[broken").unwrap();
    check_doctor(&fixed, &root.0, "ERROR", "ERROR", false);
    assert_eq!(std::fs::read_to_string(&claude).unwrap(), "{ broken");
    assert_eq!(std::fs::read_to_string(&codex).unwrap(), "[broken");

    let registered = serde_json::json!({"theme": "dark", "mcpServers": {"gil": {"command": fixed, "args": ["mcp", "--serve"]}}}).to_string();
    std::fs::write(&claude, &registered).unwrap();
    let toml = format!("[mcp_servers.gil]\ncommand = {}\nargs = ['mcp', '--serve']\n", serde_json::to_string(&fixed.to_string_lossy()).unwrap());
    std::fs::write(&codex, &toml).unwrap();
    check_doctor(&fixed, &root.0, "OK", "OK", true);
    assert_eq!(std::fs::read_to_string(&claude).unwrap(), registered);
    assert_eq!(std::fs::read_to_string(&codex).unwrap(), toml);

    std::fs::remove_dir_all(codex.parent().unwrap()).unwrap();
    check_doctor(&fixed, &root.0, "OK", "NOT_INSTALLED", true);
    assert!(!root.0.join(".gil").exists());
    assert!(!fixed.parent().unwrap().join("install-log.txt").exists(), "diagnosis must not create a helper log");
    assert!(!run(&fixed, &["doctor", "--unknown"], &root.0).status.success());
}
