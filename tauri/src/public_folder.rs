//! Moves finished files to the folder that other apps, the user, and a computer can read and change.
//!
//! Only Android has a **public folder**. On desktop, the files of the app are already in a normal folder.
//! The app never appends to a public file, and it does not trust the content of one.

use anyhow::Context as _;
use std::collections::HashSet;
use std::fs::{File, TryLockError};
use std::io::{self, BufRead as _, BufReader, ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;
use tauri::AppHandle;
use tempfile::TempPath;

#[cfg(target_os = "android")]
use tauri_plugin_updraft::with_public_folder_lock;

#[cfg(target_os = "android")]
mod phone;
#[cfg(test)]
pub(crate) mod tests;

/// Keeps the audio files out of music players.
const NO_MEDIA_FILE: &str = ".nomedia";

/// The start of the name of a copy that is not complete.
const COPY_PREFIX: &str = ".updraft-copy-";

/// The size of each buffer that compares two files, in bytes.
const BUFFER_SIZE: usize = 64 * 1024;

/// The access to the public folder of the phone. Tests replace it with a temporary folder.
pub trait PublicStorage: Send + Sync {
    /// Returns the folder of the app on the shared storage.
    ///
    /// # Errors
    ///
    /// Returns an error when the shared storage is not available.
    fn root(&self) -> anyhow::Result<PathBuf>;

    /// Returns the free space of the shared storage in bytes.
    ///
    /// # Errors
    ///
    /// Returns an error when the shared storage does not answer.
    fn free_space(&self, folder: &Path) -> io::Result<u64>;

    /// Ends the access that other apps have to a file through a share or the file picker.
    ///
    /// # Errors
    ///
    /// Returns an error when Android does not answer.
    fn revoke_access(&self, path: &Path) -> anyhow::Result<()>;
}

/// One folder in the public folder of the app. All its functions except [`Self::known_names()`] can wait
/// for the shared storage.
#[derive(Clone)]
pub struct PublicFolder {
    storage: Arc<dyn PublicStorage>,
    name: &'static str,
    names: Arc<Mutex<Option<Vec<String>>>>,
    /// Orders the changes of `names`, so that a slow list does not remove a name that a move added in the
    /// meantime.
    listing: Arc<Mutex<()>>,
}

impl PublicFolder {
    #[cfg(any(target_os = "android", test))]
    pub fn new(storage: impl PublicStorage + 'static, name: &'static str) -> Self {
        Self {
            storage: Arc::new(storage),
            name,
            names: Arc::default(),
            listing: Arc::default(),
        }
    }

    fn root(&self) -> anyhow::Result<PathBuf> {
        let root = self.storage.root();
        root.context("the public folder is not available")
    }

    fn path(&self) -> anyhow::Result<PathBuf> {
        Ok(self.root()?.join(self.name))
    }

    /// Returns the names that [`Self::files()`] found last. This never waits for the shared storage.
    ///
    /// The list is empty when the folder was not readable, or when nothing has read it yet.
    pub fn known_names(&self) -> Vec<String> {
        lock(&self.names).clone().unwrap_or_default()
    }

    /// Lists the regular files. A missing folder has no files.
    ///
    /// # Errors
    ///
    /// Returns an error when the shared storage is not available or not readable.
    pub fn files(&self) -> anyhow::Result<Vec<StoredFile>> {
        let _listing = lock(&self.listing);
        let files = self.path().and_then(|path| {
            let files = regular_files(&path, |path| std::fs::symlink_metadata(path));
            files.context("failed to list the public folder")
        });
        let names = files.as_ref().ok();
        *lock(&self.names) = names.map(|files| files.iter().map(|it| it.name.clone()).collect());
        files
    }

    /// Reads a complete file.
    ///
    /// # Errors
    ///
    /// Returns an error when the file is missing or not readable, when it is not a regular file, or when it
    /// has more than `limit` bytes.
    pub fn read(&self, name: &str, limit: u64) -> anyhow::Result<Vec<u8>> {
        let file = open_regular(&self.path()?.join(name))?;
        let mut content = Vec::new();
        if file.metadata()?.len() <= limit {
            // Another app can append to the file at the same time.
            file.take(limit + 1).read_to_end(&mut content)?;
            if content.len() as u64 <= limit {
                return Ok(content);
            }
        }
        anyhow::bail!("the public file has more than {limit} bytes")
    }

    /// Whether a regular file with this name has the same content as `private`.
    fn has_copy(&self, name: &str, private: &File) -> anyhow::Result<bool> {
        let path = self.path()?.join(name);
        Ok(is_regular(&path)? && has_same_content(private, &open_regular(&path)?)?)
    }

    /// Deletes a file and ends the access of other apps to it. A missing file is no error.
    ///
    /// # Errors
    ///
    /// Returns an error when the file is still there.
    fn remove(&self, name: &str) -> anyhow::Result<()> {
        let path = self.path()?.join(name);
        // A later file can get the same name.
        if let Err(error) = self.storage.revoke_access(&path) {
            tracing::warn!(name, ?error, "Could not revoke the access to a public file");
        }
        ignore_missing(std::fs::remove_file(&path)).context("failed to delete the public file")?;
        if let Err(error) = self.files() {
            tracing::warn!(?error, "Could not list the public folder after a deletion");
        }
        Ok(())
    }

    /// Deletes the copies that a crash left. Call this before the first move.
    pub fn remove_incomplete_copies(&self) {
        let remove = || -> anyhow::Result<()> {
            let path = self.path()?;
            for file in self.files()? {
                if file.name.starts_with(COPY_PREFIX) {
                    std::fs::remove_file(path.join(file.name))?;
                }
            }
            Ok(())
        };
        if let Err(error) = remove() {
            tracing::warn!(?error, "Could not remove the incomplete public files");
        }
    }

    /// Moves private files, and never replaces a public one. The caller must hold their
    /// [shared lock](FileFolders::lock_shared()).
    ///
    /// This copies the files in the given order. It deletes the private ones in the same order when all
    /// copies are safe on the disk. The files thus need their size again as free space. `reserved_space` is
    /// the number of bytes that must stay free.
    ///
    /// # Errors
    ///
    /// Returns an error when the public folder is not available or not writable, when the free space is not
    /// sufficient, when a file cannot be copied or synced, or when a public file with other content has its
    /// name. All private files then stay. An error during their deletion can leave a part of them.
    pub fn move_files(&self, files: &[PathBuf], reserved_space: u64) -> anyhow::Result<()> {
        let root = self.root()?;
        let folder = root.join(self.name);
        std::fs::create_dir_all(&folder).context("failed to create the public folder")?;
        if let Err(error) = create_empty_file(&root.join(NO_MEDIA_FILE)) {
            tracing::warn!(%error, "Could not hide the public folder from media apps");
        }
        self.check_free_space(files, &folder, reserved_space)?;
        for file in files {
            self.copy(file, &folder)?;
        }
        sync_directory(&folder).context("failed to sync the public folder")?;
        // The number of the next flight needs the names before the private files are gone.
        self.add_known_names(files)?;
        for file in files {
            std::fs::remove_file(file).context("failed to delete the private file")?;
        }
        Ok(())
    }

    /// Checks the space for the missing copies, because a full disk would also stop the record of a flight.
    fn check_free_space(
        &self,
        files: &[PathBuf],
        folder: &Path,
        reserved: u64,
    ) -> anyhow::Result<()> {
        let mut missing = 0;
        for file in files {
            let name = file.file_name().context("the path has no file name")?;
            if !exists(&folder.join(name))? {
                missing += std::fs::metadata(file)?.len();
            }
        }
        // Without a missing copy, the move only deletes files.
        let is_sufficient = missing == 0 || self.storage.free_space(folder)? >= missing + reserved;
        anyhow::ensure!(
            is_sufficient,
            "the shared storage has not enough free space"
        );
        Ok(())
    }

    fn add_known_names(&self, files: &[PathBuf]) -> anyhow::Result<()> {
        {
            let _listing = lock(&self.listing);
            if let Some(names) = &mut *lock(&self.names) {
                let added = files.iter().filter_map(|file| file.file_name()?.to_str());
                names.extend(added.map(str::to_owned));
                return Ok(());
            }
        }
        self.files().map(drop)
    }

    fn copy(&self, private: &Path, folder: &Path) -> anyhow::Result<()> {
        let name = private.file_name().context("the path has no file name")?;
        let name = name.to_str().context("the file name is not valid")?;
        let public = folder.join(name);
        let private = File::open(private).context("failed to open the private file")?;
        if exists(&public)? {
            let is_copy = self.has_copy(name, &private)?;
            anyhow::ensure!(is_copy, "a public file with other content has this name");
            let synced = File::open(&public).and_then(|file| file.sync_all());
            return synced.context("failed to sync the public file");
        }

        // An early return deletes the copy.
        let mut copy = tempfile::Builder::new();
        let copy = copy.prefix(COPY_PREFIX).tempfile_in(folder);
        let mut copy = copy.context("failed to create the public file")?;
        io::copy(&mut &private, &mut copy).context("failed to copy the file")?;
        let file = copy.as_file();
        let modified = private.metadata()?.modified()?;
        file.set_modified(modified)
            .context("failed to keep the modification time")?;
        file.sync_all().context("failed to sync the public file")?;
        rename_to_free_name(copy.into_temp_path(), &public)
            .context("failed to rename the public file")
    }
}

/// Returns the folder with this name in the public folder of the app. Desktop has none.
pub fn of_app<R: tauri::Runtime>(app: &AppHandle<R>, name: &'static str) -> Option<PublicFolder> {
    #[cfg(target_os = "android")]
    {
        let storage = phone::PhoneStorage::new(app.clone());
        Some(PublicFolder::new(storage, name))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, name);
        None
    }
}

