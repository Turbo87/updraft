use super::CatalogStatus;
use crate::enroute::subscriptions::StatusChannels;
use tauri::ipc::Channel;

pub type CatalogSubscriptions = StatusChannels<CatalogStatus>;

#[tauri::command(async)]
pub fn subscribe_enroute_catalog(
    channel: Channel<CatalogStatus>,
    state: tauri::State<'_, CatalogSubscriptions>,
) -> Result<(), &'static str> {
    state
        .subscribe(channel)
        .map_err(|_| "Could not subscribe to catalog status")
}

#[tauri::command(async)]
pub fn unsubscribe_enroute_catalog(channel_id: u32, state: tauri::State<'_, CatalogSubscriptions>) {
    state.unsubscribe(channel_id);
}

#[cfg(test)]
mod tests;
