//! Where things live on this PC. Every rule takes the environment as a value so the tests can
//! lay out a fake user profile in a temporary folder.

use std::path::{Path, PathBuf};

/// The parts of the process environment the installer reads. Nothing else is consulted.
#[derive(Debug, Clone, Default)]
pub struct Env {
    /// `%LOCALAPPDATA%` (Windows).
    pub local_app_data: Option<PathBuf>,
    /// `%APPDATA%` (Windows).
    pub app_data: Option<PathBuf>,
    /// `%USERPROFILE%` on Windows, `$HOME` elsewhere.
    pub home: Option<PathBuf>,
    /// `CODEX_HOME`, when set.
    pub codex_home: Option<PathBuf>,
    /// Running inside an MSIX package (Microsoft Store channel). The executable then lives in
    /// the read-only package folder and Hosts register the App Execution Alias instead.
    pub packaged: bool,
}

impl Env {
    pub fn from_process() -> Env {
        let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        Env {
            local_app_data: var("LOCALAPPDATA"),
            app_data: var("APPDATA"),
            home: if cfg!(windows) { var("USERPROFILE") } else { var("HOME") },
            codex_home: var("CODEX_HOME"),
            packaged: packaged_now(),
        }
    }
}

/// Whether this process carries MSIX package identity (installed from the Microsoft Store or
/// sideloaded as a signed package). Asked of the OS, never inferred from the path.
pub fn packaged_now() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::APPMODEL_ERROR_NO_PACKAGE;
        use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
        let mut length: u32 = 0;
        // With a zero-length buffer the call only tells us whether there is a package at all.
        let code = unsafe { GetCurrentPackageFullName(&mut length, std::ptr::null_mut()) };
        code != APPMODEL_ERROR_NO_PACKAGE
    }
    #[cfg(not(windows))]
    false
}

/// `%LOCALAPPDATA%\Microsoft\WindowsApps\gil.exe` — the App Execution Alias Windows creates for
/// the packaged app. It is a stable path on every PC, so Hosts register it directly.
pub fn alias_exe(env: &Env) -> Result<PathBuf, String> {
    let local = env.local_app_data.as_ref().ok_or("LOCALAPPDATA is not set")?;
    Ok(local.join("Microsoft").join("WindowsApps").join("gil.exe"))
}

/// `%LOCALAPPDATA%\Programs\gil\gil.exe` — the one path Hosts register. macOS gets the
/// equivalent under Application Support so the same code can be exercised there; the macOS
/// user channel itself is still the Plugin/archive described in the install guide.
/// Linux: `~/.local/share/gil/bin/gil`, the per-user data location (the XDG default, spelled
/// from `$HOME` only so the registered path does not move with a session variable). The folder
/// holds this executable and its `install.json` and nothing else; no administrator rights.
pub fn fixed_exe(env: &Env) -> Result<PathBuf, String> {
    if env.packaged {
        alias_exe(env)
    } else if cfg!(windows) {
        let local = env.local_app_data.as_ref().ok_or("LOCALAPPDATA is not set")?;
        Ok(local.join("Programs").join("gil").join("gil.exe"))
    } else if cfg!(target_os = "macos") {
        let home = env.home.as_ref().ok_or("HOME is not set")?;
        Ok(home.join("Library").join("Application Support").join("GIL").join("bin").join("gil"))
    } else if cfg!(target_os = "linux") {
        let home = env.home.as_ref().ok_or("HOME is not set")?;
        if !home.is_absolute() { return Err("HOME is not an absolute path".into()); }
        Ok(home.join(".local").join("share").join("gil").join("bin").join("gil"))
    } else {
        Err("gil install supports Windows and Linux (and macOS for development) only".into())
    }
}

/// Store logs belong to GIL's user data, never the OS-managed execution-alias folder.
/// Keep the existing standalone installation's log location for compatibility.
pub fn install_log(env: &Env) -> Result<PathBuf, String> {
    if env.packaged {
        let local = env.local_app_data.as_ref().ok_or("LOCALAPPDATA is not set")?;
        Ok(local.join("GIL").join("logs").join("install-log.txt"))
    } else {
        let fixed = fixed_exe(env)?;
        Ok(fixed.parent().ok_or("fixed path has no parent")?.join("install-log.txt"))
    }
}

