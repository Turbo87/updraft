use super::super::signature::tests::{Phone, text_with_key};
use super::super::tests::{App, FIRST, SECOND, flight, flight_text, recorder};
use super::super::{IgcLogStatus, IgcLogWriter, delete_log, last_log, list_logs};
use super::*;
use crate::public_folder::tests::{PhoneFolders, set_modified};
use crate::test_support::wait_until;
use claims::{assert_err, assert_none, assert_ok, assert_some};
use std::fs;
use std::time::Duration;
use tracing_test::traced_test;
use updraft_core::{IgcKeyId, IgcLogWrite};
use updraft_igc_signature::testing;

const THIRD: &str = "2026-01-01-XUP-K7M2QX-03.igc";
const KEY: &str = "0123456789abcdef";

/// Returns a phone whose keystore does not answer, so new files get no key.
fn broken_phone() -> Phone {
    let phone = Phone::default();
    phone.change(|phone| phone.is_broken = true);
    phone
}

fn start_app(phone: &Phone, folders: &PhoneFolders) -> App {
    App::start_in(folders.folders.clone(), Some(phone.signing()))
}

/// Starts an app, and waits until the thread has handled all files of earlier app starts.
fn restart(phone: &Phone, folders: &PhoneFolders) {
    let App { writer, .. } = start_app(phone, folders);
    let mover = assert_some!(&writer.mover).clone();
    // The first command of the other thread is `Start`.
    let signer = assert_some!(&writer.signer).clone();
    signer.sign(folders.private_path("missing"));
    tauri::async_runtime::block_on(signer.wait_for_signatures());
    mover.wait();
}

impl LogMover {
    /// Waits until the thread has handled all commands.
    fn wait(&self) {
        let (done, handled) = mpsc::channel();
        assert_ok!(self.commands.send(Command::Wait(done)));
        assert_ok!(handled.recv_timeout(Duration::from_secs(5)));
    }
}

fn write_flight(writer: &IgcLogWriter) {
    for write in flight() {
        writer.write(write);
    }
}

fn open_text() -> String {
    flight_text().replace("LXUPEND:LONG PAUSE\r\n", "")
}

fn stopped_text() -> String {
    open_text() + "LXUPEND:STOPPED\r\n"
}

fn write_private(folders: &PhoneFolders, name: &str, text: &str, seconds: u64) {
    folders.write_private(name, text);
    set_modified(&folders.private_path(name), seconds);
}

fn write_public(folders: &PhoneFolders, name: &str, text: &str, seconds: u64) {
    folders.write_public(name, text);
    set_modified(&folders.public_path(name), seconds);
}

/// Returns the names of the private IGC files.
fn private_logs(folders: &PhoneFolders) -> Vec<String> {
    let mut names = folders.private_names();
    names.retain(|name| name.ends_with(".igc"));
    names
}

#[test]
fn file_moves_after_its_signature() {
    let (phone, folders) = (Phone::default(), PhoneFolders::new());
    let app = start_app(&phone, &folders);
    assert_some!(&app.writer.signer).next_id(None);
    write_flight(&app.writer);

    wait_until(|| folders.public_names() == [FIRST] && private_logs(&folders).is_empty());
    let text = assert_ok!(fs::read(folders.public_path(FIRST)));
    assert_ok!(testing::verify(&text));
}

#[test]
fn file_without_a_key_moves_after_its_end() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    let app = start_app(&phone, &folders);
    let mut writes = flight();
    let end = assert_some!(writes.pop());
    for write in writes {
        app.writer.write(write);
    }
    tauri::async_runtime::block_on(app.writer.flush_before_exit());
    assert_some!(&app.writer.mover).wait();
    assert_eq!(private_logs(&folders), [FIRST]);
    assert!(folders.public_names().is_empty());

    app.writer.write(end);
    wait_until(|| private_logs(&folders).is_empty());
    let text = assert_ok!(fs::read_to_string(folders.public_path(FIRST)));
    assert_eq!(text, flight_text());
}

#[test]
#[traced_test]
fn file_stays_private_until_a_later_attempt_signs_it() {
    let (phone, folders) = (Phone::default(), PhoneFolders::new());
    let app = start_app(&phone, &folders);
    let signer = assert_some!(&app.writer.signer).clone();
    signer.next_id(None);
    phone.change(|phone| phone.is_broken = true);
    write_flight(&app.writer);
    tauri::async_runtime::block_on(app.writer.flush_before_exit());
    assert_some!(&app.writer.mover).wait();
    assert_eq!(private_logs(&folders), [FIRST]);
    // Another app start does not settle the signature without a new attempt.
    drop(app);
    restart(&phone, &folders);
    assert_eq!(private_logs(&folders), [FIRST]);

    phone.change(|phone| phone.is_broken = false);
    restart(&phone, &folders);
    assert!(private_logs(&folders).is_empty());
    let text = assert_ok!(fs::read(folders.public_path(FIRST)));
    assert_ok!(testing::verify(&text));
}

