use super::*;
use crate::test_support::wait_until;
use claims::{assert_err, assert_none, assert_ok, assert_ok_eq, assert_some};
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tempfile::TempDir;
use tracing_test::traced_test;

const NAME: &str = "file.bin";

/// Has no public folder, as on desktop.
impl From<&Path> for FileFolders {
    fn from(private: &Path) -> Self {
        Self {
            private: private.to_owned(),
            public: None,
        }
    }
}

/// A phone with an empty private folder and the public folder `files`.
pub(crate) struct PhoneFolders {
    directory: TempDir,
    pub folders: FileFolders,
    pub public: PublicFolder,
    /// The free space of the shared storage in bytes.
    free_space: Arc<AtomicU64>,
    /// The names of the files that lost the access of other apps.
    revoked: Arc<Mutex<Vec<String>>>,
}

struct TestStorage {
    root: PathBuf,
    free_space: Arc<AtomicU64>,
    revoked: Arc<Mutex<Vec<String>>>,
}

impl PublicStorage for TestStorage {
    fn root(&self) -> anyhow::Result<PathBuf> {
        let mounted = self.root.parent().is_some_and(Path::exists);
        anyhow::ensure!(mounted, "not mounted");
        Ok(self.root.clone())
    }

    fn free_space(&self, _folder: &Path) -> io::Result<u64> {
        Ok(self.free_space.load(Ordering::Relaxed))
    }

    fn revoke_access(&self, path: &Path) -> anyhow::Result<()> {
        let name = path.file_name().context("no name")?;
        let name = name.to_string_lossy().into_owned();
        self.revoked.lock().unwrap().push(name);
        Ok(())
    }
}

impl PhoneFolders {
    pub fn new() -> Self {
        let directory = assert_ok!(tempfile::tempdir());
        let private = directory.path().join("private");
        assert_ok!(fs::create_dir(&private));
        assert_ok!(fs::create_dir(directory.path().join("shared")));
        let revoked = Arc::<Mutex<_>>::default();
        let free_space = Arc::new(AtomicU64::new(u64::MAX));
        let storage = TestStorage {
            free_space: free_space.clone(),
            root: directory.path().join("shared/app"),
            revoked: revoked.clone(),
        };
        let public = PublicFolder::new(storage, "files");
        let folders = FileFolders {
            private,
            public: Some(public.clone()),
        };
        Self {
            directory,
            folders,
            public,
            free_space,
            revoked,
        }
    }

    pub fn private_path(&self, name: &str) -> PathBuf {
        self.folders.private.join(name)
    }

    pub fn public_path(&self, name: &str) -> PathBuf {
        self.directory.path().join("shared/app/files").join(name)
    }

    pub fn write_private(&self, name: &str, content: impl AsRef<[u8]>) {
        assert_ok!(fs::write(self.private_path(name), content));
    }

    pub fn write_public(&self, name: &str, content: impl AsRef<[u8]>) {
        assert_ok!(fs::create_dir_all(self.public_path("")));
        assert_ok!(fs::write(self.public_path(name), content));
    }

    pub fn private_names(&self) -> Vec<String> {
        names(&self.folders.private)
    }

    pub fn public_names(&self) -> Vec<String> {
        names(&self.public_path(""))
    }

    pub fn revoked(&self) -> Vec<String> {
        self.revoked.lock().unwrap().clone()
    }

    /// Makes the shared storage unavailable, or available again.
    pub fn set_mounted(&self, mounted: bool) {
        let (shared, away) = (
            self.directory.path().join("shared"),
            self.directory.path().join("away"),
        );
        let (from, to) = if mounted {
            (away, shared)
        } else {
            (shared, away)
        };
        assert_ok!(fs::rename(from, to));
    }

    fn delete(&self, name: &str) -> anyhow::Result<()> {
        let lock = assert_ok!(self.folders.lock(name));
        self.folders.remove(name, lock)
    }

    fn move_file(&self) -> anyhow::Result<()> {
        self.public.move_files(&[self.private_path(NAME)], 0)
    }
}

