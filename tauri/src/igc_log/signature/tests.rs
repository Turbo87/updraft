use super::super::tests::{App, FIRST, SECOND, flight, flight_text, names, read};
use super::super::{IgcLogWriter, SYNC_INTERVAL, delete_log, last_log, list_logs};
use super::*;
use crate::test_support::wait_until;
use claims::{assert_err, assert_none, assert_ok, assert_ok_eq, assert_some, assert_some_eq};
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::time::SystemTime;
use tempfile::TempDir;
use tracing_test::traced_test;
use updraft_igc_signature::testing::{self, TestSigningKey};
use updraft_replay::Replay;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const VERSION: &str = "1.2.3";

/// A phone whose keys stay after a restart of the app.
#[derive(Clone, Default)]
pub(in crate::igc_log) struct Phone(Arc<Mutex<PhoneState>>);

pub(in crate::igc_log) struct PhoneState {
    keys: HashMap<String, TestSigningKey>,
    /// The number of keys that the phone has created.
    created: u8,
    /// How long new certificates are valid.
    validity: Duration,
    is_revoked: bool,
    /// Whether each request fails.
    pub is_broken: bool,
    network: watch::Sender<NetworkState>,
    /// The next creation waits until this channel closes.
    pause: Option<mpsc::Receiver<()>>,
    /// The next signature calls this first.
    before_signature: Option<Box<dyn FnOnce() + Send>>,
}

impl Default for PhoneState {
    fn default() -> Self {
        Self {
            keys: HashMap::new(),
            created: 0,
            validity: 14 * DAY,
            is_revoked: false,
            is_broken: false,
            network: watch::Sender::new(NetworkState::Validated),
            pause: None,
            before_signature: None,
        }
    }
}