#[test]
#[traced_test]
fn file_that_lost_its_key_moves_without_a_signature() {
    let (phone, folders) = (Phone::default(), PhoneFolders::new());
    let text = text_with_key(KEY);
    folders.write_private(FIRST, &text);

    restart(&phone, &folders);

    assert!(private_logs(&folders).is_empty());
    let moved = assert_ok!(fs::read_to_string(folders.public_path(FIRST)));
    assert_eq!(moved, text);
    assert!(logs_contain("IGC log stays unsigned without its key"));
}

#[test]
#[traced_test]
fn app_start_moves_the_finished_files_without_the_keystore() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    folders.write_private(FIRST, flight_text());
    folders.write_private(SECOND, text_with_key(KEY) + "GSIGNED\r\n");
    folders.write_private(THIRD, text_with_key(KEY));
    folders.write_private("2026-01-01-XUP-ABCDEF-01.igc", stopped_text());
    folders.write_private("notes.igc", "notes");
    folders.write_public(".updraft-copy-ab12", "crash");

    restart(&phone, &folders);

    assert_eq!(private_logs(&folders), [THIRD, "notes.igc"]);
    let moved = ["2026-01-01-XUP-ABCDEF-01.igc", FIRST, SECOND];
    assert_eq!(folders.public_names(), moved);
    assert!(logs_contain("Could not read the keys for the IGC files"));
}

#[test]
fn key_of_a_moved_file_never_waits_again() {
    let (phone, folders) = (Phone::default(), PhoneFolders::new());
    assert_ok!(super::super::signature::Keystore::create(
        &phone,
        &assert_ok!(KEY.parse::<IgcKeyId>())
    ));
    // The app crashed after the file took the key. It never continues the file, because it has no fix.
    folders.write_private(FIRST, format!("AXUP\r\nLXUPKEY:{KEY}\r\n"));
    folders.write_private("signing-key", format!("{KEY}\n1.2.3\n"));

    phone.change(|phone| phone.is_broken = true);
    restart(&phone, &folders);
    assert_eq!(folders.public_names(), [FIRST]);

    phone.change(|phone| phone.is_broken = false);
    let app = start_app(&phone, &folders);
    let id = assert_some!(&app.writer.signer).next_id(None);
    assert_ne!(id, KEY);
    assert!(!phone.keys().contains(&KEY.to_owned()));
}

#[test]
fn newest_file_without_an_end_continues_and_the_older_ones_move() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    write_private(&folders, FIRST, &open_text(), 1);
    write_private(&folders, SECOND, &flight_text(), 2);
    write_private(&folders, THIRD, &open_text(), 3);
    // The app does not look at the public folder.
    write_public(&folders, "2026-01-01-XUP-K7M2QX-04.igc", &stopped_text(), 4);

    let app = start_app(&phone, &folders);
    let is_open = |status: &IgcLogStatus| {
        status.open_log.as_ref().and_then(|log| log.name.as_deref()) == Some(THIRD)
    };
    assert!(is_open(&app.writer.status().borrow()));
    wait_until(|| private_logs(&folders) == [THIRD]);

    app.writer
        .write(IgcLogWrite::Append("LXUPEND:LONG PAUSE\r\n".to_owned()));
    app.writer.write(IgcLogWrite::End);
    wait_until(|| private_logs(&folders).is_empty());
}

#[test]
#[traced_test]
fn newer_files_wait_for_an_older_one_without_an_end() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    write_private(&folders, FIRST, &open_text(), 1);
    write_private(&folders, SECOND, &flight_text(), 2);
    folders.write_public(FIRST, "other");

    restart(&phone, &folders);
    assert_eq!(private_logs(&folders), [FIRST, SECOND]);
    assert!(logs_contain(
        "a public file with other content has this name"
    ));

    assert_ok!(fs::remove_file(folders.public_path(FIRST)));
    restart(&phone, &folders);
    assert_eq!(folders.public_names(), [FIRST, SECOND]);
}

#[test]
#[traced_test]
fn newer_files_do_not_wait_for_an_older_one_with_an_end() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    write_private(&folders, FIRST, &flight_text(), 1);
    write_private(&folders, SECOND, &flight_text(), 2);
    folders.write_public(FIRST, "other");

    restart(&phone, &folders);

    assert_eq!(private_logs(&folders), [FIRST]);
    assert!(logs_contain(
        "Could not move the IGC log to the public folder"
    ));
}

