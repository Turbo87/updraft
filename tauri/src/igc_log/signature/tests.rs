use super::super::tests::{FIRST, SECOND, flight, wait_until};
use super::super::{IgcLogWriter, SYNC_INTERVAL};
use super::*;
use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};
use std::collections::HashMap;
use tempfile::TempDir;
use tracing_test::traced_test;
use updraft_igc_signature::testing::{self, TestSigningKey};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const VERSION: &str = "1.2.3";

/// A phone whose keys stay after a restart of the app.
#[derive(Clone, Default)]
struct Phone(Arc<Mutex<PhoneState>>);

struct PhoneState {
    keys: HashMap<String, TestSigningKey>,
    /// The number of keys that the phone has created.
    created: u8,
    /// How long new certificates are valid.
    validity: Duration,
    is_revoked: bool,
    /// Whether each request fails.
    is_broken: bool,
    /// The next creation waits until this channel closes.
    pause: Option<mpsc::Receiver<()>>,
}

impl Default for PhoneState {
    fn default() -> Self {
        Self {
            keys: HashMap::new(),
            created: 0,
            validity: 14 * DAY,
            is_revoked: false,
            is_broken: false,
            pause: None,
        }
    }
}

impl Phone {
    fn state(&self) -> anyhow::Result<MutexGuard<'_, PhoneState>> {
        let state = self.0.lock().unwrap();
        anyhow::ensure!(!state.is_broken, "the keystore does not answer");
        Ok(state)
    }

    fn change(&self, change: impl FnOnce(&mut PhoneState)) {
        change(&mut self.0.lock().unwrap());
    }

    fn created(&self) -> u8 {
        self.0.lock().unwrap().created
    }

    /// Returns the IDs of all keys on the phone.
    fn keys(&self) -> Vec<String> {
        self.0.lock().unwrap().keys.keys().cloned().collect()
    }

    /// Starts the thread of an app with this version.
    fn start(&self, directory: &TempDir, app_version: &str) -> Signer {
        let signing = Signing {
            keystore: Box::new(self.clone()),
            check_key: testing::verify_key,
        };
        let directory = directory.path().to_owned();
        assert_ok!(Signer::spawn(signing, directory, app_version.to_owned()))
    }
}

impl Keystore for Phone {
    fn create(&self, id: &IgcKeyId) -> anyhow::Result<()> {
        let pause = self.state()?.pause.take();
        if let Some(pause) = pause {
            let _ = pause.recv();
        }
        let mut state = self.state()?;
        state.created += 1;
        let key = TestSigningKey::new(state.created, UtcDateTime::now() + state.validity);
        let key = if state.is_revoked { key.revoked() } else { key };
        state.keys.insert(id.as_str().to_owned(), key);
        Ok(())
    }

    fn certificates(&self, id: &IgcKeyId) -> anyhow::Result<Option<Vec<Vec<u8>>>> {
        let state = self.state()?;
        Ok(state
            .keys
            .get(id.as_str())
            .map(TestSigningKey::certificates))
    }

    fn delete(&self, id: &IgcKeyId) -> anyhow::Result<()> {
        self.state()?.keys.remove(id.as_str());
        Ok(())
    }
}

impl Signer {
    fn waiting_id(&self) -> Option<String> {
        let waiting = lock(&self.waiting);
        waiting.as_ref().map(|key| key.id.as_str().to_owned())
    }

    /// Waits until a key other than `old` waits, and returns its ID.
    fn next_id(&self, old: Option<&str>) -> String {
        wait_until(|| self.waiting_id().is_some_and(|id| Some(&*id) != old));
        assert_some!(self.waiting_id())
    }

    /// Stops the thread after all commands.
    fn stop(self) {
        let Self { waiting, commands } = self;
        drop(commands);
        wait_until(|| Arc::strong_count(&waiting) == 1);
    }
}

fn stored_id(directory: &TempDir) -> Option<String> {
    let stored = std::fs::read_to_string(directory.path().join(WAITING_KEY_FILE)).ok()?;
    stored.lines().next().map(str::to_owned)
}

