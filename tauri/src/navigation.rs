use crate::driver::DriverHandle;
use crate::modes::CommandMode;
use std::fs::File;
use std::io::{BufReader, Write};
use std::path::PathBuf;
use tempfile::NamedTempFile;
use updraft_core::{NavigationTarget, SetNavigationTarget};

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

    pub fn load(&self) -> std::io::Result<Option<NavigationTarget>> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let target: Option<NavigationTarget> = serde_json::from_reader(BufReader::new(file))?;
        if let Some(target) = &target {
            target.validate().map_err(std::io::Error::other)?;
        }
        Ok(target)
    }

    pub fn load_recents(&self) -> std::io::Result<Vec<NavigationTarget>> {
        match File::open(&self.recents) {
            Ok(file) => Ok(serde_json::from_reader(BufReader::new(file))?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        }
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
    use claims::{assert_err, assert_none, assert_ok};

    #[test]
    fn missing_target_is_empty_and_invalid_saved_coordinates_are_rejected() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = NavigationFile::new(directory.path().to_owned());
        assert_none!(assert_ok!(file.load()));
        assert_ok!(std::fs::write(
            &file.path,
            r#"{"type":"waypoint","name":"Invalid","latitudeDegrees":91,"longitudeDegrees":0,"elevationMeters":0}"#
        ));
        assert_err!(file.load());
    }
}