#[test]
fn newest_file_that_the_app_can_continue_stays_until_a_newer_one_exists() {
    let folders = PhoneFolders::new();
    write_private(&folders, FIRST, &open_text(), 1);
    let start = || {
        let earlier = vec![FIRST.to_owned()];
        let (all, public) = (folders.folders.clone(), folders.public.clone());
        let mover = LogMover::spawn(all, public, recorder().serial_id, earlier);
        assert_ok!(mover)
    };
    let mover = start();
    mover.start();
    mover.wait();
    assert_eq!(private_logs(&folders), [FIRST]);

    write_private(&folders, SECOND, &flight_text(), 2);
    mover.settle(SECOND.to_owned());
    mover.wait();
    assert_eq!(folders.public_names(), [FIRST, SECOND]);
    assert!(private_logs(&folders).is_empty());
}

#[test]
fn unusable_file_moves_although_it_is_the_newest_one() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    folders.write_private(FIRST, "AXUPK7M2QX\r\n");

    restart(&phone, &folders);

    assert_eq!(folders.public_names(), [FIRST]);
}

#[test]
fn locked_and_empty_files_do_not_move() {
    let folders = PhoneFolders::new();
    folders.write_private(FIRST, flight_text());
    folders.write_private(SECOND, "");
    let lock = assert_ok!(folders.folders.lock(FIRST));
    let earlier = vec![FIRST.to_owned(), SECOND.to_owned()];
    let (all, public) = (folders.folders.clone(), folders.public.clone());
    let mover = assert_ok!(LogMover::spawn(all, public, recorder().serial_id, earlier));
    mover.start();
    mover.wait();
    assert_eq!(private_logs(&folders), [FIRST, SECOND]);

    drop(lock);
    mover.start();
    mover.wait();
    assert_eq!(private_logs(&folders), [SECOND]);
}

#[test]
fn stop_in_flight_holds_after_the_move() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    write_private(&folders, FIRST, &stopped_text(), 1);
    restart(&phone, &folders);
    assert_eq!(folders.public_names(), [FIRST]);

    let last_log = || last_log(&folders.folders, &recorder().serial_id);
    let (log, open_log) = assert_some!(last_log());
    assert!(!log.is_open());
    assert_none!(open_log);

    // A later landing in either folder ends the stop.
    write_public(&folders, SECOND, &flight_text(), 2);
    assert_none!(last_log());
    assert_ok!(fs::remove_file(folders.public_path(SECOND)));
    write_private(&folders, SECOND, &flight_text(), 2);
    assert_none!(last_log());
    // The private file is older now.
    set_modified(&folders.private_path(SECOND), 0);
    assert_some!(last_log());
}

#[test]
#[traced_test]
fn unusable_public_files_do_not_hide_a_stop_in_flight() {
    let folders = PhoneFolders::new();
    write_public(&folders, FIRST, &stopped_text(), 1);
    write_public(&folders, SECOND, &open_text(), 2);
    write_public(&folders, THIRD, "damaged", 3);
    let large = "2026-01-01-XUP-K7M2QX-04.igc";
    write_public(&folders, large, "", 4);
    let file = fs::File::options()
        .write(true)
        .open(folders.public_path(large));
    assert_ok!(file.and_then(|file| file.set_len(super::super::PUBLIC_SIZE_LIMIT + 1)));
    set_modified(&folders.public_path(large), 4);
    write_public(&folders, "2026-01-01-XUP-ABCDEF-01.igc", &flight_text(), 5);

    let (log, _) = assert_some!(last_log(&folders.folders, &recorder().serial_id));

    assert!(!log.is_open());
    assert!(logs_contain("Ignoring an unusable public IGC log"));
}

#[test]
#[traced_test]
fn older_public_stop_does_not_apply_after_an_unusable_private_file() {
    let folders = PhoneFolders::new();
    write_public(&folders, FIRST, &stopped_text(), 1);
    write_private(&folders, SECOND, "damaged", 2);
    let last_log = || last_log(&folders.folders, &recorder().serial_id);
    assert_none!(last_log());

    set_modified(&folders.public_path(FIRST), 3);
    assert_some!(last_log());
}

#[test]
#[traced_test]
fn app_start_reads_only_the_newest_public_files() {
    let folders = PhoneFolders::new();
    write_public(&folders, FIRST, &stopped_text(), 0);
    let write_damaged = |number: u64| {
        let name = format!("2026-01-01-XUP-K7M2QX-{:02}.igc", number + 1);
        write_public(&folders, &name, "damaged", number);
    };
    let last_log = || last_log(&folders.folders, &recorder().serial_id);

    (1..10).for_each(write_damaged);
    assert_some!(last_log());
    write_damaged(10);
    assert_none!(last_log());
}

