//! Velopack updater integration aligned with `TFLivesStudio/TFLSetup`.
//!
//! Uses the exact same OS-prefixed channel convention (`win-stable`, `win-beta`,
//! `linux-stable`, `linux-beta`, `osx-stable`, `osx-beta`) and enables GitHub
//! pre-releases automatically for the Beta channel.
use velopack::sources::GithubSource;
use velopack::{UpdateCheck, UpdateManager, UpdateOptions};

pub const DEFAULT_REPO_URL: &str = "https://github.com/TFLivesStudio/TFLClient";

fn os_prefix() -> &'static str {
    if cfg!(target_os = "windows") {
        "win"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

pub fn channel_for_os(os: &str, beta: bool) -> String {
    let base = if beta { "beta" } else { "stable" };
    format!("{os}-{base}")
}

pub fn current_channel(beta: bool) -> String {
    channel_for_os(os_prefix(), beta)
}

fn build_manager(beta: bool) -> Result<UpdateManager, String> {
    let channel = current_channel(beta);
    let source = GithubSource::new(DEFAULT_REPO_URL, None, beta);
    let options = UpdateOptions {
        AllowVersionDowngrade: beta,
        ExplicitChannel: Some(channel),
        MaximumDeltasBeforeFallback: 10,
    };
    UpdateManager::new_boxed(Box::new(source), Some(options), None)
        .map_err(|_| "Instala TFL Client con TFLSetup para habilitar actualizaciones automáticas.".into())
}

/// Checks if a newer Velopack release is available for the active channel.
/// Returns `Ok(Some(version))` when an update is found, `Ok(None)` when up to date.
#[allow(dead_code)]
pub fn check_for_updates(beta: bool) -> Result<Option<String>, String> {
    let um = build_manager(beta)?;
    match um.check_for_updates().map_err(|e| e.to_string())? {
        UpdateCheck::UpdateAvailable(info) => Ok(Some(info.TargetFullRelease.Version)),
        UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty => Ok(None),
    }
}

/// Downloads and applies the latest update on the active channel, restarting the app.
#[allow(dead_code)]
pub fn download_and_apply(beta: bool) -> Result<(), String> {
    let um = build_manager(beta)?;
    let info = match um.check_for_updates().map_err(|e| e.to_string())? {
        UpdateCheck::UpdateAvailable(info) => info,
        UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty => return Ok(()),
    };
    um.download_updates(&info, None)
        .map_err(|e| e.to_string())?;
    um.apply_updates_and_restart(&*info)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_matches_tflsetup_convention() {
        assert_eq!(channel_for_os("win", false), "win-stable");
        assert_eq!(channel_for_os("win", true), "win-beta");
        assert_eq!(channel_for_os("linux", false), "linux-stable");
        assert_eq!(channel_for_os("linux", true), "linux-beta");
        assert_eq!(channel_for_os("osx", false), "osx-stable");
        assert_eq!(channel_for_os("osx", true), "osx-beta");
        let cur = current_channel(false);
        assert!(cur.ends_with("-stable"));
    }
}
