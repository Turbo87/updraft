//! Ends the app.

use crate::debug_recording::DebugRecorder;
use crate::igc_log::{self, IgcLogWriter};
use crate::modes::Modes;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::Manager as _;
use tauri_plugin_updraft::UpdraftMobileExt as _;

/// Runs the steps that must finish before the app exits.
///
/// Each quit path calls this function, so a new step applies to all of them.
pub async fn shut_down<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    if let Some(igc_log) = app.try_state::<IgcLogWriter>() {
        if let Some(modes) = app.try_state::<Arc<Modes>>() {
            igc_log::end_after_landing(modes.normal()).await;
        }
        igc_log.flush_before_exit().await;
    }
    if let Some(recorder) = app.try_state::<DebugRecorder>() {
        let recorder = recorder.inner().clone();
        recorder.stop_before_exit().await;
    }
}

/// Ends the app after the shutdown steps.
///
/// On Android, the platform ends the process and Rust gets no exit event.
pub async fn end_app<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    let quit = app.state::<Quit>();
    quit.run(shut_down(app), || {
        if let Err(error) = app.updraft_mobile().quit() {
            tracing::error!(%error, "Could not quit");
        }
    })
    .await;
}

/// Ends the app once, after the shutdown steps.
#[derive(Default)]
pub struct Quit {
    started: AtomicBool,
}

impl Quit {
    /// Runs `shut_down`, then `exit`.
    ///
    /// Only the first call runs. A later call returns at once and does
    /// nothing. Its shutdown steps can finish before the steps of the first
    /// call, for example because the debug recorder has already stopped. Its
    /// exit would then cut the first call short.
    pub async fn run(&self, shut_down: impl Future<Output = ()>, exit: impl FnOnce()) {
        if self.started.swap(true, Ordering::Relaxed) {
            tracing::debug!("Ignored a quit request because a quit is in progress");
            return;
        }
        shut_down.await;
        exit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use std::sync::atomic::AtomicUsize;
    use tokio::sync::oneshot;
    use tracing_test::traced_test;

    fn counting_exit(exits: &Arc<AtomicUsize>) -> impl FnOnce() + use<> {
        let exits = exits.clone();
        move || {
            exits.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[tokio::test]
    async fn quit_exits_after_the_shutdown_steps() {
        let quit = Arc::new(Quit::default());
        let exits = Arc::new(AtomicUsize::new(0));
        let (finish, finished) = oneshot::channel();
        let first = tokio::spawn({
            let quit = quit.clone();
            let exit = counting_exit(&exits);
            async move {
                quit.run(
                    async {
                        let _ = finished.await;
                    },
                    exit,
                )
                .await;
            }
        });
        tokio::task::yield_now().await;
        assert_eq!(exits.load(Ordering::Relaxed), 0);

        assert_ok!(finish.send(()));
        assert_ok!(first.await);
        assert_eq!(exits.load(Ordering::Relaxed), 1);
    }

    #[tokio::test]
    #[traced_test]
    async fn a_second_quit_waits_for_the_first_quit() {
        let quit = Arc::new(Quit::default());
        let exits = Arc::new(AtomicUsize::new(0));
        let (finish, finished) = oneshot::channel();
        let first = tokio::spawn({
            let quit = quit.clone();
            let exit = counting_exit(&exits);
            async move {
                quit.run(
                    async {
                        let _ = finished.await;
                    },
                    exit,
                )
                .await;
            }
        });
        tokio::task::yield_now().await;

        // The debug recorder has stopped already, so the shutdown steps of a
        // second quit finish at once.
        quit.run(async {}, counting_exit(&exits)).await;
        assert_eq!(exits.load(Ordering::Relaxed), 0);
        assert!(logs_contain(
            "Ignored a quit request because a quit is in progress"
        ));

        assert_ok!(finish.send(()));
        assert_ok!(first.await);
        assert_eq!(exits.load(Ordering::Relaxed), 1);
    }
}
