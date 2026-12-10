//! Ends the app.

use crate::debug_recording::DebugRecorder;
use tauri::Manager as _;

/// Runs the steps that must finish before the app exits.
///
/// Each quit path calls this function, so a new step applies to all of them.
pub async fn shut_down<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    if let Some(recorder) = app.try_state::<DebugRecorder>() {
        let recorder = recorder.inner().clone();
        recorder.stop_before_exit().await;
    }
}
