use super::{DebugRecorder, DebugRecordingStatus, RecordingFile};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tauri::ipc::Channel;
use tokio::sync::watch;

/// Sends the debug recording status to the subscribed webviews.
pub struct StatusChannels {
    status: watch::Receiver<DebugRecordingStatus>,
    subscribers: Mutex<HashMap<u32, Channel<DebugRecordingStatus>>>,
}

impl StatusChannels {
    /// Sends each change of `status` to the subscribers until the recorder
    /// stops.
    pub fn follow(status: watch::Receiver<DebugRecordingStatus>) -> Arc<Self> {
        let channels = Arc::new(Self {
            status: status.clone(),
            subscribers: Mutex::default(),
        });
        let forwarding = channels.clone();
        let mut status = status;
        tauri::async_runtime::spawn(async move {
            while status.changed().await.is_ok() {
                let current = status.borrow_and_update().clone();
                forwarding
                    .subscribers
                    .lock()
                    .unwrap()
                    .retain(|_, channel| channel.send(current.clone()).is_ok());
            }
        });
        channels
    }

    fn subscribe(&self, channel: Channel<DebugRecordingStatus>) -> tauri::Result<()> {
        // The lock orders the first message before the changes that follow it.
        let mut subscribers = self.subscribers.lock().unwrap();
        channel.send(self.status.borrow().clone())?;
        subscribers.insert(channel.id(), channel);
        Ok(())
    }
}

#[tauri::command]
pub fn subscribe_debug_recording_status(
    channel: Channel<DebugRecordingStatus>,
    state: tauri::State<'_, Arc<StatusChannels>>,
) -> Result<(), &'static str> {
    state
        .subscribe(channel)
        .map_err(|_| "Could not subscribe to the debug recording status")
}

#[tauri::command]
pub fn unsubscribe_debug_recording_status(
    channel_id: u32,
    state: tauri::State<'_, Arc<StatusChannels>>,
) {
    state.subscribers.lock().unwrap().remove(&channel_id);
}

/// Changes the saved microphone preference and applies it to the current recording.
///
/// # Errors
///
/// Fails if Android denies access or the recorder cannot apply the change.
#[tauri::command]
pub async fn set_debug_audio<R: tauri::Runtime>(
    enabled: bool,
    app: tauri::AppHandle<R>,
    recorder: tauri::State<'_, DebugRecorder>,
) -> Result<(), &'static str> {
    #[cfg(target_os = "android")]
    if enabled {
        use tauri_plugin_updraft::UpdraftMobileExt;
        tauri::async_runtime::spawn_blocking(move || app.updraft_mobile().request_microphone())
            .await
            .map_err(|_| "Could not request microphone access")?
            .map_err(|_| "Microphone permission denied")?;
    }
    #[cfg(desktop)]
    drop(app);
    let (done, receiver) = tokio::sync::oneshot::channel();
    let _ = recorder
        .commands
        .send(super::Command::SetAudio(enabled, done));
    receiver
        .await
        .map_err(|_| "Debug recorder unavailable")?
        .map_err(|error| {
            tracing::warn!(%error, "Could not change microphone recording");
            "Could not change microphone recording"
        })
}

#[tauri::command]
pub async fn list_debug_recordings(
    recorder: tauri::State<'_, DebugRecorder>,
) -> Result<Vec<RecordingFile>, &'static str> {
    let directory = recorder.directory().to_owned();
    tauri::async_runtime::spawn_blocking(move || super::list_recordings(&directory))
        .await
        .unwrap_or_else(|error| Err(std::io::Error::other(error)))
        .map_err(|error| {
            tracing::warn!(%error, "Could not list the debug recordings");
            "Could not list the debug recordings"
        })
}

#[tauri::command]
pub async fn delete_debug_recording(
    name: String,
    recorder: tauri::State<'_, DebugRecorder>,
) -> Result<(), &'static str> {
    let directory = recorder.directory().to_owned();
    let file = name.clone();
    tauri::async_runtime::spawn_blocking(move || super::delete_recording(&directory, &file))
        .await
        .unwrap_or_else(|error| Err(std::io::Error::other(error).into()))
        .map_err(|error| {
            tracing::warn!(%error, name, "Could not delete the debug recording");
            "Could not delete the debug recording"
        })
}