/// Every `claude_desktop_config.json` the Claude Desktop on this PC may read, as existing
/// folders. Current Windows builds may use `Claude-Data/<package family>`. Older builds read
/// (`%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude`) while its *Edit Config*
/// button opens `%APPDATA%\Claude`; both are returned so the entry lands wherever the app looks.
/// The package id is discovered, never hard-coded. Empty means Claude Desktop is not installed.
pub fn claude_configs(env: &Env) -> Vec<PathBuf> {
    claude_config_dirs(env).into_iter()
        // An empty directory is not sufficient evidence of a Host in a packaged view:
        // excluded locations may already be materialized before Claude has ever run.
        .filter(|dir| !env.packaged || std::fs::read_dir(dir).map(|mut entries| entries.next().is_some()).unwrap_or(true))
        .map(|dir| dir.join("claude_desktop_config.json")).collect()
}

fn claude_config_dirs(env: &Env) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if cfg!(windows) || cfg!(test) {
        if let Some(local) = &env.local_app_data {
            let mut data: Vec<PathBuf> = std::fs::read_dir(local.join("Claude-Data")).into_iter().flatten().filter_map(Result::ok)
                .filter(|entry| {
                    let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                    name.starts_with("anthropicpbc.claude_") || name.starts_with("claude_")
                })
                .map(|entry| entry.path()).filter(|dir| dir.is_dir()).collect();
            data.sort();
            dirs.extend(data);
            let packages = local.join("Packages");
            let mut found: Vec<PathBuf> = std::fs::read_dir(&packages).into_iter().flatten().filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().starts_with("Claude_"))
                .map(|entry| entry.path().join("LocalCache").join("Roaming").join("Claude"))
                .filter(|dir| dir.is_dir())
                .collect();
            found.sort();
            dirs.extend(found);
        }
        if let Some(appdata) = &env.app_data {
            let dir = appdata.join("Claude");
            if dir.is_dir() { dirs.push(dir); }
        }
    }
    if cfg!(target_os = "macos") && !cfg!(test) {
        if let Some(home) = &env.home {
            let dir = home.join("Library").join("Application Support").join("Claude");
            if dir.is_dir() { dirs.push(dir); }
        }
    }
    dirs
}

/// `CODEX_HOME\config.toml`, else `~/.codex/config.toml`. The folder is the sign that Codex is
/// installed (Codex does not create the file itself). `None` means Codex is not installed.
pub fn codex_config(env: &Env) -> Option<PathBuf> {
    let dir = match &env.codex_home {
        Some(configured) => configured.clone(),
        None => env.home.as_ref()?.join(".codex"),
    };
    dir.is_dir().then(|| dir.join("config.toml"))
}

/// Store installs may only register Hosts in shared (non-virtualized) locations. Discovery
/// remains dynamic, but an unknown Claude package family or custom CODEX_HOME inside AppData
/// must fail visibly instead of reporting success for a private copy no Host can read.
pub(crate) fn require_shared_config(env: &Env, path: &Path) -> Result<(), String> {
    if !env.packaged { return Ok(()); }
    let dir = path.parent().ok_or("settings path has no parent")?;
    let normalized = |p: &Path| -> String {
        p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
            .to_string_lossy().replace('\\', "/").to_lowercase()
    };
    let dir = normalized(dir);
    let inside = |root: &Path| {
        let root = normalized(root);
        dir == root || dir.starts_with(&(root.trim_end_matches('/').to_owned() + "/"))
    };
    let in_appdata = env.local_app_data.iter().chain(env.app_data.iter()).any(|root| inside(root))
        || env.home.as_ref().is_some_and(|home| inside(&home.join("AppData")));
    if !in_appdata { return Ok(()); } // e.g. the default %USERPROFILE%\.codex
    let allowed = env.app_data.as_ref().is_some_and(|root| dir == normalized(&root.join("Claude")))
        || env.local_app_data.as_ref().is_some_and(|root| dir == normalized(
            &root.join("Packages").join("Claude_pzs8sxrjxfjjc").join("LocalCache").join("Roaming").join("Claude")))
        || env.local_app_data.as_ref().is_some_and(|root| dir == normalized(
            &root.join("Claude-Data").join("anthropicpbc.claude_fnn82j28hfe8t")));
    if allowed { return Ok(()); }
    Err(format!("settings location is outside the MSIX shared-directory exclusions: {}; no registration was changed. Use Codex's default user-profile location or a supported Claude Desktop package", path.display()))
}