impl Phone {
    fn state(&self) -> anyhow::Result<MutexGuard<'_, PhoneState>> {
        let state = self.0.lock().unwrap();
        anyhow::ensure!(!state.is_broken, "the keystore does not answer");
        Ok(state)
    }

    pub fn change(&self, change: impl FnOnce(&mut PhoneState)) {
        change(&mut self.0.lock().unwrap());
    }

    fn created(&self) -> u8 {
        self.0.lock().unwrap().created
    }

    fn network(&self) -> watch::Sender<NetworkState> {
        self.0.lock().unwrap().network.clone()
    }

    /// Returns the IDs of all keys on the phone.
    pub fn keys(&self) -> Vec<String> {
        self.0.lock().unwrap().keys.keys().cloned().collect()
    }

    pub fn signing(&self) -> Signing {
        Signing {
            keystore: Box::new(self.clone()),
            check_key: testing::verify_key,
            check_file: testing::verify,
            network: self.network().subscribe(),
        }
    }

    /// Starts the thread of an app with this version.
    fn start(&self, directory: &TempDir, app_version: &str) -> Signer {
        let signing = self.signing();
        let directory = directory.path().to_owned();
        assert_ok!(Signer::spawn(
            signing,
            directory,
            app_version.to_owned(),
            None
        ))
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

    fn sign(&self, id: &IgcKeyId, message: &str) -> anyhow::Result<Option<Vec<u8>>> {
        let before_signature = self.state()?.before_signature.take();
        before_signature.into_iter().for_each(|call| call());
        let state = self.state()?;
        Ok(state.keys.get(id.as_str()).map(|key| key.sign(message)))
    }

    fn ids(&self) -> anyhow::Result<Vec<IgcKeyId>> {
        let state = self.state()?;
        let ids = state.keys.keys().map(|id| id.as_str().parse());
        Ok(ids.collect::<Result<_, _>>()?)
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
    pub fn next_id(&self, old: Option<&str>) -> String {
        wait_until(|| self.waiting_id().is_some_and(|id| Some(&*id) != old));
        assert_some!(self.waiting_id())
    }

    #[track_caller]
    fn wait_for_missing_key(&self, expected: Option<MissingKey>) {
        wait_until(|| self.status.borrow().missing_key == expected);
    }

    /// Stops the thread after all commands.
    fn stop(self) {
        let Self {
            waiting, commands, ..
        } = self;
        drop(commands);
        wait_until(|| Arc::strong_count(&waiting) == 1);
    }
}

fn stored_id(directory: &TempDir) -> Option<String> {
    let stored = std::fs::read_to_string(directory.path().join(WAITING_KEY_FILE)).ok()?;
    stored.lines().next().map(str::to_owned)
}

/// Stores a complete flight.
fn writer_with_flight(directory: &TempDir, signer: &Signer) -> IgcLogWriter {
    let (folders, signer) = (directory.path().into(), Some(signer.clone()));
    let writer = IgcLogWriter::spawn(folders, None, signer, None, SYNC_INTERVAL);
    let writer = assert_ok!(writer);
    for write in flight() {
        writer.write(write);
    }
    writer
}

/// Stores a complete flight and waits for its signature. Returns the ID of the key in the file with this
/// name.
fn fly(directory: &TempDir, signer: &Signer, name: &str) -> Option<String> {
    let writer = writer_with_flight(directory, signer);
    tauri::async_runtime::block_on(writer.flush_before_exit());
    let path = directory.path();
    let log = assert_ok!(KeyedLog::read(&path.join(name)));
    log.map(|log| log.key_id.as_str().to_owned())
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
    wait_until(|| phone.0.lock().unwrap().pause.is_none());
    signer.wait_for_missing_key(None);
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
    signer.wait_for_missing_key(Some(MissingKey::Preparing));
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
    wait_until(|| logs_contain("Could not read the keys for the IGC files"));
    assert_none!(signer.waiting_id());
    signer.wait_for_missing_key(Some(MissingKey::Failed));

    phone.change(|phone| phone.is_broken = false);
    signer.try_again();
    assert_eq!(signer.next_id(None), id);
    signer.wait_for_missing_key(None);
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
    let network = phone.network();
    signer.clone().follow_network(network.subscribe());

    network.send_replace(NetworkState::Unvalidated);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(phone.created(), 1);

    phone.change(|phone| phone.is_revoked = false);
    network.send_replace(NetworkState::Validated);
    signer.next_id(None);
}

#[test]
fn status_shows_the_creation_of_a_missing_key() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let (resume, pause) = mpsc::channel();
    phone.change(|phone| phone.pause = Some(pause));
    let signer = phone.start(&directory, VERSION);
    signer.wait_for_missing_key(Some(MissingKey::Preparing));
    phone.change(|phone| phone.is_revoked = true);
    drop(resume);
    signer.wait_for_missing_key(Some(MissingKey::Revoked));

    let (resume, pause) = mpsc::channel();
    phone.change(|phone| (phone.is_revoked, phone.pause) = (false, Some(pause)));
    signer.try_again();
    signer.wait_for_missing_key(Some(MissingKey::Preparing));
    drop(resume);
    signer.wait_for_missing_key(None);
}

#[test]
fn status_shows_why_a_key_is_missing() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    signer.next_id(None);
    // The file takes the key, and the phone cannot create the next one.
    phone.change(|phone| phone.is_revoked = true);
    fly(&directory, &signer, FIRST);
    signer.wait_for_missing_key(Some(MissingKey::Revoked));

    phone.change(|phone| phone.is_broken = true);
    for (network, expected) in [
        (NetworkState::Validated, MissingKey::Failed),
        (NetworkState::Unavailable, MissingKey::NoInternet),
        (NetworkState::Unknown, MissingKey::Failed),
        (NetworkState::Unvalidated, MissingKey::NoInternet),
    ] {
        phone.network().send_replace(network);
        signer.try_again();
        signer.wait_for_missing_key(Some(expected));
    }

    // The internet does not help against a revoked key.
    phone.change(|phone| phone.is_broken = false);
    signer.try_again();
    signer.wait_for_missing_key(Some(MissingKey::Revoked));

    phone.change(|phone| phone.is_revoked = false);
    signer.try_again();
    signer.wait_for_missing_key(None);
}

#[tokio::test]
async fn status_follows_the_network_after_a_failed_attempt() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    // At the app start, the first attempt can fail before Android reports the network.
    let network = phone.network();
    network.send_replace(NetworkState::Unknown);
    phone.change(|phone| phone.is_broken = true);
    let signer = phone.start(&directory, VERSION);
    signer.clone().follow_network(network.subscribe());
    signer.wait_for_missing_key(Some(MissingKey::Failed));

    network.send_replace(NetworkState::Unavailable);
    signer.wait_for_missing_key(Some(MissingKey::NoInternet));
}

