//! Sends the topics of the driver to the webview.

use crate::driver::DriverHandle;
use crate::modes::ModeId;
use crate::page::Page;
use serde::Serialize;
use std::sync::{Arc, mpsc};
use tauri::ipc::Channel;
use updraft_core::Topic;

/// The only sender of topics to the webview.
///
/// The driver adds the topics to a queue without a size limit, and a thread sends them. A slow
/// webview therefore does not delay the driver.
pub struct TopicRouter {
    queue: mpsc::Sender<Delivery>,
}

/// A message to the webview.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TopicMessage {
    /// The first message to a page or of a mode, and the message after a seek of a replay. It has the
    /// current value of every topic, so that the page can show them all in one update.
    State {
        /// The mode that the topics describe. The page names it in its commands.
        mode: ModeId,
        topics: Vec<Topic>,
    },
    /// A changed topic.
    Topic(Box<Topic>),
}

struct Delivery {
    subscription: Arc<Subscription>,
    message: TopicMessage,
}

struct Subscription {
    page: Page,
    channel: Channel<TopicMessage>,
}

impl TopicRouter {
    /// Starts the thread. It stops after the router and all subscriptions are dropped.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    pub fn start() -> std::io::Result<Self> {
        let (queue, deliveries) = mpsc::channel();
        let thread = std::thread::Builder::new().name("topic-router".to_owned());
        thread.spawn(move || deliveries.into_iter().for_each(Delivery::send))?;
        Ok(Self { queue })
    }

    /// Sends the current state and then each changed topic to a page, until a new page replaces it.
    /// After a seek of a replay, the page gets the complete state again.
    ///
    /// The messages that still wait in the queue at that time are discarded.
    pub fn subscribe(
        &self,
        mode: ModeId,
        driver: &DriverHandle,
        page: Page,
        channel: Channel<TopicMessage>,
    ) {
        let queue = self.queue.clone();
        let subscription = Arc::new(Subscription { page, channel });
        let send = move |message| {
            let subscription = subscription.clone();
            let is_current = subscription.page.is_current();
            let delivery = Delivery {
                subscription,
                message,
            };
            is_current && queue.send(delivery).is_ok()
        };
        let send_state = send.clone();
        let for_mode = move |topic| match mode {
            ModeId::NORMAL => topic,
            _ => overlay_topic(topic),
        };
        driver.subscribe_with_state(
            Box::new(move |topics| {
                let topics = topics.into_iter().map(for_mode).collect();
                send_state(TopicMessage::State { mode, topics });
            }),
            Box::new(move |topic| send(TopicMessage::Topic(Box::new(for_mode(topic.clone()))))),
        );
    }
}

/// Removes the parts of a topic that an overlay must not show.
fn overlay_topic(topic: Topic) -> Topic {
    match topic {
        // The overlay continues its recording and never asks the pilot.
        Topic::FlightBoundaryQuestion(_) => Topic::FlightBoundaryQuestion(None),
        // The overlay has only an internal device. The frontend could otherwise suggest the FLARM
        // ID of the recorded glider for an aircraft of the pilot.
        Topic::ExternalDevices(_) => Topic::ExternalDevices(Vec::new()),
        topic => topic,
    }
}

impl Delivery {
    fn send(self) {
        let Subscription { page, channel } = &*self.subscription;
        if !page.is_current() {
            return;
        }
        if let Err(error) = channel.send(self.message) {
            tracing::debug!(%error, "Could not send a topic to the webview");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::Pages;
    use crate::test_support::spawn_driver;
    use claims::{assert_ok, assert_ok_eq};
    use serde_json::Value;
    use std::sync::mpsc;
    use std::time::Duration;
    use tokio::time::timeout;
    use updraft_core::{AirspaceState, Qnh, SetQnh, SettingsSnapshot};
    use updraft_units::Pressure;

    const PATIENCE: Duration = Duration::from_secs(5);

    /// A webview that waits in each send until the test permits it.
    struct BlockedWebview {
        channel: Channel<TopicMessage>,
        /// The names of the topics for which a send has started, or `state`.
        started: mpsc::Receiver<String>,
        /// Permits all sends when it is dropped.
        block: mpsc::Sender<()>,
    }

    fn blocked_webview() -> BlockedWebview {
        let (sender, started) = mpsc::channel();
        let (block, blocked) = mpsc::channel::<()>();
        let blocked = std::sync::Mutex::new(blocked);
        let channel = Channel::new(move |body| {
            let message: Value = body.deserialize()?;
            let name = message["topic"].as_str().unwrap_or("state");
            let _ = sender.send(name.to_owned());
            let _ = blocked.lock().unwrap().recv();
            Ok(())
        });
        BlockedWebview {
            channel,
            started,
            block,
        }
    }

    async fn set_qnh(driver: &DriverHandle, hectopascals: f64) {
        let qnh = assert_ok!(Qnh::try_from(Pressure::from_hectopascals(hectopascals)));
        let response = timeout(PATIENCE, driver.send(SetQnh { qnh })).await;
        assert_ok!(assert_ok!(response));
    }

    fn driver() -> DriverHandle {
        spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        )
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn blocked_webview_does_not_delay_the_driver() {
        let driver = driver();
        let router = assert_ok!(TopicRouter::start());
        let webview = blocked_webview();
        router.subscribe(
            ModeId::NORMAL,
            &driver,
            Pages::default().start(),
            webview.channel,
        );
        assert_ok_eq!(webview.started.recv_timeout(PATIENCE), "state");

        set_qnh(&driver, 1000.0).await;
        assert_eq!(webview.started.try_iter().count(), 0);

        drop(webview.block);
        let mut topics = std::iter::from_fn(|| webview.started.recv_timeout(PATIENCE).ok());
        assert!(topics.any(|topic| topic == "qnh"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn new_page_discards_the_waiting_topics_of_the_previous_page() {
        let driver = driver();
        let router = assert_ok!(TopicRouter::start());
        let pages = Pages::default();
        let previous = blocked_webview();
        router.subscribe(ModeId::NORMAL, &driver, pages.start(), previous.channel);
        assert_ok_eq!(previous.started.recv_timeout(PATIENCE), "state");

        let current = blocked_webview();
        drop(current.block);
        router.subscribe(ModeId::NORMAL, &driver, pages.start(), current.channel);
        set_qnh(&driver, 1000.0).await;
        drop(previous.block);

        assert_ok_eq!(current.started.recv_timeout(PATIENCE), "state");
        assert_eq!(previous.started.try_iter().count(), 0);
    }
}
