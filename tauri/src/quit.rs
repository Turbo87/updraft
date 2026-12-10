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

/// Runs `shut_down`, then `exit`.
pub async fn run(shut_down: impl Future<Output = ()>, exit: impl FnOnce()) {
    shut_down.await;
    exit();
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::sync::oneshot;

    fn counting_exit(exits: &Arc<AtomicUsize>) -> impl FnOnce() + use<> {
        let exits = exits.clone();
        move || {
            exits.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[tokio::test]
    async fn quit_exits_after_the_shutdown_steps() {
        let exits = Arc::new(AtomicUsize::new(0));
        let (finish, finished) = oneshot::channel();
        let quit = tokio::spawn(run(
            async {
                let _ = finished.await;
            },
            counting_exit(&exits),
        ));
        tokio::task::yield_now().await;
        assert_eq!(exits.load(Ordering::Relaxed), 0);

        assert_ok!(finish.send(()));
        assert_ok!(quit.await);
        assert_eq!(exits.load(Ordering::Relaxed), 1);
    }

    #[tokio::test]
    async fn a_second_quit_exits_while_the_first_quit_shuts_down() {
        let exits = Arc::new(AtomicUsize::new(0));
        let (finish, finished) = oneshot::channel();
        let first = tokio::spawn(run(
            async {
                let _ = finished.await;
            },
            counting_exit(&exits),
        ));
        tokio::task::yield_now().await;

        // The debug recorder has stopped already, so the shutdown steps of a
        // second quit finish at once.
        run(async {}, counting_exit(&exits)).await;
        assert_eq!(exits.load(Ordering::Relaxed), 1);

        assert_ok!(finish.send(()));
        assert_ok!(first.await);
        assert_eq!(exits.load(Ordering::Relaxed), 2);
    }
}