/// Returns the sorted names of everything in a folder, also of incomplete copies.
fn names(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let names = entries.map(|entry| assert_ok!(entry).file_name().into_string().unwrap());
    let mut names: Vec<_> = names.collect();
    names.sort();
    names
}

pub(crate) fn set_modified(path: &Path, seconds: u64) -> SystemTime {
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_268_800 + seconds);
    let file = File::options().write(true).open(path);
    assert_ok!(file.and_then(|file| file.set_modified(time)));
    time
}

#[test]
fn move_keeps_the_content_and_the_modification_time() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "content");
    let modified = set_modified(&phone.private_path(NAME), 1);

    assert_ok!(phone.move_file());

    assert!(phone.private_names().is_empty());
    assert_eq!(phone.public_names(), [NAME]);
    assert_ok_eq!(fs::read(phone.public_path(NAME)), b"content");
    let metadata = fs::metadata(phone.public_path(NAME));
    assert_ok_eq!(metadata.and_then(|it| it.modified()), modified);
    assert_ok_eq!(fs::read(phone.public_path("../.nomedia")), b"");
}

#[cfg(unix)]
#[test]
#[traced_test]
fn move_continues_without_the_nomedia_file() {
    use std::os::unix::fs::PermissionsExt as _;

    let phone = PhoneFolders::new();
    phone.write_private(NAME, "content");
    // Nothing can create a file in this folder now, but the folder for the moved files already exists.
    assert_ok!(fs::create_dir_all(phone.public_path("")));
    let root = phone.public_path("..");
    let set_mode = |mode| fs::set_permissions(&root, fs::Permissions::from_mode(mode));
    assert_ok!(set_mode(0o555));

    let moved = phone.move_file();

    assert_ok!(set_mode(0o755));
    assert_ok!(moved);
    assert_eq!(phone.public_names(), [NAME]);
    assert!(logs_contain(
        "Could not hide the public folder from media apps"
    ));
}

#[test]
fn move_never_replaces_a_public_file() {
    let phone = PhoneFolders::new();
    // Both contents have the same length.
    phone.write_private(NAME, "private");
    phone.write_public(NAME, "changed");

    let error = assert_err!(phone.move_file());

    assert_eq!(
        error.to_string(),
        "a public file with other content has this name"
    );
    assert_ok_eq!(fs::read(phone.private_path(NAME)), b"private");
    assert_ok_eq!(fs::read(phone.public_path(NAME)), b"changed");
    assert_eq!(phone.public_names(), [NAME]);
}

#[test]
fn folder_with_the_name_of_the_file_is_other_content() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "private");
    assert_ok!(fs::create_dir_all(phone.public_path(NAME)));

    assert_err!(phone.move_file());

    assert_eq!(phone.private_names(), [NAME]);
}

#[test]
fn copy_never_replaces_a_file_that_appears_before_the_rename() {
    let phone = PhoneFolders::new();
    phone.write_public(NAME, "other");
    let copy = assert_ok!(tempfile::NamedTempFile::new_in(phone.public_path("")));

    let renamed = rename_to_free_name(copy.into_temp_path(), &phone.public_path(NAME));

    let error = assert_err!(renamed);
    assert_eq!(error.to_string(), "a public file already has this name");
    assert_eq!(phone.public_names(), [NAME]);
    assert_ok_eq!(fs::read(phone.public_path(NAME)), b"other");
}

#[test]
fn move_finishes_after_a_crash_before_the_deletion() {
    let phone = PhoneFolders::new();
    let content = vec![7; 3 * BUFFER_SIZE + 1];
    phone.write_private(NAME, &content);
    phone.write_public(NAME, &content);
    let modified = set_modified(&phone.public_path(NAME), 1);

    assert_ok!(phone.move_file());

    assert!(phone.private_names().is_empty());
    // The app does not copy the file again.
    let metadata = fs::metadata(phone.public_path(NAME));
    assert_ok_eq!(metadata.and_then(|it| it.modified()), modified);
}