/// Stores a complete flight, and returns the ID of the key in the file with this name.
fn fly(directory: &TempDir, signer: &Signer, name: &str) -> Option<String> {
    let path = directory.path();
    let signer = Some(signer.clone());
    let writer = IgcLogWriter::spawn(path.to_owned(), None, signer, SYNC_INTERVAL);
    let writer = assert_ok!(writer);
    for write in flight() {
        writer.write(write);
    }
    wait_until(|| std::fs::read(path.join(name)).is_ok_and(|text| text.ends_with(b"PAUSE\r\n")));
    let id = assert_ok!(key_id(&path.join(name)));
    id.map(|id| id.as_str().to_owned())
}

#[test]
fn each_file_gets_a_key_of_its_own() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let first = signer.next_id(None);
    assert_some_eq!(stored_id(&directory), first.clone());

    assert_some_eq!(fly(&directory, &signer, FIRST), first.clone());
    let second = signer.next_id(Some(&first));
    assert_some_eq!(fly(&directory, &signer, SECOND), second);
    // The files need their keys for the signatures.
    let third = signer.next_id(Some(&second));
    let keys = phone.keys();
    assert!([first, second, third].iter().all(|id| keys.contains(id)));
}

#[test]
fn key_waits_until_the_file_exists() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);

    assert_err!(signer.create_file(|_| Err::<Option<()>, _>(ErrorKind::StorageFull.into())));
    assert_none!(assert_ok!(signer.create_file(|_| Ok(None::<()>))));
    assert_some_eq!(signer.waiting_id(), id);
}

#[test]
fn waiting_key_stays_after_a_restart() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    signer.stop();

    let signer = phone.start(&directory, VERSION);
    assert_eq!(signer.next_id(None), id);
    signer.stop();
    assert_eq!(phone.created(), 1);
}

#[test]
fn key_of_a_file_never_waits_again() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let used = signer.next_id(None);
    let stored = assert_ok!(std::fs::read(directory.path().join(WAITING_KEY_FILE)));

    // The phone cannot create the next key, and the pilot deletes the file.
    phone.change(|phone| phone.is_revoked = true);
    assert_some_eq!(fly(&directory, &signer, FIRST), used.clone());
    wait_until(|| phone.created() == 2);
    signer.stop();
    let path = directory.path().join(FIRST);
    let file = assert_ok!(std::fs::read(&path));
    assert_ok!(std::fs::remove_file(&path));
    phone.change(|phone| phone.is_revoked = false);
    let signer = phone.start(&directory, VERSION);
    assert_ne!(signer.next_id(None), used);
    signer.stop();

    // The app crashed before it forgot the key.
    assert_ok!(std::fs::write(&path, file));
    assert_ok!(std::fs::write(
        directory.path().join(WAITING_KEY_FILE),
        stored
    ));
    let signer = phone.start(&directory, VERSION);
    assert_ne!(signer.next_id(None), used);
}

#[test]
fn crash_does_not_bring_the_key_of_a_file_back() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let used = signer.next_id(None);
    signer.stop();

    // The app crashed before it forgot the key, and the phone cannot create the next one.
    let path = directory.path().join(FIRST);
    let open = format!("LXUPKEY:{used}\r\nB12\r\n");
    assert_ok!(std::fs::write(&path, open));
    phone.change(|phone| phone.is_revoked = true);
    phone.start(&directory, VERSION).stop();

    assert_ok!(std::fs::remove_file(&path));
    phone.change(|phone| phone.is_revoked = false);
    let signer = phone.start(&directory, VERSION);
    assert_ne!(signer.next_id(None), used);
}

#[test]
fn stored_key_that_google_has_revoked_is_replaced() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let old = signer.next_id(None);
    signer.stop();
    phone.change(|phone| {
        let key = assert_some!(phone.keys.remove(&old)).revoked();
        phone.keys.insert(old.clone(), key);
    });

    let signer = phone.start(&directory, VERSION);
    assert_ne!(signer.next_id(None), old);
}

#[test]
#[traced_test]
fn invalid_key_never_waits() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    phone.change(|phone| phone.is_revoked = true);
    let signer = phone.start(&directory, VERSION);
    wait_until(|| logs_contain("Google has revoked the certificate"));
    wait_until(|| phone.keys().is_empty());
    assert_none!(signer.waiting_id());
    assert_none!(fly(&directory, &signer, FIRST));

    phone.change(|phone| phone.is_revoked = false);
    signer.try_again();
    signer.next_id(None);
}