#[test]
fn status_shows_the_missing_key_after_the_waiting_one_expires() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    // The certificates have full seconds.
    phone.change(|phone| phone.validity = Duration::from_secs(3));
    let signer = phone.start(&directory, VERSION);
    signer.next_id(None);
    signer.wait_for_missing_key(None);

    phone.change(|phone| phone.is_revoked = true);
    signer.wait_for_missing_key(Some(MissingKey::Revoked));
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(phone.created(), 2);
}

#[test]
fn key_that_expires_during_a_signature_is_missing_after_it() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    phone.change(|phone| phone.validity = Duration::from_secs(3));
    let signer = phone.start(&directory, VERSION);
    signer.next_id(None);
    let valid_until = assert_some!(lock(&signer.waiting).as_ref()).valid_until;
    let wait = move || {
        while UtcDateTime::now() <= valid_until {
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    unsigned_log(&phone, &directory, FIRST, 1);
    phone.change(|phone| {
        phone.is_revoked = true;
        phone.before_signature = Some(Box::new(wait));
    });

    signer.sign(directory.path().join(FIRST));
    signer.wait_for_missing_key(Some(MissingKey::Revoked));
}

#[test]
fn status_has_the_open_log_and_the_missing_key() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    phone.change(|phone| phone.is_broken = true);
    phone.network().send_replace(NetworkState::Unavailable);
    let signer = phone.start(&directory, VERSION);
    signer.wait_for_missing_key(Some(MissingKey::NoInternet));

    let (folder, signing) = (directory.path().into(), Some(signer.clone()));
    let writer = IgcLogWriter::spawn(folder, None, signing, None, SYNC_INTERVAL);
    let writer = assert_ok!(writer);
    writer.write(flight().remove(0));
    let status = writer.status();
    wait_until(|| status.borrow().open_log.is_some());
    insta::assert_json_snapshot!(*status.borrow(), @r#"
    {
      "openLog": {
        "takeoff": 1767268800000
      },
      "writeFailed": false,
      "missingKey": "noInternet"
    }
    "#);
}

/// Returns the text of [`flight()`] in a file with this key.
pub(in crate::igc_log) fn text_with_key(id: &str) -> String {
    let layout = "4446TDS\r\n";
    flight_text().replace(layout, &format!("{layout}LXUPKEY:{id}\r\n"))
}

/// Checks the signature of a file, and returns its text before the signature.
#[track_caller]
fn signed_text(directory: &TempDir, name: &str) -> String {
    let file = read(directory.path(), name);
    assert_ok!(testing::verify(file.as_bytes()));
    let start = assert_some!(file.find("\r\nG"));
    file[..start + 2].to_owned()
}

#[test]
fn complete_file_is_replaced_by_its_signed_form() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    signer.next_id(None);
    let id = assert_some!(fly(&directory, &signer, FIRST));

    let expected = text_with_key(&id).replace("SECURITY SUSPECT: NOT SIGNED", "SECURITY OK");
    assert_eq!(signed_text(&directory, FIRST), expected);
    assert_eq!(names(directory.path()), [FIRST, WAITING_KEY_FILE]);
    // A power loss can bring the file without a signature back.
    assert!(phone.keys().contains(&id));

    let logs = assert_ok!(list_logs(&directory.path().into(), None));
    assert_eq!(assert_some!(&logs[0].flight).duration, 59);
    assert!(logs[0].signed);
    let replay = assert_ok!(Replay::from_igc(read(directory.path(), FIRST).into_bytes()));
    assert_eq!(replay.warnings(), [""; 0]);
}

#[tokio::test]
async fn status_update_follows_each_signature() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    let path = directory.path().join(FIRST);
    assert_ok!(std::fs::write(&path, text_with_key(&id)));

    let (folder, signing) = (directory.path().into(), Some(signer.clone()));
    let writer = IgcLogWriter::spawn(folder, None, signing, None, SYNC_INTERVAL);
    let writer = assert_ok!(writer);
    let mut status = writer.status();
    // The Flights page loads the list for the first status and after each update.
    let is_signed = || assert_ok!(list_logs(&directory.path().into(), None))[0].signed;
    assert!(!is_signed());
    signer.sign(path);
    let signed = status.wait_for(|_| is_signed());
    let signed = tokio::time::timeout(Duration::from_secs(5), signed);
    assert_ok!(assert_ok!(signed.await));
}