#[test]
fn failed_copy_keeps_all_private_files_of_the_group() {
    let phone = PhoneFolders::new();
    phone.write_private("first", "1");
    phone.write_private(NAME, "2");
    phone.write_public(NAME, "other");

    let group = ["first", NAME].map(|name| phone.private_path(name));
    assert_err!(phone.public.move_files(&group, 0));

    assert_eq!(phone.private_names(), [NAME, "first"]);
    assert_eq!(phone.public_names(), [NAME, "first"]);
}

#[test]
fn unavailable_storage_keeps_the_private_file() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "content");
    phone.set_mounted(false);
    assert_err!(phone.move_file());
    assert_eq!(phone.private_names(), [NAME]);

    phone.set_mounted(true);
    assert_ok!(phone.move_file());
    assert_eq!(phone.public_names(), [NAME]);
}

#[test]
fn move_needs_the_size_of_the_missing_copies_and_the_reserve() {
    let phone = PhoneFolders::new();
    phone.write_private("first", "123");
    phone.write_public("first", "123");
    phone.write_private(NAME, "1234");
    let group = ["first", NAME].map(|name| phone.private_path(name));

    phone.free_space.store(13, Ordering::Relaxed);
    let error = assert_err!(phone.public.move_files(&group, 10));
    let message = "the shared storage has not enough free space";
    assert_eq!(error.to_string(), message);
    assert_eq!(phone.public_names(), ["first"]);

    phone.free_space.store(14, Ordering::Relaxed);
    assert_ok!(phone.public.move_files(&group, 10));
    assert!(phone.private_names().is_empty());

    // All copies exist after a crash, so the move only frees space.
    phone.free_space.store(0, Ordering::Relaxed);
    phone.write_private(NAME, "1234");
    assert_ok!(phone.move_file());
}

#[test]
fn list_that_began_before_a_move_does_not_remove_its_name() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "content");
    let public = &phone.public;
    assert_ok!(public.files());

    std::thread::scope(|scope| {
        // Another thread has read the folder, but it has not stored the names yet.
        let listing = lock(&public.listing);
        let moved = scope.spawn(|| phone.move_file());
        wait_until(|| phone.public_path(NAME).exists());
        std::thread::sleep(Duration::from_millis(50));
        *lock(&public.names) = Some(Vec::new());
        assert_eq!(phone.private_names(), [NAME]);
        drop(listing);
        assert_ok!(moved.join().unwrap());
    });

    assert_eq!(public.known_names(), [NAME]);
}

#[test]
fn only_incomplete_copies_are_removed() {
    let phone = PhoneFolders::new();
    phone.write_public(&format!("{COPY_PREFIX}ab12"), "inc");
    phone.write_public(NAME, "content");

    phone.public.remove_incomplete_copies();

    assert_eq!(phone.public_names(), [NAME]);
    assert!(phone.public.known_names().contains(&NAME.to_owned()));
}

#[test]
fn names_are_known_only_while_the_folder_is_readable() {
    let phone = PhoneFolders::new();
    phone.write_public("other", "");
    assert!(phone.public.known_names().is_empty());

    assert_ok!(phone.public.files());
    phone.write_private(NAME, "content");
    assert_ok!(phone.move_file());
    assert_eq!(phone.public.known_names(), ["other", NAME]);

    phone.set_mounted(false);
    assert_err!(phone.public.files());
    assert!(phone.public.known_names().is_empty());
}

#[test]
fn file_in_both_folders_is_listed_and_read_as_the_private_one() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "private");
    phone.write_public(NAME, "public file");
    phone.write_public("public", "content");
    assert_ok!(fs::create_dir(phone.public_path("folder")));

    let files = assert_ok!(phone.folders.files());
    let files: Vec<_> = files.iter().map(|it| (&*it.name, it.size)).collect();
    assert_eq!(files, [(NAME, 7), ("public", 7)]);
    assert_ok_eq!(phone.folders.read(NAME, 100), b"private");
    assert_ok_eq!(phone.folders.find(NAME), phone.private_path(NAME));
    assert_ok_eq!(phone.folders.read("public", 100), b"content");
    assert_ok_eq!(phone.folders.find("public"), phone.public_path("public"));
    for name in ["folder", "missing"] {
        assert_err!(phone.folders.read(name, 100));
        assert_err!(phone.folders.find(name));
    }
}

