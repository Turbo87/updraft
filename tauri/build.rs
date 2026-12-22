use std::path::Path;
use std::process::Command;

fn main() {
    pass_commit();
    tauri_build::build()
}

/// Passes the commit to the app as `UPDRAFT_COMMIT`. A build without a Git repository has none.
fn pass_commit() {
    let Some(commit) = git(&["rev-parse", "--short=8", "HEAD"]) else {
        return;
    };
    println!("cargo:rustc-env=UPDRAFT_COMMIT={commit}");
    // Git adds a line to this file with each commit and checkout. Cargo would run the build script
    // each time if the file did not exist.
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"])
        && Path::new(&log).exists()
    {
        println!("cargo:rerun-if-changed={log}");
    }
}

/// Returns the output of a Git command, or `None` when it fails.
fn git(arguments: &[&str]) -> Option<String> {
    let output = Command::new("git").args(arguments).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (output.status.success() && !text.is_empty()).then_some(text)
}