#[test]
fn deleted_file_does_not_hold_back_the_newer_ones() {
    let folders = PhoneFolders::new();
    write_private(&folders, FIRST, &open_text(), 1);
    folders.write_public(FIRST, "other");
    let earlier = vec![FIRST.to_owned()];
    let (all, public) = (folders.folders.clone(), folders.public.clone());
    let mover = assert_ok!(LogMover::spawn(all, public, recorder().serial_id, earlier));
    write_private(&folders, SECOND, &flight_text(), 2);
    mover.settle(SECOND.to_owned());
    mover.start();
    mover.wait();
    assert_eq!(private_logs(&folders), [FIRST, SECOND]);

    // The next flight gets the name of the deleted file and is still open. The clock of the phone went back.
    assert_ok!(fs::remove_file(folders.private_path(FIRST)));
    mover.forget(FIRST.to_owned());
    write_private(&folders, FIRST, &open_text(), 1);
    let _lock = assert_ok!(folders.folders.lock(FIRST));
    mover.start();
    mover.wait();
    assert_eq!(folders.public_names(), [FIRST, SECOND]);
    assert_eq!(private_logs(&folders), [FIRST]);
}

#[test]
fn app_starts_without_the_shared_storage() {
    let folders = PhoneFolders::new();
    write_private(&folders, FIRST, &stopped_text(), 1);
    folders.set_mounted(false);

    assert_some!(last_log(&folders.folders, &recorder().serial_id));
}

/// Returns the name of the next file with these files in the public folder.
fn next_name(public: &[&str]) -> String {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    folders.write_private(FIRST, "");
    for name in public {
        folders.write_public(name, "text");
    }
    let app = start_app(&phone, &folders);
    write_flight(&app.writer);
    let is_new = |name: &String| name.ends_with(".igc") && !public.contains(&&**name);
    let new_name = || folders.public_names().into_iter().find(is_new);
    wait_until(|| new_name().is_some());
    assert_some!(new_name())
}

#[test]
fn flight_number_counts_the_files_of_both_folders() {
    assert_eq!(next_name(&[]), SECOND);
    assert_eq!(
        next_name(&["2026-01-01-XUP-K7M2QX-06.igc"]),
        "2026-01-01-XUP-K7M2QX-07.igc"
    );
    // Any app can create this file.
    assert_eq!(next_name(&["2026-01-01-XUP-K7M2QX-99.igc"]), SECOND);
}

#[test]
#[traced_test]
fn flight_gets_a_file_without_the_shared_storage() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    folders.set_mounted(false);

    let app = start_app(&phone, &folders);
    write_flight(&app.writer);
    wait_until(|| logs_contain("Could not move the IGC log to the public folder"));

    assert_eq!(private_logs(&folders), [FIRST]);
}

#[test]
fn next_flight_gets_the_number_of_a_deleted_file() {
    let (phone, folders) = (broken_phone(), PhoneFolders::new());
    let app = start_app(&phone, &folders);
    for _ in 0..2 {
        write_flight(&app.writer);
        wait_until(|| folders.public_names() == [FIRST] && private_logs(&folders).is_empty());
        assert_ok!(delete_log(&folders.folders, FIRST));
        assert!(folders.public_names().is_empty());
    }
    assert_eq!(folders.revoked(), [FIRST, FIRST]);
}

#[test]
fn list_has_the_files_of_both_folders() {
    let folders = PhoneFolders::new();
    folders.write_private(FIRST, flight_text());
    folders.write_public(FIRST, flight_text());
    folders.write_public(SECOND, flight_text());
    folders.write_public("2026-01-01-XUP-K7M2QX-02 copy.igc", flight_text());
    let large = fs::File::create(folders.public_path(THIRD));
    assert_ok!(large.and_then(|file| file.set_len(super::super::PUBLIC_SIZE_LIMIT + 1)));

    let logs = assert_ok!(list_logs(&folders.folders, None));

    let logs = logs.iter().map(|log| (&*log.name, log.flight.is_some()));
    assert_eq!(
        logs.collect::<Vec<_>>(),
        [(SECOND, true), (FIRST, true), (THIRD, false)]
    );
    assert_err!(folders.folders.read(THIRD, super::super::PUBLIC_SIZE_LIMIT));
    assert_ok!(delete_log(&folders.folders, THIRD));
    assert_eq!(
        assert_ok!(list_logs(&folders.folders, Some(FIRST))).len(),
        1
    );
}
