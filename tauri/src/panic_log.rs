//! Writes panics to the log.

use std::backtrace::Backtrace;
use std::panic::PanicHookInfo;
use tracing::Metadata;

/// Installs a panic hook that logs each panic, also when the app continues after it.
///
/// The previous hook runs first. The default hook writes the panic to the standard error output, so
/// a subscriber for that output must leave out the events of [`is_panic_event()`].
///
/// A panic in a function that Kotlin calls has two entries in the log. The second one, "panic in a
/// function that cannot unwind", comes from Rust before it ends the app.
pub fn install_hook() {
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous_hook(info);
        log_panic(info);
    }));
}

/// Returns whether an event comes from the panic hook.
pub fn is_panic_event(metadata: &Metadata<'_>) -> bool {
    metadata.target() == module_path!()
}

fn log_panic(info: &PanicHookInfo<'_>) {
    let thread = std::thread::current();
    let location = info.location().map(tracing::field::display);
    let reason = info.payload_as_str();
    tracing::error!(
        thread = thread.name(),
        location,
        reason,
        "A thread panicked"
    );

    // The function names can take several 100 ms, so the entry above is written first.
    let backtrace = Backtrace::force_capture();
    tracing::error!("Backtrace of the panic:\n{backtrace}");
}
