//! Moves the closed debug recordings to the public folder.
//!
//! A thread of its own does this, because the audio of one recording can have almost 1 GB.

use super::{
    RETENTION_LIMIT_BYTES, RecordingFileError, lock_recording, remove_old_recordings, segment_name,
};
use crate::public_folder::{FileFolders, PublicFolder};
use std::io;
use std::sync::mpsc;

#[cfg(test)]
mod tests;

/// The space that must stay free after a move, in bytes. The microphone leaves the same space for the other
/// files of the app.
const RESERVED_SPACE: u64 = 500_000_000;

/// Passes the closed recordings to the thread that moves them.
pub struct RecordingMover {
    names: mpsc::Sender<String>,
}

impl RecordingMover {
    /// Starts the thread, which first removes old recordings and moves the ones of earlier app starts.
    ///
    /// Call this before the recorder creates a file.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    pub fn spawn(folders: FileFolders, public: PublicFolder) -> io::Result<Self> {
        let earlier = folders.private_files().unwrap_or_else(|error| {
            tracing::warn!(%error, "Could not list the debug recordings to move");
            Vec::new()
        });
        let (names, receiver) = mpsc::channel();
        let move_all = move || {
            public.remove_incomplete_copies();
            remove_old_recordings(&folders, RETENTION_LIMIT_BYTES);
            let earlier = earlier.into_iter().map(|file| file.name);
            for name in earlier.chain(receiver) {
                match move_recording(&folders, &public, &name) {
                    // Audio files move with their recording. An open audio file reports the recording
                    // again after its end.
                    Ok(())
                    | Err(RecordingFileError::UnknownFile | RecordingFileError::BeingWritten) => {}
                    Err(error) => {
                        tracing::warn!(
                            ?error,
                            name,
                            "Could not move the debug recording to the public folder"
                        );
                    }
                }
            }
        };
        let span = tracing::Span::current();
        std::thread::Builder::new()
            .name("recording-mover".to_owned())
            .spawn(move || span.in_scope(move_all))?;
        Ok(Self { names })
    }

    /// Moves a closed recording with its audio. The caller must close all its files first.
    pub fn move_closed(&self, name: String) {
        let _ = self.names.send(name);
    }
}

fn move_recording(
    folders: &FileFolders,
    public: &PublicFolder,
    name: &str,
) -> Result<(), RecordingFileError> {
    // `_lock` prevents until the end of this function that the pilot deletes the recording.
    let Some(_lock) = lock_recording(name, |name| folders.lock_shared(name))? else {
        return Ok(());
    };
    let is_segment = |file: &str| segment_name(file).is_some_and(|(parent, _)| parent == name);
    let mut files = folders.private_files()?;
    files.retain(|file| is_segment(&file.name));
    // The public recording is thus complete when it appears in the list.
    let names = files.iter().map(|file| &*file.name).chain([name]);
    let paths: Vec<_> = names.map(|name| folders.private.join(name)).collect();
    public.move_files(&paths, RESERVED_SPACE)?;
    tracing::info!(name, "Debug recording moved to the public folder");
    Ok(())
}
