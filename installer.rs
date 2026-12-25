// Native Windows App Installer, Uninstaller & Default Apps Registration
// Allows rusty-player.exe (and RustyPlayer-Setup.exe) to install itself directly into Windows
// with zero external scripts or admin elevation required!

use anyhow::{anyhow, Context, Result};
use std::path::{Path, PathBuf};

#[cfg(windows)]
use crate::tools::configure_background_cmd;
#[cfg(windows)]
use std::fs;
#[cfg(windows)]
use std::process::Command;

pub const APP_NAME: &str = "Rusty Player";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const MEDIA_EXTENSIONS: &[&str] = &[
    ".mp4", ".mkv", ".webm", ".avi", ".mov", ".wmv", ".flv", ".ts", ".m4v", ".mpg", ".mpeg",
    ".gif", ".mp3", ".wav", ".flac", ".ogg", ".opus", ".m4a", ".aac", ".aiff",
];

#[cfg(windows)]
pub fn install_dir() -> Result<PathBuf> {
    let local_app_data = std::env::var("LOCALAPPDATA")
        .context("LOCALAPPDATA environment variable is not set")?;
    Ok(PathBuf::from(local_app_data)
        .join("Programs")
        .join("RustyPlayer"))
}

#[cfg(not(windows))]
pub fn install_dir() -> Result<PathBuf> {
    Err(anyhow!("Windows app installation is only supported on Windows"))
}

#[cfg(windows)]
pub fn installed_exe_path() -> Result<PathBuf> {
    Ok(install_dir()?.join("rusty-player.exe"))
}

#[cfg(not(windows))]
pub fn installed_exe_path() -> Result<PathBuf> {
    Err(anyhow!("Windows app installation is only supported on Windows"))
}

/// Returns true if the currently running `rusty-player.exe` is already installed in `%LOCALAPPDATA%\Programs\RustyPlayer`
/// and registered under Windows `RegisteredApplications`.
#[cfg(windows)]
pub fn is_installed_in_windows() -> bool {
    let Ok(target_exe) = installed_exe_path() else {
        return false;
    };
    if !target_exe.exists() {
        return false;
    }
    let mut cmd = Command::new("reg.exe");
    configure_background_cmd(&mut cmd);
    cmd.args([
        "query",
        r"HKCU\Software\RegisteredApplications",
        "/v",
        APP_NAME,
    ])
    .output()
    .map(|o| o.status.success())
    .unwrap_or(false)
}

#[cfg(not(windows))]
pub fn is_installed_in_windows() -> bool {
    true
}

#[cfg(windows)]
fn reg_add(key: &str, value_name: Option<&str>, reg_type: &str, data: &str) -> Result<()> {
    let mut cmd = Command::new("reg.exe");
    configure_background_cmd(&mut cmd);
    cmd.args(["add", key]);
    match value_name {
        Some(name) => cmd.args(["/v", name]),
        None => cmd.arg("/ve"),
    };
    cmd.args(["/t", reg_type, "/d", data, "/f"]);
    let out = cmd.output().context("Failed to execute reg.exe")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(anyhow!("reg.exe add failed on {}: {}", key, err.trim()));
    }
    Ok(())
}

#[cfg(windows)]
fn reg_delete_key(key: &str) {
    let mut cmd = Command::new("reg.exe");
    configure_background_cmd(&mut cmd);
    let _ = cmd.args(["delete", key, "/f"]).output();
}

#[cfg(windows)]
fn reg_delete_value(key: &str, value_name: &str) {
    let mut cmd = Command::new("reg.exe");
    configure_background_cmd(&mut cmd);
    let _ = cmd.args(["delete", key, "/v", value_name, "/f"]).output();
}

