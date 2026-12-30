//! The public folder of the phone.

use super::PublicStorage;
use anyhow::Context as _;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use tauri::{AppHandle, Runtime};
use tauri_plugin_updraft::UpdraftMobileExt as _;

pub struct PhoneStorage<R: Runtime> {
    app: AppHandle<R>,
    /// The folder does not change, and the plugin works only while the app has a window.
    root: OnceLock<PathBuf>,
}

impl<R: Runtime> PhoneStorage<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self {
            app,
            root: OnceLock::new(),
        }
    }
}

impl<R: Runtime> PublicStorage for PhoneStorage<R> {
    fn root(&self) -> anyhow::Result<PathBuf> {
        if let Some(root) = self.root.get() {
            return Ok(root.clone());
        }
        let root = self.app.updraft_mobile().public_folder()?;
        let root = root.context("the shared storage is not mounted")?;
        Ok(self.root.get_or_init(|| root).clone())
    }

    fn free_space(&self, folder: &Path) -> io::Result<u64> {
        let storage = rustix::fs::statvfs(folder)?;
        Ok(storage.f_bavail * storage.f_frsize)
    }

    fn revoke_access(&self, path: &Path) -> anyhow::Result<()> {
        Ok(self.app.updraft_mobile().revoke_file_access(path)?)
    }
}