/// The folders that contain the finished files of one kind.
#[derive(Clone)]
pub struct FileFolders {
    /// Also contains the files that the app still changes.
    pub private: PathBuf,
    /// Only Android has it.
    pub public: Option<PublicFolder>,
}

/// A regular file in one of the folders.
#[derive(Debug)]
pub struct StoredFile {
    pub name: String,
    /// The size in bytes.
    pub size: u64,
    pub modified: SystemTime,
}

impl FileFolders {
    /// Lists the files of both folders. A file that is in both appears once, as the private one.
    ///
    /// # Errors
    ///
    /// Returns an error when one of the folders is not readable.
    pub fn files(&self) -> anyhow::Result<Vec<StoredFile>> {
        // A move creates the public file before it deletes the private one, so this order misses no file.
        let mut files = self.private_files()?;
        if let Some(public) = &self.public {
            let names: HashSet<_> = files.iter().map(|file| file.name.clone()).collect();
            let public = public.files()?.into_iter();
            files.extend(public.filter(|file| !names.contains(&file.name)));
        }
        Ok(files)
    }

    /// Lists the files like [`Self::files()`], but only the private ones when the public folder is not
    /// readable.
    ///
    /// # Errors
    ///
    /// Returns an error when the private folder is not readable.
    pub fn readable_files(&self) -> io::Result<Vec<StoredFile>> {
        self.files().or_else(|error| {
            tracing::warn!(?error, "Could not list all files");
            self.private_files()
        })
    }

