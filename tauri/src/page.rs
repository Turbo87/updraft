//! Detects when a new page has replaced the page that a stream belongs to.
//!
//! This module is a workaround for Tauri 2.13. [`Channel::send`] returns `Ok`
//! even if the page that created the channel no longer exists, so a stream
//! cannot use it to detect that its page is gone. Updraft shows one page at a
//! time. Therefore, a new page means that the previous one is gone.
//!
//! A new page replaces the previous one in these cases, among others:
//!
//! - The pilot reopens the app while the foreground service keeps the process
//!   alive. The new page gets a new webview window.
//! - The pilot changes the system font size. Android recreates the activity, and
//!   the new page uses the same webview window.
//!
//! A change between normal mode and a replay also starts a new page number,
//! although the webview keeps its page. The streams of the previous mode then
//! stop in the same way.
//!
//! Without this workaround, the streams of previous pages never stop. After a
//! font size change, their messages also reach the new page. They can fill the
//! message queue of wry 0.58, which has 8 entries. Only the Android UI thread
//! empties the queue. The same thread also adds a message when Android creates
//! or destroys an activity. If the queue is full at that moment, the app hangs.
//!
//! The workaround becomes unnecessary when [`Channel::send`] fails in both cases.
//! [Tauri issue 16668] covers the second case. To test a Tauri update, remove the
//! workaround and log the result of [`Channel::send`] in [`topic_router`] on
//! Android. In both cases, the result for the previous page must be an error.
//!
//! [`Channel::send`]: tauri::ipc::Channel::send
//! [`topic_router`]: crate::topic_router
//! [Tauri issue 16668]: https://github.com/tauri-apps/tauri/issues/16668

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

/// Numbers the pages that the app has shown. The newest page is the current one.
///
/// A page that changes to another mode counts as a new page.
#[derive(Default)]
pub struct Pages(Arc<AtomicU64>);

impl Pages {
    /// Starts a new page, which replaces the current one.
    pub fn start(&self) -> Page {
        let number = self.0.fetch_add(1, Ordering::Relaxed) + 1;
        let newest = self.0.clone();
        Page { newest, number }
    }

    /// Returns the current page.
    pub fn current(&self) -> Page {
        let newest = self.0.clone();
        let number = newest.load(Ordering::Relaxed);
        Page { newest, number }
    }
}

/// One page that the app has shown.
pub struct Page {
    newest: Arc<AtomicU64>,
    number: u64,
}

impl Page {
    /// Returns `false` after a new page has replaced this one.
    pub fn is_current(&self) -> bool {
        self.newest.load(Ordering::Relaxed) == self.number
    }
}
