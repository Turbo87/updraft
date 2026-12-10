use super::DebugRecordingStatus;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug_recording::DebugRecorder;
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
}
