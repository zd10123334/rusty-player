// Automatic GitHub Releases Updater for Rusty Player
// Checks https://api.github.com/repos/zd10123334/rusty-player/releases/latest in the background,
// compares semantic versions, and lets Windows/Linux users download & install updates in one click.

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use crate::tools::configure_background_cmd;

pub const REPO_OWNER: &str = "zd10123334";
pub const REPO_NAME: &str = "rusty-player";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub latest_version: String,
    pub tag_name: String,
    pub release_url: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub release_notes: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

/// Parses a semantic version string like "v1.1.0" or "1.0.2" into `(major, minor, patch)`.
pub fn parse_semver(v: &str) -> (u32, u32, u32) {
    let trimmed = v.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split('-').next().unwrap_or(trimmed);
    let mut parts = core.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// Returns `true` if `latest` is strictly newer than `current`.
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

/// Queries GitHub's latest release API asynchronously (call from a background thread).
/// Returns `Ok(Some(UpdateInfo))` if a newer version is available, or `Ok(None)` if up to date.
pub fn check_for_update() -> Result<Option<UpdateInfo>> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        REPO_OWNER, REPO_NAME
    );

    let json_bytes = fetch_url_bytes(&url)?;
    let release: GhRelease =
        serde_json::from_slice(&json_bytes).context("Failed to parse GitHub release JSON")?;

    let latest_clean = release.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    if !is_newer_version(&latest_clean, CURRENT_VERSION) {
        return Ok(None);
    }

    // Pick the best platform asset:
    // Windows -> prefer RustyPlayer-Setup.exe, fallback to rusty-player.exe
    // Linux   -> prefer .tar.gz, fallback to .deb
    let selected_asset = if cfg!(windows) {
        release
            .assets
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case("RustyPlayer-Setup.exe"))
            .or_else(|| {
                release
                    .assets
                    .iter()
                    .find(|a| a.name.eq_ignore_ascii_case("rusty-player.exe"))
            })
    } else {
        release
            .assets
            .iter()
            .find(|a| a.name.ends_with(".tar.gz"))
            .or_else(|| release.assets.iter().find(|a| a.name.ends_with(".deb")))
    };

    Ok(Some(UpdateInfo {
        latest_version: latest_clean,
        tag_name: release.tag_name,
        release_url: release.html_url,
        download_url: selected_asset.map(|a| a.browser_download_url.clone()),
        asset_name: selected_asset.map(|a| a.name.clone()),
        release_notes: release.body,
    }))
}

/// Downloads the update binary and applies it automatically (on Windows, replaces the installed
/// `rusty-player.exe` via the downloaded `RustyPlayer-Setup.exe --silent` and relaunches).
/// Returns `Ok(true)` if the current process should exit immediately so the updater finishes swap.
pub fn download_and_apply_update(info: &UpdateInfo) -> Result<bool> {
    let Some(ref download_url) = info.download_url else {
        open_release_page(&info.release_url);
        return Ok(false);
    };
    let asset_name = info
        .asset_name
        .as_deref()
        .unwrap_or("RustyPlayer-Setup.exe");

    let dest_path = std::env::temp_dir().join(format!("rusty_update_{}", asset_name));
    download_file(download_url, &dest_path)?;

    #[cfg(windows)]
    {
        if asset_name.eq_ignore_ascii_case("RustyPlayer-Setup.exe") {
            let installed_exe = crate::installer::installed_exe_path()
                .unwrap_or_else(|_| std::env::current_exe().unwrap_or_else(|_| PathBuf::from("rusty-player.exe")));
            // Detached updater chain: wait 1s for current player to close -> run Setup --silent -> relaunch updated player!
            let ps_cmd = format!(
                "Start-Sleep -Seconds 1; & '{setup}' --silent; Start-Sleep -Seconds 2; if (Test-Path '{exe}') {{ Start-Process '{exe}' }}; Remove-Item -Force '{setup}' -ErrorAction SilentlyContinue",
                setup = dest_path.display().to_string().replace('\'', "''"),
                exe = installed_exe.display().to_string().replace('\'', "''"),
            );
            let mut cmd = Command::new("powershell.exe");
            configure_background_cmd(&mut cmd);
            cmd.args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &ps_cmd,
            ])
            .spawn()
            .context("Failed to launch silent updater helper")?;
            return Ok(true);
        } else {
            // Standalone rusty-player.exe replacement
            let cur = std::env::current_exe().context("Could not determine current exe")?;
            let ps_cmd = format!(
                "Start-Sleep -Seconds 1; Copy-Item -Force '{src}' '{dst}'; Start-Process '{dst}'; Remove-Item -Force '{src}' -ErrorAction SilentlyContinue",
                src = dest_path.display().to_string().replace('\'', "''"),
                dst = cur.display().to_string().replace('\'', "''"),
            );
            let mut cmd = Command::new("powershell.exe");
            configure_background_cmd(&mut cmd);
            cmd.args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &ps_cmd,
            ])
            .spawn()
            .context("Failed to launch standalone exe updater")?;
            return Ok(true);
        }
    }

    #[cfg(not(windows))]
    {
        // On Linux: if .tar.gz was downloaded, extract & run install.sh automatically in user-scope (~/.local/bin)
        if asset_name.ends_with(".tar.gz") {
            let work_dir = std::env::temp_dir().join("rusty_player_linux_update");
            let _ = std::fs::remove_dir_all(&work_dir);
            std::fs::create_dir_all(&work_dir)?;
            let status = Command::new("tar")
                .args(["-xzf"])
                .arg(&dest_path)
                .arg("-C")
                .arg(&work_dir)
                .status()
                .context("Failed to extract Linux update archive")?;
            if status.success() {
                if let Ok(entries) = std::fs::read_dir(&work_dir) {
                    for entry in entries.flatten() {
                        let install_sh = entry.path().join("install.sh");
                        if install_sh.exists() {
                            let _ = Command::new("bash").arg(&install_sh).status();
                            let home_bin = std::env::var("HOME")
                                .map(|h| PathBuf::from(h).join(".local/bin/rusty-player"))
                                .unwrap_or_else(|_| PathBuf::from("rusty-player"));
                            let _ = Command::new(home_bin).spawn();
                            return Ok(true);
                        }
                    }
                }
            }
        }
        open_release_page(&info.release_url);
        Ok(false)
    }
}

pub fn open_release_page(url: &str) {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("cmd.exe");
        configure_background_cmd(&mut cmd);
        let _ = cmd.args(["/C", "start", "", url]).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

fn fetch_url_bytes(url: &str) -> Result<Vec<u8>> {
    let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    #[cfg(windows)]
    configure_background_cmd(&mut cmd);

    let out = cmd
        .args([
            "-fsSL",
            "--max-time",
            "8",
            "-H",
            "User-Agent: RustyPlayer-Updater",
            "-H",
            "Accept: application/vnd.github+json",
            url,
        ])
        .output()
        .context("Failed to run curl for update check")?;

    if !out.status.success() {
        return Err(anyhow!(
            "Update check HTTP error: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

fn download_file(url: &str, dest: &PathBuf) -> Result<()> {
    let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    #[cfg(windows)]
    configure_background_cmd(&mut cmd);

    let out = cmd
        .args([
            "-fsSL",
            "--max-time",
            "180",
            "-H",
            "User-Agent: RustyPlayer-Updater",
            "-o",
        ])
        .arg(dest)
        .arg(url)
        .output()
        .context("Failed to download update package")?;

    if !out.status.success() {
        return Err(anyhow!(
            "Download failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}