/// Installs the given `source_exe` (or raw `exe_bytes` if provided by the Setup bundle) into
/// `%LOCALAPPDATA%\Programs\RustyPlayer`, embeds the `.ico`, registers file associations for
/// Windows "Default Apps" & "Open with", registers in Installed Apps (with built-in `--uninstall`),
/// and creates Start Menu + Desktop shortcuts.
#[cfg(windows)]
pub fn install_windows_app(
    source_exe: Option<&Path>,
    embedded_exe_bytes: Option<&[u8]>,
    ico_bytes: &[u8],
    create_desktop_shortcut: bool,
) -> Result<PathBuf> {
    let dir = install_dir()?;
    fs::create_dir_all(&dir).context("Failed to create RustyPlayer install folder")?;

    let target_exe = dir.join("rusty-player.exe");
    let target_ico = dir.join("rusty-player.ico");

    // Write the icon file
    fs::write(&target_ico, ico_bytes).context("Failed to write rusty-player.ico")?;

    // Copy or extract rusty-player.exe unless we are already running from target_exe itself
    let current_exe = std::env::current_exe().ok();
    let running_from_target = current_exe
        .as_ref()
        .map(|p| p.eq_ignore_ascii_case_path(&target_exe))
        .unwrap_or(false);

    if !running_from_target {
        if let Some(bytes) = embedded_exe_bytes {
            fs::write(&target_exe, bytes).context("Failed to extract rusty-player.exe")?;
        } else if let Some(src) = source_exe {
            fs::copy(src, &target_exe).context("Failed to copy rusty-player.exe")?;
        } else if let Some(ref cur) = current_exe {
            fs::copy(cur, &target_exe).context("Failed to copy current executable")?;
        } else {
            return Err(anyhow!("No source executable available to install"));
        }
    }

    let exe_str = target_exe.display().to_string();
    let ico_str = target_ico.display().to_string();
    let dir_str = dir.display().to_string();
    let open_cmd = format!("\"{}\" \"%1\"", exe_str);
    let uninstall_cmd = format!("\"{}\" --uninstall", exe_str);
    let prog_id = "RustyPlayer.MediaFile";

    // 1. ProgID registration
    let prog_key = format!(r"HKCU\Software\Classes\{}", prog_id);
    reg_add(&prog_key, None, "REG_SZ", "Rusty Player Media File")?;
    reg_add(&prog_key, Some("FriendlyTypeName"), "REG_SZ", "Rusty Player Media File")?;
    reg_add(&format!(r"{}\DefaultIcon", prog_key), None, "REG_SZ", &ico_str)?;
    reg_add(&format!(r"{}\shell\open", prog_key), Some("FriendlyAppName"), "REG_SZ", APP_NAME)?;
    reg_add(&format!(r"{}\shell\open\command", prog_key), None, "REG_SZ", &open_cmd)?;

    // 2. Applications\rusty-player.exe (Windows "Open with..." list)
    let app_cls = r"HKCU\Software\Classes\Applications\rusty-player.exe";
    reg_add(app_cls, Some("FriendlyAppName"), "REG_SZ", APP_NAME)?;
    reg_add(&format!(r"{}\DefaultIcon", app_cls), None, "REG_SZ", &ico_str)?;
    reg_add(&format!(r"{}\shell\open\command", app_cls), None, "REG_SZ", &open_cmd)?;

    // 3. Capabilities & RegisteredApplications (Windows Settings -> Apps -> Default Apps)
    let cap_key = r"HKCU\Software\RustyPlayer\Capabilities";
    let assoc_key = r"HKCU\Software\RustyPlayer\Capabilities\FileAssociations";
    reg_add(cap_key, Some("ApplicationName"), "REG_SZ", APP_NAME)?;
    reg_add(
        cap_key,
        Some("ApplicationDescription"),
        "REG_SZ",
        "Fast, lightweight Rust media player with floating controls, 300% audio booster, and auto Picture-in-Picture.",
    )?;
    reg_add(cap_key, Some("ApplicationIcon"), "REG_SZ", &ico_str)?;

    for &ext in MEDIA_EXTENSIONS {
        reg_add(assoc_key, Some(ext), "REG_SZ", prog_id)?;
        reg_add(&format!(r"{}\SupportedTypes", app_cls), Some(ext), "REG_SZ", "")?;
        reg_add(
            &format!(r"HKCU\Software\Classes\{}\OpenWithProgids", ext),
            Some(prog_id),
            "REG_SZ",
            "",
        )?;
    }

    reg_add(
        r"HKCU\Software\RegisteredApplications",
        Some(APP_NAME),
        "REG_SZ",
        r"Software\RustyPlayer\Capabilities",
    )?;

    // 4. App Paths (Win+R -> rusty-player)
    let app_path_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\rusty-player.exe";
    reg_add(app_path_key, None, "REG_SZ", &exe_str)?;
    reg_add(app_path_key, Some("Path"), "REG_SZ", &dir_str)?;

    // 5. Windows Settings -> Installed Apps (Add/Remove Programs) using native `--uninstall`
    let uninstall_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\RustyPlayer";
    let size_kb = fs::metadata(&target_exe)
        .map(|m| (m.len() / 1024).to_string())
        .unwrap_or_else(|_| "12000".to_string());
    reg_add(uninstall_key, Some("DisplayName"), "REG_SZ", APP_NAME)?;
    reg_add(uninstall_key, Some("DisplayVersion"), "REG_SZ", APP_VERSION)?;
    reg_add(uninstall_key, Some("Publisher"), "REG_SZ", "Zaid (rusty-player)")?;
    reg_add(uninstall_key, Some("InstallLocation"), "REG_SZ", &dir_str)?;
    reg_add(uninstall_key, Some("DisplayIcon"), "REG_SZ", &ico_str)?;
    reg_add(uninstall_key, Some("UninstallString"), "REG_SZ", &uninstall_cmd)?;
    reg_add(uninstall_key, Some("NoModify"), "REG_DWORD", "1")?;
    reg_add(uninstall_key, Some("NoRepair"), "REG_DWORD", "1")?;
    reg_add(uninstall_key, Some("EstimatedSize"), "REG_DWORD", &size_kb)?;

    // 6. Start Menu & Desktop Shortcuts + Shell Notification
    let desktop_flag = if create_desktop_shortcut { "$true" } else { "$false" };
    let ps_script = format!(
        r#"
$ws = New-Object -ComObject WScript.Shell
$targets = @("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Rusty Player.lnk")
if ({desktop_flag}) {{ $targets += "$env:USERPROFILE\Desktop\Rusty Player.lnk" }}
foreach ($p in $targets) {{
    $lnk = $ws.CreateShortcut($p)
    $lnk.TargetPath = '{exe}'
    $lnk.WorkingDirectory = $env:USERPROFILE
    $lnk.IconLocation = '{ico}'
    $lnk.Description = 'Rusty Player — Fast Rust Media Player'
    $lnk.Save()
}}
$userPath = [Environment]::GetEnvironmentVariable('PATH', 'User')
if ($userPath -notlike '*{dir}*') {{
    [Environment]::SetEnvironmentVariable('PATH', "{dir};$userPath", 'User')
}}
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class SN {{ [DllImport("shell32.dll")] public static extern void SHChangeNotify(int id, uint flags, IntPtr a, IntPtr b); }}'
[SN]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
"#,
        desktop_flag = desktop_flag,
        exe = exe_str.replace('\'', "''"),
        ico = ico_str.replace('\'', "''"),
        dir = dir_str.replace('\'', "''"),
    );

    let mut ps = Command::new("powershell.exe");
    configure_background_cmd(&mut ps);
    let _ = ps
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_script])
        .output();

    Ok(target_exe)
}

