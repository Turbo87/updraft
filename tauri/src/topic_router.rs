//! Sends the topics of the driver to the webview.

use crate::driver::DriverHandle;
use crate::page::Page;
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

struct Delivery {
    subscription: Arc<Subscription>,
    topic: Topic,
}

struct Subscription {
    page: Page,
    channel: Channel<Topic>,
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

    /// Sends every topic to a page, starting with the current values, until a new page replaces it.
    ///
    /// The topics that still wait in the queue at that time are discarded.
    pub fn subscribe(&self, driver: &DriverHandle, page: Page, channel: Channel<Topic>) {
        let queue = self.queue.clone();
        let subscription = Arc::new(Subscription { page, channel });
        driver.subscribe(Box::new(move |topic| {
            if !subscription.page.is_current() {
                return false;
            }
            let delivery = Delivery {
                subscription: subscription.clone(),
                topic: topic.clone(),
            };
            queue.send(delivery).is_ok()
        }));
    }
}

impl Delivery {
    fn send(self) {
        let Subscription { page, channel } = &*self.subscription;
        if !page.is_current() {
            return;
        }
        if let Err(error) = channel.send(self.topic) {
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
        channel: Channel<Topic>,
        /// The names of the topics for which a send has started.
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
            let _ = sender.send(message["topic"].as_str().unwrap().to_owned());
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
        router.subscribe(&driver, Pages::default().start(), webview.channel);
        assert_ok_eq!(webview.started.recv_timeout(PATIENCE), "instruments");

        set_qnh(&driver, 1000.0).await;
        assert_eq!(webview.started.try_iter().count(), 0);

        drop(webview.block);
        let mut topics = std::iter::from_fn(|| webview.started.recv_timeout(PATIENCE).ok());
        let qnh_topics = topics.by_ref().filter(|topic| topic == "qnh").take(2);
        assert_eq!(qnh_topics.count(), 2);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn new_page_discards_the_waiting_topics_of_the_previous_page() {
        let driver = driver();
        let router = assert_ok!(TopicRouter::start());
        let pages = Pages::default();
        let previous = blocked_webview();
        router.subscribe(&driver, pages.start(), previous.channel);
        assert_ok_eq!(previous.started.recv_timeout(PATIENCE), "instruments");

        let current = blocked_webview();
        drop(current.block);
        router.subscribe(&driver, pages.start(), current.channel);
        set_qnh(&driver, 1000.0).await;
        drop(previous.block);

        assert_ok_eq!(current.started.recv_timeout(PATIENCE), "instruments");
        assert_eq!(previous.started.try_iter().count(), 0);
    }
}
