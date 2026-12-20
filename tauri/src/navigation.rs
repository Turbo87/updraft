use crate::driver::DriverHandle;
use crate::json_file;
use crate::modes::CommandMode;
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::Manager as _;
use tempfile::NamedTempFile;
use updraft_core::{
    NavigationTarget, RestoreNavigationTarget, RestoreRecentTargets, SetNavigationTarget,
};

/// Restores the saved navigation target and the recent targets, and manages their files.
///
/// The task must be restored first. Without its route, the core drops the target "task".
///
/// # Errors
///
/// Returns an error when the core rejects the navigation target or when the driver stops.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    config_directory: &Path,
    driver: &DriverHandle,
) -> anyhow::Result<NavigationFile> {
    let file = NavigationFile::new(config_directory.to_owned());
    let target = RestoreNavigationTarget(file.load());
    tauri::async_runtime::block_on(driver.send(target))?.map_err(anyhow::Error::msg)?;
    let recents = RestoreRecentTargets(file.load_recents());
    tauri::async_runtime::block_on(driver.send(recents))?;
    app.manage(file.clone());
    Ok(file)
}

#[derive(Clone)]
pub struct NavigationFile {
    path: PathBuf,
    recents: PathBuf,
    history_changes: std::sync::Arc<tokio::sync::Mutex<()>>,
    changes: std::sync::Arc<tokio::sync::Mutex<()>>,
}

impl NavigationFile {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            path: directory.join("navigation.json"),
            recents: directory.join("recent-targets.json"),
            history_changes: Default::default(),
            changes: Default::default(),
        }
    }

    /// Loads the navigation target, or `None` without a valid one.
    pub fn load(&self) -> Option<NavigationTarget> {
        let target: NavigationTarget =
            json_file::load::<Option<_>>(&self.path, "navigation target")??;
        if let Err(error) = target.validate() {
            tracing::warn!(error, "Could not load navigation target");
            return None;
        }
        Some(target)
    }

    /// Loads the recent targets without the invalid ones.
    pub fn load_recents(&self) -> Vec<NavigationTarget> {
        json_file::load(&self.recents, "recent targets").unwrap_or_default()
    }

    pub async fn save_recents(&self, handle: &DriverHandle) -> Result<bool, String> {
        let _guard = self.history_changes.lock().await;
        let targets = handle
            .send(updraft_core::GetRecentTargets)
            .await
            .map_err(|error| error.to_string())?;
        let path = self.recents.clone();
        match tauri::async_runtime::spawn_blocking(move || save_target_file(path, &targets)).await {
            Ok(Ok(())) => Ok(true),
            error => {
                tracing::warn!(?error, "Could not save recent targets");
                Ok(false)
            }
        }
    }

    /// Applies the target and saves it for normal mode. An overlay saves nothing.
    ///
    /// Returns `false` when the app could not save the target.
    pub async fn select(
        &self,
        mode: &CommandMode,
        target: Option<NavigationTarget>,
    ) -> Result<bool, String> {
        mode.driver
            .send(SetNavigationTarget(target))
            .await
            .map_err(|error| error.to_string())?
            .map_err(str::to_owned)?;
        if !mode.is_normal() {
            return Ok(true);
        }
        self.save_current(&mode.driver).await
    }

    pub async fn save_current(&self, handle: &DriverHandle) -> Result<bool, String> {
        let _guard = self.changes.lock().await;
        let target = handle
            .send(updraft_core::GetNavigationTarget)
            .await
            .map_err(|error| error.to_string())?;
        let path = self.path.clone();
        let result =
            tauri::async_runtime::spawn_blocking(move || save_target_file(path, &target)).await;
        let history_saved = self.save_recents(handle).await?;
        match result {
            Ok(Ok(())) => Ok(history_saved),
            error => {
                tracing::warn!(?error, "Could not save navigation target");
                Ok(false)
            }
        }
    }
}

pub fn save_target_file(path: PathBuf, value: &impl serde::Serialize) -> std::io::Result<()> {
    let directory = path.parent().expect("target file has a directory");
    std::fs::create_dir_all(directory)?;
    let mut temporary = NamedTempFile::new_in(directory)?;
    serde_json::to_writer(&mut temporary, value)?;
    writeln!(temporary)?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_none, assert_ok};

    #[test]
    #[tracing_test::traced_test]
    fn missing_target_is_empty_and_invalid_saved_targets_are_rejected() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = NavigationFile::new(directory.path().to_owned());
        assert_none!(file.load());
        assert!(!logs_contain("WARN"));
        for latitude in ["91", "\"invalid\""] {
            let target = format!(
                r#"{{"type":"waypoint","name":"Invalid","latitudeDegrees":{latitude},"longitudeDegrees":0,"elevationMeters":0}}"#
            );
            assert_ok!(std::fs::write(&file.path, target));
            assert_none!(file.load());
        }
        assert!(logs_contain("Could not load navigation target"));
    }

    #[test]
    fn invalid_recent_targets_are_left_out() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = NavigationFile::new(directory.path().to_owned());
        let saved = r#"[{"type":"unknown"},{"type":"traffic","id":"ABC123"}]"#;
        assert_ok!(std::fs::write(&file.recents, saved));
        let recents = assert_ok!(serde_json::to_string(&file.load_recents()));
        assert_eq!(recents, r#"[{"type":"traffic","id":"ABC123"}]"#);
    }
}