#[cfg(not(windows))]
pub fn install_windows_app(
    _source_exe: Option<&Path>,
    _embedded_exe_bytes: Option<&[u8]>,
    _ico_bytes: &[u8],
    _create_desktop_shortcut: bool,
) -> Result<PathBuf> {
    Err(anyhow!("Windows app installation is only supported on Windows"))
}

/// Cleanly removes all Rusty Player registry keys, shortcuts, and schedules deletion of `%LOCALAPPDATA%\Programs\RustyPlayer`.
#[cfg(windows)]
pub fn uninstall_windows_app() -> Result<()> {
    let dir = install_dir()?;
    let prog_id = "RustyPlayer.MediaFile";

    reg_delete_key(r"HKCU\Software\RustyPlayer");
    reg_delete_key(&format!(r"HKCU\Software\Classes\{}", prog_id));
    reg_delete_key(r"HKCU\Software\Classes\Applications\rusty-player.exe");
    reg_delete_key(r"HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\rusty-player.exe");
    reg_delete_value(r"HKCU\Software\RegisteredApplications", APP_NAME);
    reg_delete_key(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\RustyPlayer");

    for &ext in MEDIA_EXTENSIONS {
        reg_delete_value(
            &format!(r"HKCU\Software\Classes\{}\OpenWithProgids", ext),
            prog_id,
        );
    }

    if let Ok(profile) = std::env::var("USERPROFILE") {
        let _ = fs::remove_file(PathBuf::from(profile).join("Desktop").join("Rusty Player.lnk"));
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let _ = fs::remove_file(
            PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Rusty Player.lnk"),
        );
    }

    // Spawn a brief detached cmd cleanup so the currently running exe can exit before deletion
    let mut cmd = Command::new("cmd.exe");
    configure_background_cmd(&mut cmd);
    let _ = cmd
        .args([
            "/C",
            &format!("ping 127.0.0.1 -n 2 >nul & rmdir /S /Q \"{}\"", dir.display()),
        ])
        .spawn();

    Ok(())
}

#[cfg(not(windows))]
pub fn uninstall_windows_app() -> Result<()> {
    Ok(())
}

/// Opens the Windows Settings -> Default Apps page directly so the user can pick Rusty Player with one click.
#[cfg(windows)]
pub fn open_windows_default_apps_settings() {
    let mut cmd = Command::new("cmd.exe");
    configure_background_cmd(&mut cmd);
    let _ = cmd
        .args(["/C", "start", "", "ms-settings:defaultapps?registeredAppUser=Rusty%20Player"])
        .spawn();
}

#[cfg(not(windows))]
pub fn open_windows_default_apps_settings() {}

#[cfg(windows)]
trait PathEqIgnoreCase {
    fn eq_ignore_ascii_case_path(&self, other: &Path) -> bool;
}

#[cfg(windows)]
impl PathEqIgnoreCase for PathBuf {
    fn eq_ignore_ascii_case_path(&self, other: &Path) -> bool {
        self.to_string_lossy()
            .eq_ignore_ascii_case(&other.to_string_lossy())
    }
}