#[test]
fn signed_file_keeps_the_modification_time() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    let path = directory.path().join(FIRST);
    assert_ok!(std::fs::write(&path, text_with_key(&id)));
    let time = SystemTime::UNIX_EPOCH + DAY;
    let file = OpenOptions::new().write(true).open(&path);
    assert_ok!(file.and_then(|file| file.set_modified(time)));

    signer.sign(path.clone());
    tauri::async_runtime::block_on(signer.wait_for_signatures());
    signed_text(&directory, FIRST);
    let modified = std::fs::metadata(&path).and_then(|metadata| metadata.modified());
    assert_ok_eq!(modified, time);
}

#[tokio::test]
async fn file_is_signed_after_its_end_in_a_later_app_start() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let path = directory.path().join(FIRST);
    let mut app = App::start_with(directory.path(), Some(phone.signing()));
    let id = assert_some!(&app.writer.signer).next_id(None);
    app.fly(0..60).await;
    app.stop(&path);
    assert!(read(directory.path(), FIRST).contains("NOT SIGNED"));

    let mut app = App::start_with(directory.path(), Some(phone.signing()));
    app.fly(300..360).await;
    assert!(read(directory.path(), FIRST).contains("NOT SIGNED"));
    app.stop_log();
    app.writer.flush_before_exit().await;
    let text = signed_text(&directory, FIRST);
    assert!(text.contains(&format!("LXUPKEY:{id}\r\n")));
    assert!(text.ends_with("LXUPEND:STOPPED\r\n"));

    // The next app start still knows the stop in flight.
    let serial_id = assert_ok!("K7M2QX".to_owned().try_into());
    let (last_log, open_log) = assert_some!(last_log(&directory.path().into(), &serial_id));
    assert!(!last_log.is_open());
    assert_none!(open_log);
}

#[test]
#[traced_test]
fn file_without_its_key_stays_unsigned() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    phone.change(|phone| phone.keys.clear());

    assert_some_eq!(fly(&directory, &signer, FIRST), id.clone());
    assert_eq!(read(directory.path(), FIRST), text_with_key(&id));
    assert!(logs_contain("IGC log stays unsigned without its key"));
}

#[test]
#[traced_test]
fn file_that_the_verifier_rejects_stays_unsigned_without_its_key() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signing = Signing {
        check_file: |_| Err(VerifyError::Signature),
        ..phone.signing()
    };
    let path = directory.path().to_owned();
    let signer = assert_ok!(Signer::spawn(signing, path, VERSION.to_owned(), None));
    let id = signer.next_id(None);

    assert_some_eq!(fly(&directory, &signer, FIRST), id.clone());
    assert_eq!(read(directory.path(), FIRST), text_with_key(&id));
    assert!(!phone.keys().contains(&id));
    assert!(logs_contain("the signature does not match the file"));
}

#[test]
fn file_is_not_signed_during_its_deletion() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    let path = directory.path().join(FIRST);
    assert_ok!(std::fs::write(&path, text_with_key(&id)));
    let sign = || {
        signer.sign(path.clone());
        tauri::async_runtime::block_on(signer.wait_for_signatures());
    };

    // The deletion has the lock.
    let file = assert_ok!(File::open(&path));
    assert_ok!(file.try_lock());
    sign();
    assert_eq!(read(directory.path(), FIRST), text_with_key(&id));
    drop(file);

    assert_ok!(delete_log(&directory.path().into(), FIRST));
    sign();
    assert_eq!(names(directory.path()), [WAITING_KEY_FILE]);
}

#[test]
fn file_is_not_deleted_during_its_signature() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    signer.next_id(None);
    let folders = directory.path().into();
    let (sender, deletion) = mpsc::channel();
    let delete = move || drop(sender.send(delete_log(&folders, FIRST)));
    phone.change(|phone| phone.before_signature = Some(Box::new(delete)));

    fly(&directory, &signer, FIRST);
    assert_err!(assert_ok!(deletion.recv()));
    signed_text(&directory, FIRST);
}

#[test]
fn failed_replacement_leaves_the_file_unchanged() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    // The folder prevents the temporary file.
    assert_ok!(std::fs::create_dir(directory.path().join(TEMPORARY_FILE)));

    fly(&directory, &signer, FIRST);
    assert_eq!(read(directory.path(), FIRST), text_with_key(&id));
}

