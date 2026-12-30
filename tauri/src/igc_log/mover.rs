//! Moves the finished IGC files to the public folder.
//!
//! A thread of its own does this, because the shared storage can be slow. An error never changes the record
//! of the flight.

use super::{newest_log, read_last_log};
use crate::public_folder::{FileFolders, PublicFolder};
use anyhow::Context as _;
use std::collections::BTreeMap;
use std::io;
use std::sync::mpsc;
use updraft_core::{IgcSerialId, IgcSignatureState, UnsignedIgcLog};

#[cfg(test)]
mod tests;

enum Command {
    /// The thread for the signatures has tried to sign the files of earlier app starts.
    Start,
    /// The file with this name has an end, and its signature is settled.
    Settled(String),
    /// The pilot deleted the file with this name.
    Deleted(String),
    /// Reports that all commands before this one are done.
    #[cfg(test)]
    Wait(mpsc::Sender<()>),
}

/// Passes the finished files to the thread that moves them.
#[derive(Clone)]
pub struct LogMover {
    commands: mpsc::Sender<Command>,
}

impl LogMover {
    /// Starts the thread. It moves nothing before [`Self::start()`].
    ///
    /// `earlier` has the names of the private files of earlier app starts. It must not contain the open file.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    pub fn spawn(
        folders: FileFolders,
        public: PublicFolder,
        serial_id: IgcSerialId,
        earlier: Vec<String>,
    ) -> io::Result<Self> {
        let (commands, receiver) = mpsc::channel();
        let worker = Worker {
            folders,
            public,
            serial_id,
            waiting: earlier.into_iter().map(|name| (name, false)).collect(),
            is_started: false,
        };
        let span = tracing::Span::current();
        std::thread::Builder::new()
            .name("igc-mover".to_owned())
            .spawn(move || span.in_scope(|| worker.run(&receiver)))?;
        Ok(Self { commands })
    }

    /// Moves the finished files of earlier app starts.
    ///
    /// Call this after the first attempt to sign them. That attempt reads the keys in the private files, and
    /// a key must never get into a second file.
    pub fn start(&self) {
        let _ = self.commands.send(Command::Start);
    }

    /// Moves a closed file that has its signature, or that can never get one.
    pub fn settle(&self, name: String) {
        let _ = self.commands.send(Command::Settled(name));
    }

    /// Forgets a file that the pilot deleted. A new file can get the same name.
    pub fn forget(&self, name: String) {
        let _ = self.commands.send(Command::Deleted(name));
    }
}

struct Worker {
    folders: FileFolders,
    public: PublicFolder,
    serial_id: IgcSerialId,
    /// The names of the closed files that are perhaps ready to move, and whether their signature is settled.
    /// An unsettled file can still be ready, because its content shows if it needs no signature.
    waiting: BTreeMap<String, bool>,
    is_started: bool,
}

impl Worker {
    fn run(mut self, receiver: &mpsc::Receiver<Command>) {
        // This also reads the flight numbers for the next file.
        self.public.remove_incomplete_copies();
        for command in receiver {
            match command {
                Command::Start => self.is_started = true,
                Command::Settled(name) => drop(self.waiting.insert(name, true)),
                Command::Deleted(name) => drop(self.waiting.remove(&name)),
                #[cfg(test)]
                Command::Wait(done) => {
                    let _ = done.send(());
                    continue;
                }
            }
            if self.is_started && !self.waiting.is_empty() {
                self.move_logs();
            }
        }
    }

    /// Moves the waiting files, the oldest one first.
    ///
    /// When a file without an end cannot move, the newer ones also stay. The next app start would otherwise
    /// find it as the newest private file and continue it.
    fn move_logs(&mut self) {
        let newest = match newest_log(&self.folders.private, &self.serial_id) {
            Ok(newest) => newest.map(|(_, path)| path),
            Err(error) => {
                tracing::warn!(%error, "Could not list the IGC logs to move");
                return;
            }
        };
        let mut logs: Vec<_> = std::mem::take(&mut self.waiting)
            .into_iter()
            .filter_map(|(name, is_settled)| {
                let metadata = std::fs::metadata(self.folders.private.join(&name)).ok()?;
                Some((metadata.modified().ok()?, name, is_settled))
            })
            .collect();
        logs.sort();

        let mut logs = logs.into_iter();
        while let Some((_, name, is_settled)) = logs.next() {
            let is_newest = newest == Some(self.folders.private.join(&name));
            if let Err(error) = self.move_log(&name, is_settled, is_newest) {
                tracing::warn!(name, error = ?error.cause, "Could not move the IGC log to the public folder");
                if !error.has_end {
                    self.waiting.insert(name, is_settled);
                    self.waiting
                        .extend(logs.map(|(_, name, is_settled)| (name, is_settled)));
                    return;
                }
            }
        }
    }

    /// Moves a file if it is finished.
    fn move_log(&mut self, name: &str, is_settled: bool, is_newest: bool) -> Result<(), MoveError> {
        let unknown = |cause| MoveError {
            cause,
            has_end: false,
        };
        // `_lock` prevents until the end of this function that the pilot deletes the file.
        let lock = self.folders.lock_shared(name);
        let lock = lock.context("failed to lock the file").map_err(unknown)?;
        let Some(_lock) = lock else {
            return Ok(());
        };
        let path = self.folders.private.join(name);
        let text = std::fs::read(&path).context("failed to read the file");
        let text = text.map_err(unknown)?;
        // The app creates an empty file before it locks it.
        if text.is_empty() {
            return Ok(());
        }

        let has_end = IgcSignatureState::read(&text) != IgcSignatureState::Open;
        if !has_end && is_newest && can_continue(text.clone()) {
            // It moves when a newer file exists.
            self.waiting.insert(name.to_owned(), is_settled);
            return Ok(());
        }
        // The thread for the signatures settles this file later.
        if !is_settled && UnsignedIgcLog::read(&text).is_some() {
            return Ok(());
        }
        let moved = self.public.move_files(&[path], 0);
        moved.map_err(|cause| MoveError { cause, has_end })?;
        tracing::info!(name, "IGC log moved to the public folder");
        Ok(())
    }
}

struct MoveError {
    cause: anyhow::Error,
    /// Whether the file has an end. It is `false` when the file is not readable.
    has_end: bool,
}

/// Whether the next app start continues a file without an end.
fn can_continue(text: Vec<u8>) -> bool {
    read_last_log(text).is_ok_and(|(log, _)| log.is_some_and(|log| log.is_open()))
}
