use crate::connectivity::NetworkState;
use crate::modes::Modes;
use anyhow::{Context, Result, ensure};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tauri::Manager as _;
use tempfile::NamedTempFile;
use tokio::sync::{Notify, watch};
use updraft_core::ReplaceFlarmnetDatabase;
use updraft_flarmnet::FlarmnetDatabase;

const DATABASE_URL: &str = "https://turbo87.github.io/united-flarmnet/united.json";
const MAX_DATABASE_BYTES: usize = 8 * 1024 * 1024;
const MIN_RETRY_DELAY: Duration = Duration::from_secs(60);

/// Sends the stored database to the modes, and starts and manages the service.
///
/// # Errors
///
/// Returns an error when the driver of normal mode stops.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    data_directory: &Path,
    modes: Arc<Modes>,
    network: watch::Receiver<NetworkState>,
) -> Result<()> {
    let path = data_directory.join("united-flarmnet.json");
    let service = Arc::new(FlarmnetService::new(path));
    app.manage(service.clone());
    service.start(modes, network)
}

pub struct FlarmnetService {
    path: PathBuf,
    url: String,
    wake: Notify,
}

impl FlarmnetService {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            url: DATABASE_URL.into(),
            wake: Notify::new(),
        }
    }

    pub fn start(
        self: Arc<Self>,
        modes: Arc<Modes>,
        network: watch::Receiver<NetworkState>,
    ) -> Result<()> {
        let database = Arc::new(self.load());
        let input = ReplaceFlarmnetDatabase(database);
        tauri::async_runtime::block_on(async { modes.lock_setup().await.send(input).await })?;
        tauri::async_runtime::spawn(async move {
            if let Err(error) = self.run(modes, network).await {
                tracing::error!(?error, "FlarmNet refresh worker stopped");
            }
        });
        Ok(())
    }

    #[cfg(target_os = "android")]
    pub fn check_due(&self) {
        self.wake.notify_one();
    }

    async fn run(
        &self,
        modes: Arc<Modes>,
        mut network: watch::Receiver<NetworkState>,
    ) -> Result<()> {
        let current_network = *network.borrow_and_update();
        let mut schedule = RefreshSchedule::new(SystemTime::now(), current_network);
        loop {
            schedule.wait(&self.wake, &mut network).await;
            let refreshed = match self.refresh().await {
                Ok(database) => {
                    let input = ReplaceFlarmnetDatabase(Arc::new(database));
                    modes.lock_setup().await.send(input).await?;
                    true
                }
                Err(error) => {
                    tracing::warn!(?error, "Could not refresh FlarmNet database");
                    false
                }
            };
            schedule.complete(refreshed, SystemTime::now());
        }
    }

    fn load(&self) -> FlarmnetDatabase {
        let cached = (|| -> Result<_> {
            let file = match File::open(&self.path) {
                Ok(file) => file,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error.into()),
            };
            let mut bytes = Vec::new();
            file.take(MAX_DATABASE_BYTES as u64 + 1)
                .read_to_end(&mut bytes)?;
            ensure!(
                bytes.len() <= MAX_DATABASE_BYTES,
                "FlarmNet cache exceeds size limit"
            );
            Ok(Some(FlarmnetDatabase::from_json(&bytes)?))
        })();
        match cached {
            Ok(database) => database.unwrap_or_default(),
            Err(error) => {
                tracing::warn!(?error, "Could not read FlarmNet cache");
                FlarmnetDatabase::default()
            }
        }
    }

    async fn refresh(&self) -> Result<FlarmnetDatabase> {
        let timeout = Duration::from_secs(30);
        let client = crate::http::client().timeout(timeout).build()?;
        let response = client.get(&self.url).send().await?.error_for_status()?;
        let bytes = crate::http::read_bounded_body(
            response,
            MAX_DATABASE_BYTES,
            "FlarmNet download exceeds size limit",
        )
        .await?;
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || {
            let database = FlarmnetDatabase::from_json(&bytes)?;
            let directory = path.parent().context("FlarmNet cache path has no parent")?;
            fs::create_dir_all(directory)?;
            let mut file = NamedTempFile::new_in(directory)?;
            file.write_all(&bytes)?;
            file.as_file().sync_all()?;
            file.persist(path).map_err(|error| error.error)?;
            Ok(database)
        })
        .await?
    }
}

struct RefreshSchedule {
    due: SystemTime,
    /// The end of the last attempt.
    last_attempt: SystemTime,
    failures: usize,
    network: NetworkState,
}

impl RefreshSchedule {
    fn new(now: SystemTime, network: NetworkState) -> Self {
        Self {
            due: now,
            last_attempt: now,
            failures: 0,
            network,
        }
    }

    fn complete(&mut self, success: bool, now: SystemTime) {
        let minutes = if success {
            self.failures = 0;
            180
        } else {
            let retries = [1, 5, 15, 30, 60];
            let minutes = retries[self.failures];
            self.failures = (self.failures + 1).min(retries.len() - 1);
            minutes
        };
        self.last_attempt = now;
        self.due = now + Duration::from_secs(minutes * 60);
    }

    /// Retries a failed refresh early when the network returns or improves.
    ///
    /// The old failures say little about the new network, so the retry delays start again.
    /// `network` can equal the previous state if the network was lost for a short time.
    fn change_network(&mut self, network: NetworkState) {
        let previous = std::mem::replace(&mut self.network, network);
        let worse = network == NetworkState::Unavailable
            || (previous, network) == (NetworkState::Validated, NetworkState::Unvalidated);
        if self.failures > 0 && !worse {
            self.failures = 0;
            self.due = self.due.min(self.last_attempt + MIN_RETRY_DELAY);
        }
    }

    fn remaining(&self, now: SystemTime) -> Duration {
        self.due.duration_since(now).unwrap_or_default()
    }

    /// Waits until a refresh is due and the network is not unavailable.
    async fn wait(&mut self, wake: &Notify, network: &mut watch::Receiver<NetworkState>) {
        loop {
            let remaining = self.remaining(SystemTime::now());
            let paused = self.network == NetworkState::Unavailable;
            tokio::select! {
                // A network change during the last request must apply before a due refresh.
                biased;
                Ok(()) = network.changed() => {
                    let network = *network.borrow_and_update();
                    self.change_network(network);
                },
                _ = tokio::time::sleep(remaining), if !paused => return,
                _ = wake.notified() => {},
            }
        }
    }
}

#[cfg(test)]
mod tests;