#[test]
#[traced_test]
fn quit_does_not_wait_for_the_creation_of_a_key() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    let (resume, pause) = mpsc::channel();
    phone.change(|phone| phone.pause = Some(pause));

    // The file took its key, and the thread now waits for the next one.
    fly(&directory, &signer, FIRST);
    assert_eq!(read(directory.path(), FIRST), text_with_key(&id));
    assert!(logs_contain("IGC log was not signed before the exit"));
    drop(resume);
}

/// Creates a key and a complete file with it that has no signature. Returns the ID of the key.
fn unsigned_log(phone: &Phone, directory: &TempDir, name: &str, number: u64) -> String {
    let id = IgcKeyId::from_random(number);
    assert_ok!(phone.create(&id));
    let id = id.as_str().to_owned();
    assert_ok!(std::fs::write(
        directory.path().join(name),
        text_with_key(&id)
    ));
    id
}

#[test]
#[traced_test]
fn failed_signature_is_tried_again() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let id = signer.next_id(None);
    phone.change(|phone| phone.is_broken = true);
    fly(&directory, &signer, FIRST);
    assert!(logs_contain("Could not sign the IGC log"));
    assert_eq!(read(directory.path(), FIRST), text_with_key(&id));

    signer.try_again();
    phone.change(|phone| phone.is_broken = false);
    signer.try_again();
    signer.stop();
    signed_text(&directory, FIRST);
}

#[test]
fn app_start_signs_the_files_of_an_earlier_start() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    unsigned_log(&phone, &directory, FIRST, 1);
    // The file of another serial ID also needs its signature.
    let other = "2026-01-02-XUP-ABCDEF-01.igc";
    unsigned_log(&phone, &directory, other, 2);
    // The app crashed during a signature.
    assert_ok!(std::fs::write(
        directory.path().join(TEMPORARY_FILE),
        "AXUP"
    ));

    phone.start(&directory, VERSION).stop();
    signed_text(&directory, FIRST);
    signed_text(&directory, other);
    assert_eq!(names(directory.path()), [FIRST, other, WAITING_KEY_FILE]);
}

#[test]
fn app_start_deletes_the_keys_that_no_file_needs() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let signer = phone.start(&directory, VERSION);
    let signed = signer.next_id(None);
    fly(&directory, &signer, FIRST);
    let waiting = signer.next_id(Some(&signed));
    signer.stop();
    let ended = unsigned_log(&phone, &directory, SECOND, 1);
    let open = "2026-01-01-XUP-K7M2QX-03.igc";
    let open_id = unsigned_log(&phone, &directory, open, 2);
    let text = text_with_key(&open_id).replace("LXUPEND:LONG PAUSE\r\n", "");
    assert_ok!(std::fs::write(directory.path().join(open), &text));
    let deleted = "2026-01-01-XUP-K7M2QX-04.igc";
    unsigned_log(&phone, &directory, deleted, 3);
    assert_ok!(std::fs::remove_file(directory.path().join(deleted)));
    assert_eq!(phone.keys().len(), 5);

    let key_ids = |mut ids: Vec<String>| {
        ids.sort();
        ids
    };
    phone.start(&directory, VERSION).stop();
    let expected = vec![waiting.clone(), ended, open_id.clone()];
    assert_eq!(key_ids(phone.keys()), key_ids(expected));
    signed_text(&directory, SECOND);
    assert_eq!(read(directory.path(), open), text);

    // The signature of the second file is safe now.
    phone.start(&directory, VERSION).stop();
    assert_eq!(key_ids(phone.keys()), key_ids(vec![waiting, open_id]));
}

#[test]
#[traced_test]
fn app_start_deletes_no_key_when_a_file_is_not_readable() {
    let (phone, directory) = (Phone::default(), assert_ok!(tempfile::tempdir()));
    let id = IgcKeyId::from_random(1);
    assert_ok!(phone.create(&id));
    assert_ok!(std::fs::create_dir(directory.path().join(FIRST)));

    phone.start(&directory, VERSION).stop();
    assert!(logs_contain("Could not read the key of an IGC log"));
    assert!(phone.keys().contains(&id.as_str().to_owned()));
}