/// Shows a closed debug recording in the file manager on desktop, or opens
/// the share sheet for it on Android.
#[tauri::command]
pub async fn share_debug_recording<R: tauri::Runtime>(
    name: String,
    include_audio: Option<bool>,
    app: tauri::AppHandle<R>,
    recorder: tauri::State<'_, DebugRecorder>,
) -> Result<(), &'static str> {
    let directory = recorder.directory().to_owned();
    let file = name.clone();
    tauri::async_runtime::spawn_blocking(move || -> anyhow::Result<()> {
        let paths = super::recording_paths(&directory, &file, include_audio.unwrap_or_default())?;
        #[cfg(desktop)]
        {
            use tauri_plugin_opener::OpenerExt;
            app.opener().reveal_item_in_dir(&paths[0])?;
        }
        #[cfg(mobile)]
        {
            use tauri_plugin_updraft::UpdraftMobileExt;
            let mobile = app.updraft_mobile();
            mobile.share_files(&paths, "application/gzip", "Debug recording")?;
        }
        Ok(())
    })
    .await
    .unwrap_or_else(|error| Err(error.into()))
    .map_err(|error| {
        tracing::warn!(%error, name, "Could not share the debug recording");
        "Could not share the debug recording"
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{capture_channels, invoke};
    use claims::assert_ok;
    use serde_json::{Value, json};
    use std::time::{Duration, Instant};

    fn wait_for_messages(messages: &Mutex<Vec<Value>>, count: usize) -> Vec<Value> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let messages = messages.lock().unwrap();
            if messages.len() >= count || Instant::now() > deadline {
                return messages.clone();
            }
            drop(messages);
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn status_is_sent_through_ipc_until_unsubscribe() {
        let directory = assert_ok!(tempfile::tempdir());
        let recorder = assert_ok!(DebugRecorder::spawn(
            directory.path().to_owned(),
            "Updraft".to_owned()
        ));
        let messages = Arc::new(Mutex::new(Vec::<Value>::new()));
        let received = messages.clone();
        let app = capture_channels(move |body| received.lock().unwrap().push(body))
            .manage(StatusChannels::follow(recorder.status()))
            .invoke_handler(tauri::generate_handler![
                subscribe_debug_recording_status,
                unsubscribe_debug_recording_status
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();

        let body = json!({ "channel": "__CHANNEL__:42" });
        assert_ok!(invoke(&app, "subscribe_debug_recording_status", body));
        recorder.start();
        let started = wait_for_messages(&messages, 2);
        let body = json!({ "channelId": 42 });
        assert_ok!(invoke(&app, "unsubscribe_debug_recording_status", body));
        assert_ok!(recorder.stop().blocking_recv());
        std::thread::sleep(Duration::from_millis(50));

        let name = assert_ok!(std::fs::read_dir(directory.path()))
            .map(|entry| assert_ok!(entry).file_name().into_string().unwrap())
            .next()
            .unwrap();
        assert_eq!(
            started,
            [
                json!({ "activeFile": null, "lastError": null }),
                json!({ "activeFile": name, "lastError": null }),
            ]
        );
        assert_eq!(messages.lock().unwrap().len(), 2);
    }

    #[test]
    #[tracing_test::traced_test]
    fn recordings_are_listed_and_deleted_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        for name in [
            "2026-12-09T14-03-27Z.pcapng.gz",
            "2026-12-10T08-00-00Z.pcapng.gz",
        ] {
            assert_ok!(std::fs::write(directory.path().join(name), b"pcapng"));
        }
        let recorder = assert_ok!(DebugRecorder::spawn(
            directory.path().to_owned(),
            "Updraft".to_owned()
        ));
        let app = tauri::test::mock_builder()
            .manage(recorder)
            .invoke_handler(tauri::generate_handler![
                list_debug_recordings,
                delete_debug_recording
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();

        let name = json!({ "name": "2026-12-09T14-03-27Z.pcapng.gz" });
        assert_ok!(invoke(&app, "delete_debug_recording", name));
        let unknown = json!({ "name": "../state.sqlite" });
        let error = claims::assert_err!(invoke(&app, "delete_debug_recording", unknown));
        let recordings = assert_ok!(invoke(&app, "list_debug_recordings", json!({})));

        assert_eq!(error, "Could not delete the debug recording");
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("Could not delete the debug recording"));
        insta::assert_json_snapshot!(recordings, @r#"
        [
          {
            "name": "2026-12-10T08-00-00Z.pcapng.gz",
            "size": 6,
            "startedAt": 1796889600000
          }
        ]
        "#);
    }

    #[test]
    fn a_recording_that_is_being_written_is_not_shared_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        let recorder = assert_ok!(DebugRecorder::spawn(
            directory.path().to_owned(),
            "Updraft".to_owned()
        ));
        let mut status = recorder.status();
        recorder.start();
        let runtime = assert_ok!(tokio::runtime::Runtime::new());
        let active = runtime.block_on(status.wait_for(|status| status.active_file.is_some()));
        let name = assert_ok!(active).active_file.clone().unwrap();
        let app = tauri::test::mock_builder()
            .manage(recorder.clone())
            .invoke_handler(tauri::generate_handler![share_debug_recording])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();

        let error = claims::assert_err!(invoke(
            &app,
            "share_debug_recording",
            json!({ "name": name })
        ));
        assert_ok!(recorder.stop().blocking_recv());

        assert_eq!(error, "Could not share the debug recording");
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("the debug recording is being written"));
    }
}
