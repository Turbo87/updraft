//! Windows for the activities that Android creates while the process runs.

use std::sync::atomic::{AtomicU32, Ordering};
use tauri::utils::config::WindowConfig;

/// Builds a window on an activity that Android created without one.
///
/// Android destroys the activity when the pilot swipes the app away. The
/// foreground service keeps the process alive, so the next launch creates
/// another activity in the same process.
#[cfg(target_os = "android")]
pub fn attach_window(app: &tauri::AppHandle, activity_id: i32) {
    let windows = &app.config().app.windows;
    let Some(config) = windows.iter().find(|config| config.create) else {
        return;
    };
    let config = relaunched_window(config);
    let window = config.label.as_str();

    match tauri::WebviewWindowBuilder::from_config(app, &config)
        .and_then(|builder| builder.activity_id(activity_id).build())
    {
        Ok(_) => tracing::info!(window, "Rebuilt the webview window"),
        Err(error) => tracing::error!(window, %error, "Could not rebuild the webview window"),
    }
}

/// Returns the configuration with a label that no other window has used.
///
/// Android can create an activity before it destroys the previous one. Tauri
/// rejects a label that is still in use. wry removes the request handlers of a
/// destroyed webview by label, which can be after the new window exists.
fn relaunched_window(config: &WindowConfig) -> WindowConfig {
    static RELAUNCHES: AtomicU32 = AtomicU32::new(1);

    let relaunch = RELAUNCHES.fetch_add(1, Ordering::Relaxed);
    WindowConfig {
        label: format!("{}-{relaunch}", config.label),
        ..config.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::request;
    use claims::assert_ok;
    use serde_json::json;

    #[test]
    fn relaunched_windows_have_unique_labels() {
        let config = WindowConfig::default();
        let first = relaunched_window(&config);
        let second = relaunched_window(&config);

        assert_ne!(first.label, config.label);
        assert_ne!(second.label, config.label);
        assert_ne!(first.label, second.label);
    }

    #[test]
    fn relaunched_window_keeps_its_permissions() {
        let app = assert_ok!(tauri::test::mock_builder().build(crate::context()));
        let config = relaunched_window(&app.config().app.windows[0]);
        let builder = assert_ok!(tauri::WebviewWindowBuilder::from_config(&app, &config));
        let window = assert_ok!(builder.build());

        let command = request("plugin:app|version", json!({}));
        assert_ok!(tauri::test::get_ipc_response(&window, command));
    }
}
