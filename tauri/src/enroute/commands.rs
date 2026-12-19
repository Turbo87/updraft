use super::queue::{DownloadQueue, DownloadStatus};
use super::subscriptions::StatusChannels;
use std::sync::{Arc, Mutex};
use tauri::ipc::Channel;

pub struct DownloadCommands {
    pub queue: Arc<Mutex<DownloadQueue>>,
    subscribers: StatusChannels<Vec<DownloadStatus>>,
}

impl Default for DownloadCommands {
    fn default() -> Self {
        let queue = Arc::new(Mutex::new(DownloadQueue::default()));
        let status = queue.lock().unwrap().subscribe();
        let subscribers = StatusChannels::new(status);
        Self { queue, subscribers }
    }
}

impl DownloadCommands {
    fn subscribe(&self, channel: Channel<Vec<DownloadStatus>>) -> tauri::Result<()> {
        // Keep queue mutations out of initial delivery.
        let _queue = self.queue.lock().unwrap();
        self.subscribers.subscribe(channel)
    }
}

#[tauri::command(async)]
pub fn subscribe_enroute_downloads(
    channel: Channel<Vec<DownloadStatus>>,
    state: tauri::State<'_, DownloadCommands>,
) -> Result<(), &'static str> {
    state
        .subscribe(channel)
        .map_err(|_| "Could not subscribe to download status")
}

#[tauri::command(async)]
pub fn unsubscribe_enroute_downloads(channel_id: u32, state: tauri::State<'_, DownloadCommands>) {
    state.subscribers.unsubscribe(channel_id);
}

#[tauri::command(async)]
pub fn cancel_enroute_download(path: String, state: tauri::State<'_, DownloadCommands>) {
    state.queue.lock().unwrap().cancel(&path);
}

#[cfg(test)]
mod tests;