    /// Lists the private files. A missing folder has no files.
    ///
    /// # Errors
    ///
    /// Returns an error when the folder is not readable.
    pub fn private_files(&self) -> io::Result<Vec<StoredFile>> {
        regular_files(&self.private, |path| std::fs::metadata(path))
    }

    /// Returns the path of the private file, or of the public one when there is no private one.
    ///
    /// # Errors
    ///
    /// Returns an error when no folder has a regular file with this name.
    pub fn find(&self, name: &str) -> anyhow::Result<PathBuf> {
        let private = self.private.join(name);
        if private.is_file() {
            return Ok(private);
        }
        let public = self.public.as_ref().context("the file does not exist")?;
        let public = public.path()?.join(name);
        anyhow::ensure!(is_regular(&public)?, "the file does not exist");
        Ok(public)
    }

    /// Reads the private file, or the public one when there is no private one.
    ///
    /// # Errors
    ///
    /// Returns an error when no folder has a readable file with this name, or when the public one has more
    /// than `public_limit` bytes.
    pub fn read(&self, name: &str, public_limit: u64) -> anyhow::Result<Vec<u8>> {
        match (std::fs::read(self.private.join(name)), &self.public) {
            (Err(error), Some(public)) if error.kind() == ErrorKind::NotFound => {
                public.read(name, public_limit)
            }
            (content, _) => Ok(content?),
        }
    }

    /// Locks the private file, so that nothing else reads, moves, signs, or deletes it. Returns `None` when
    /// there is no private file.
    ///
    /// Public files need no lock, because the app never writes to them. Their file system has none.
    ///
    /// # Errors
    ///
    /// Returns [`TryLockError::WouldBlock`] when another file handle has the lock, and otherwise the error of
    /// the file system.
    pub fn lock(&self, name: &str) -> Result<Option<File>, TryLockError> {
        self.lock_with(name, File::try_lock)
    }

    /// Locks the private file like [`Self::lock()`], but others can have the same lock. A move and a replay
    /// can thus read the file at the same time.
    ///
    /// # Errors
    ///
    /// Returns the errors of [`Self::lock()`]. [`TryLockError::WouldBlock`] means that another file handle has
    /// the exclusive lock.
    pub fn lock_shared(&self, name: &str) -> Result<Option<File>, TryLockError> {
        self.lock_with(name, File::try_lock_shared)
    }