#[test]
#[traced_test]
fn private_files_are_readable_without_the_shared_storage() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "private");
    phone.set_mounted(false);

    assert_err!(phone.folders.files());
    let files = assert_ok!(phone.folders.readable_files());
    assert_eq!(files.len(), 1);
    assert_ok_eq!(phone.folders.read(NAME, 100), b"private");
    assert!(logs_contain("Could not list all files"));
}

#[test]
fn size_limit_applies_only_to_public_files() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "1234");
    phone.write_public("public", "1234");

    assert_ok_eq!(phone.folders.read(NAME, 3), b"1234");
    assert_ok_eq!(phone.folders.read("public", 4), b"1234");
    assert_err!(phone.folders.read("public", 3));
}

#[cfg(unix)]
#[test]
fn links_in_the_public_folder_are_no_files() {
    let phone = PhoneFolders::new();
    phone.write_private("secret", "secret");
    phone.write_public("other", "");
    let secret = phone.private_path("secret");
    assert_ok!(std::os::unix::fs::symlink(secret, phone.public_path(NAME)));

    assert_err!(phone.public.read(NAME, 100));
    let files = assert_ok!(phone.public.files());
    let names: Vec<_> = files.iter().map(|file| &*file.name).collect();
    assert_eq!(names, ["other"]);
}

#[test]
fn deletion_removes_both_files_and_the_access_of_other_apps() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "content");
    phone.write_public(NAME, "content");
    phone.write_public("public", "content");
    assert_ok!(phone.public.files());

    assert_ok!(phone.delete(NAME));
    assert!(phone.private_names().is_empty());
    assert_eq!(phone.public_names(), ["public"]);
    assert_eq!(phone.public.known_names(), ["public"]);

    assert_ok!(phone.delete("public"));
    assert!(phone.public_names().is_empty());
    assert_eq!(phone.revoked(), [NAME, "public"]);
    assert_ok!(phone.delete("missing"));
}

#[test]
fn deletion_of_a_public_file_keeps_a_new_private_one() {
    let phone = PhoneFolders::new();
    phone.write_public(NAME, "old");
    let lock = assert_ok!(phone.folders.lock(NAME));
    assert_none!(&lock);

    // The next flight gets the same name before the deletion ends.
    phone.write_private(NAME, "new");
    assert_ok!(phone.folders.remove(NAME, lock));

    assert_eq!(phone.private_names(), [NAME]);
    assert!(phone.public_names().is_empty());
}

#[test]
fn deletion_keeps_a_public_file_with_other_content() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "private");
    phone.write_public(NAME, "changed");

    assert_ok!(phone.delete(NAME));

    assert!(phone.private_names().is_empty());
    assert_eq!(phone.public_names(), [NAME]);
    assert!(phone.revoked().is_empty());
}

#[test]
fn only_one_handle_locks_a_private_file() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "content");
    phone.write_public("public", "content");

    let lock = assert_some!(assert_ok!(phone.folders.lock(NAME)));
    let error = assert_err!(phone.folders.lock(NAME));
    std::assert_matches!(error, TryLockError::WouldBlock);
    drop(lock);
    let shared = assert_some!(assert_ok!(phone.folders.lock_shared(NAME)));
    assert_some!(assert_ok!(phone.folders.lock_shared(NAME)));
    assert_err!(phone.folders.lock(NAME));
    drop(shared);
    assert_some!(assert_ok!(phone.folders.lock(NAME)));
    assert_none!(assert_ok!(phone.folders.lock("public")));
}

#[test]
fn deleted_or_replaced_file_is_not_the_open_one() {
    let phone = PhoneFolders::new();
    phone.write_private(NAME, "old");
    let path = phone.private_path(NAME);
    let file = assert_ok!(File::open(&path));
    assert_ok_eq!(is_file_at(&file, &path), true);

    assert_ok!(fs::remove_file(&path));
    assert_ok_eq!(is_file_at(&file, &path), false);
    phone.write_private(NAME, "new");
    assert_ok_eq!(is_file_at(&file, &path), false);
}