#[test]
fn expired_key_goes_into_no_file() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    signer.next_id(None);
    phone.change(|phone| phone.is_broken = true);
    assert_some!(lock(&signer.waiting).as_mut()).valid_until = UtcDateTime::now() - DAY;

    assert_none!(fly(&directory, &signer, FIRST));
}

#[test]
fn key_of_another_app_version_is_replaced() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let old = signer.next_id(None);
    signer.stop();

    // The old key stays until the new one is ready, also when a file starts in this time.
    let (resume, pause) = mpsc::channel();
    phone.change(|phone| phone.pause = Some(pause));
    let signer = phone.start(&directory, "1.2.4");
    assert_eq!(signer.next_id(None), old);
    drop(resume);
    let new = signer.next_id(Some(&old));
    wait_until(|| phone.keys() == [new.clone()]);
    assert_some_eq!(stored_id(&directory), new);
}

#[test]
fn file_that_starts_during_a_replacement_keeps_the_old_key() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let old = signer.next_id(None);
    signer.stop();

    let (resume, pause) = mpsc::channel();
    phone.change(|phone| phone.pause = Some(pause));
    let signer = phone.start(&directory, "1.2.4");
    assert_eq!(signer.next_id(None), old);
    assert_some_eq!(fly(&directory, &signer, FIRST), old.clone());
    drop(resume);
    let new = signer.next_id(Some(&old));
    signer.stop();
    assert!(phone.keys().contains(&old));
    // The next app start needs the ID of the new key.
    assert_some_eq!(stored_id(&directory), new);
}

#[test]
fn key_is_replaced_once_when_its_last_hour_begins() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    phone.change(|phone| phone.validity = RENEWAL_TIME + Duration::from_secs(2));
    let signer = phone.start(&directory, VERSION);
    let old = signer.next_id(None);
    assert_eq!(phone.created(), 1);

    // The phone has no newer certificates, so the key stays.
    phone.change(|phone| phone.validity = RENEWAL_TIME - Duration::from_secs(60));
    wait_until(|| phone.created() == 2);
    wait_until(|| phone.keys() == [old.clone()]);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(phone.created(), 2);
    assert_some_eq!(signer.waiting_id(), old.clone());

    phone.change(|phone| phone.validity = DAY);
    signer.try_again();
    signer.next_id(Some(&old));
}

#[test]
#[traced_test]
fn stored_key_is_not_lost_when_the_keystore_does_not_answer() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    signer.stop();

    phone.change(|phone| phone.is_broken = true);
    let signer = phone.start(&directory, VERSION);
    wait_until(|| logs_contain("Could not read the key for the next IGC file"));
    assert_none!(signer.waiting_id());

    phone.change(|phone| phone.is_broken = false);
    signer.try_again();
    assert_eq!(signer.next_id(None), id);
    assert_eq!(phone.created(), 1);
}

#[test]
fn unusable_stored_key_is_replaced() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let ids: [&[u8]; 4] = [
        b"",
        b"\xff\n1.2.3\n",
        b"0123456789abcdef\n",
        b"0123456789abcdef\n1.2.3\n",
    ];
    for stored in ids {
        assert_ok!(std::fs::write(
            directory.path().join(WAITING_KEY_FILE),
            stored
        ));
        let signer = phone.start(&directory, VERSION);
        assert_ne!(signer.next_id(None), "0123456789abcdef");
        signer.stop();
    }
}

#[tokio::test]
async fn confirmed_network_starts_a_new_attempt() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    phone.change(|phone| phone.is_revoked = true);
    let signer = phone.start(&directory, VERSION);
    wait_until(|| phone.created() == 1);
    let network = watch::Sender::new(NetworkState::Unavailable);
    signer.clone().follow_network(network.subscribe());

    network.send_replace(NetworkState::Unvalidated);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(phone.created(), 1);

    phone.change(|phone| phone.is_revoked = false);
    network.send_replace(NetworkState::Validated);
    signer.next_id(None);
}