    fn lock_with(
        &self,
        name: &str,
        try_lock: fn(&File) -> Result<(), TryLockError>,
    ) -> Result<Option<File>, TryLockError> {
        let path = self.private.join(name);
        loop {
            let file = match File::open(&path) {
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
                file => file.map_err(TryLockError::Error)?,
            };
            try_lock(&file)?;
            // The file can be gone, or another one can have its name, since the call of `open()`.
            match is_file_at(&file, &path) {
                Ok(true) => return Ok(Some(file)),
                Ok(false) => {}
                Err(error) => return Err(TryLockError::Error(error)),
            }
        }
    }

    /// Deletes the private file, and the public one when it has the same content or when there is no private
    /// one. A missing file is no error.
    ///
    /// `private` is the result of [`Self::lock()`]. With `None`, a private file stays, because it is new. The
    /// next flight can get the name while this deletes the public file.
    ///
    /// # Errors
    ///
    /// Returns an error when one of these files is still there, or when the public folder is not available.
    pub fn remove(&self, name: &str, private: Option<File>) -> anyhow::Result<()> {
        if let Some(public) = &self.public {
            let is_same = match &private {
                Some(private) => public.has_copy(name, private)?,
                None => true,
            };
            if is_same {
                public.remove(name)?;
            }
        }
        if private.is_some() {
            ignore_missing(std::fs::remove_file(self.private.join(name)))?;
        }
        Ok(())
    }
}

/// Lists the regular files of a folder. `metadata` decides if a symbolic link counts as its target.
///
/// A missing folder has no files. A file that disappears in the meantime is not in the list.
fn regular_files(
    folder: &Path,
    metadata: impl Fn(&Path) -> io::Result<std::fs::Metadata>,
) -> io::Result<Vec<StoredFile>> {
    let entries = match std::fs::read_dir(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if let Ok(metadata) = metadata(&entry.path())
            && metadata.is_file()
        {
            files.push(StoredFile {
                name,
                size: metadata.len(),
                modified: metadata.modified()?,
            });
        }
    }
    Ok(files)
}

/// Whether a path is a regular file and not a symbolic link. A missing file is none.
fn is_regular(path: &Path) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        metadata => Ok(metadata?.is_file()),
    }
}

/// Opens a public file for reading.
fn open_regular(path: &Path) -> io::Result<File> {
    // `open()` can wait forever for a pipe, so the check comes first.
    if !std::fs::symlink_metadata(path)?.is_file() {
        let message = "the public file is not a regular file";
        return Err(io::Error::new(ErrorKind::InvalidInput, message));
    }
    File::open(path)
}

/// Whether anything has this path, also a broken symbolic link.
fn exists(path: &Path) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        metadata => metadata.map(|_| true),
    }
}

/// Whether the path still leads to this open file.
fn is_file_at(file: &File, path: &Path) -> io::Result<bool> {
    let file = same_file::Handle::from_file(file.try_clone()?)?;
    match same_file::Handle::from_path(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        other => Ok(file == other?),
    }
}

/// Compares two files from their start without loading them completely.
fn has_same_content(left: &File, right: &File) -> io::Result<bool> {
    if left.metadata()?.len() != right.metadata()?.len() {
        return Ok(false);
    }
    let mut left = BufReader::with_capacity(BUFFER_SIZE, left);
    let mut right = BufReader::with_capacity(BUFFER_SIZE, right);
    loop {
        let (left_part, right_part) = (left.fill_buf()?, right.fill_buf()?);
        let length = left_part.len().min(right_part.len());
        if left_part[..length] != right_part[..length] {
            return Ok(false);
        }
        if length == 0 {
            return Ok(left_part.len() == right_part.len());
        }
        left.consume(length);
        right.consume(length);
    }
}

/// Renames a copy when nothing has the name yet.
///
/// Before Android 16, the shared storage has no rename that refuses to replace a file. An app with direct
/// access to the folder can thus still create a file between the check and the rename.
fn rename_to_free_name(copy: TempPath, path: &Path) -> anyhow::Result<()> {
    with_public_folder_lock(|| {
        anyhow::ensure!(!exists(path)?, "a public file already has this name");
        Ok(copy.persist(path)?)
    })?
}

/// Without a phone, no file picker changes the folder at the same time.
#[cfg(not(target_os = "android"))]
fn with_public_folder_lock<T>(change: impl FnOnce() -> T) -> anyhow::Result<T> {
    Ok(change())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn create_empty_file(path: &Path) -> io::Result<()> {
    match File::create_new(path) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        file => file.map(drop),
    }
}

/// Accepts a missing file as a success.
pub fn ignore_missing(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// Forces the names in a folder to the disk.
///
/// # Errors
///
/// Returns an error when the folder is missing, or when the file system cannot do this.
pub fn sync_directory(folder: &Path) -> io::Result<()> {
    File::open(folder)?.sync_all()
}