pub(crate) fn require_shared_configs(env: &Env) -> Result<(), String> {
    for path in claude_configs(env).into_iter().chain(codex_config(env)) {
        require_shared_config(env, &path)?;
    }
    Ok(())
}

#[allow(dead_code)]
pub(crate) fn display(path: &Path) -> String {
    path.display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packaged_host_settings_require_an_explicit_shared_directory() {
        let root = super::super::tests::scratch("shared-configs");
        let local = root.join("AppData").join("Local");
        let roaming = root.join("AppData").join("Roaming");
        let env = Env { local_app_data: Some(local.clone()), app_data: Some(roaming.clone()), home: Some(root.clone()), packaged: true, ..Env::default() };
        let accepted = [roaming.join("Claude"), root.join(".codex"), root.join("custom-codex"),
            local.join("Packages").join("Claude_pzs8sxrjxfjjc").join("LocalCache").join("Roaming").join("Claude"),
            local.join("Claude-Data/anthropicpbc.claude_fnn82j28hfe8t")];
        let refused = [local.join("custom-codex"), roaming.join("Claude-other"), roaming.join("Claude").join("child"),
            local.join("Packages").join("Claude_unknown").join("LocalCache").join("Roaming").join("Claude"),
            root.join("AppData").join("LocalLow").join("codex"),
            local.join("Claude-Data"), local.join("Claude-Data/anthropicpbc.claude_unknown"),
            local.join("Claude-Data/anthropicpbc.claude_fnn82j28hfe8t/child")];
        for dir in accepted.iter().chain(&refused) { std::fs::create_dir_all(dir).unwrap(); }
        for dir in &accepted { assert!(require_shared_config(&env, &dir.join("config.json")).is_ok(), "{}", dir.display()); }
        for dir in &refused {
            let path = dir.join("config.json");
            assert!(require_shared_config(&env, &path).unwrap_err().contains("outside the MSIX"));
            assert!(require_shared_config(&Env { packaged: false, ..env.clone() }, &path).is_ok());
            assert!(!path.exists(), "validation must not write");
        }
        // Discovery still reports an unknown family, so it is an error rather than NOT_INSTALLED.
        std::fs::write(refused[3].join("preferences.json"), b"{}").unwrap();
        assert!(require_shared_configs(&env).is_err());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn packaged_discovery_does_not_treat_an_empty_exclusion_as_an_installed_host() {
        let root = super::super::tests::scratch("empty-exclusion");
        let env = Env { app_data: Some(root.clone()), packaged: true, ..Env::default() };
        let dir = root.join("Claude");
        std::fs::create_dir(&dir).unwrap();
        assert!(claude_configs(&env).is_empty());
        assert_eq!(claude_configs(&Env { packaged: false, ..env.clone() }).len(), 1);
        std::fs::write(dir.join("preferences.json"), b"{}").unwrap();
        assert_eq!(claude_configs(&env), vec![dir.join("claude_desktop_config.json")]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn packaged_discovery_finds_claude_data_and_refuses_unknown_families() {
        let root = super::super::tests::scratch("claude-data");
        let env = Env { local_app_data: Some(root.clone()), packaged: true, ..Env::default() };
        let dir = root.join("Claude-Data/AnthropicPBC.Claude_fnn82j28hfe8t");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(claude_configs(&env).is_empty(), "empty exclusions do not prove a Host exists");
        let config = dir.join("claude_desktop_config.json");
        std::fs::write(&config, br#"{"theme":"dark"}"#).unwrap();
        assert_eq!(claude_configs(&env), vec![config.clone()]);
        assert!(require_shared_configs(&env).is_ok());
        let unknown = root.join("Claude-Data/anthropicpbc.claude_unknown");
        std::fs::create_dir_all(&unknown).unwrap();
        std::fs::write(unknown.join("preferences.json"), b"{}").unwrap();
        assert_eq!(claude_configs(&env).len(), 2);
        assert!(require_shared_configs(&env).unwrap_err().contains("outside the MSIX"));
        assert_eq!(std::fs::read(config).unwrap(), br#"{"theme":"dark"}"#);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn claude_configs_discovers_package_cache_and_roaming_folders_without_a_hard_coded_id() {
        let root = super::super::tests::scratch("claude-paths");
        let local = root.join("Local");
        let roaming = root.join("Roaming");
        let env = Env { local_app_data: Some(local.clone()), app_data: Some(roaming.clone()), home: None, codex_home: None, packaged: false };
        assert!(claude_configs(&env).is_empty(), "nothing installed yet");

        let cache = local.join("Packages").join("Claude_abc123def").join("LocalCache").join("Roaming").join("Claude");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::create_dir_all(local.join("Packages").join("Other_x").join("LocalCache").join("Roaming").join("Claude")).unwrap();
        std::fs::create_dir_all(roaming.join("Claude")).unwrap();
        let found = claude_configs(&env);
        assert_eq!(found, vec![cache.join("claude_desktop_config.json"), roaming.join("Claude").join("claude_desktop_config.json")]);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn codex_config_prefers_codex_home_and_needs_the_folder() {
        let root = super::super::tests::scratch("codex-paths");
        let home = root.join("home");
        std::fs::create_dir_all(&home).unwrap();
        let env = Env { local_app_data: None, app_data: None, home: Some(home.clone()), codex_home: None, packaged: false };
        assert_eq!(codex_config(&env), None, "no .codex folder → not installed");
        std::fs::create_dir_all(home.join(".codex")).unwrap();
        assert_eq!(codex_config(&env), Some(home.join(".codex").join("config.toml")));
        let custom = root.join("custom-codex");
        std::fs::create_dir_all(&custom).unwrap();
        let env = Env { codex_home: Some(custom.clone()), ..env };
        assert_eq!(codex_config(&env), Some(custom.join("config.toml")));
        let _ = std::fs::remove_dir_all(root);
    }

    /// Linux has a per-user fixed path and no Claude Desktop settings folder to discover: a macOS
    /// or Windows location is never reported there as an installed Host.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_places_the_core_under_the_users_data_folder_and_needs_an_absolute_home() {
        let env = Env { home: Some(PathBuf::from("/home/someone")), ..Env::default() };
        assert_eq!(fixed_exe(&env).unwrap(), PathBuf::from("/home/someone/.local/share/gil/bin/gil"));
        assert_eq!(install_log(&env).unwrap(), PathBuf::from("/home/someone/.local/share/gil/bin/install-log.txt"));
        assert!(fixed_exe(&Env::default()).is_err(), "no HOME, no guess");
        assert!(fixed_exe(&Env { home: Some(PathBuf::from("relative")), ..Env::default() }).is_err());
    }

    #[test]
    fn a_packaged_process_registers_the_app_execution_alias() {
        let env = Env { local_app_data: Some(PathBuf::from("/L")), app_data: None, home: Some(PathBuf::from("/H")), codex_home: None, packaged: true };
        assert_eq!(fixed_exe(&env).unwrap(), PathBuf::from("/L").join("Microsoft").join("WindowsApps").join("gil.exe"));
        let unpackaged = Env { packaged: false, ..env };
        assert_ne!(fixed_exe(&unpackaged).unwrap(), fixed_exe(&Env { packaged: true, ..unpackaged.clone() }).unwrap());
    }
}
