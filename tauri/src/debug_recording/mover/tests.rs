use super::super::audio::AudioMode;
use super::super::audio::tests::{event, recorder_in};
use super::super::tests::recording_names;
use super::super::{
    Command, DebugRecorder, delete_recording, list_recordings, read_recording, recording_paths,
};
use super::*;
use crate::json_file;
use crate::public_folder::tests::PhoneFolders;
use crate::test_support::wait_until;
use claims::{assert_err, assert_ok};
use std::fs;
use std::time::Duration;
use tauri_plugin_updraft::AudioState;
use tracing_test::traced_test;

const FIRST: &str = "2026-12-09T10-00-00Z.pcapng.gz";
const SECOND: &str = "2026-12-09T11-00-00Z.pcapng.gz";

fn recorder(folders: &PhoneFolders) -> DebugRecorder {
    let recorder = DebugRecorder::spawn(folders.folders.clone(), "Updraft".to_owned());
    assert_ok!(recorder)
}

/// Returns the names of the private files, and creates the folder if necessary.
fn private_names(folders: &PhoneFolders) -> Vec<String> {
    recording_names(&folders.folders.private)
}

#[test]
fn recording_moves_after_its_end() {
    let folders = PhoneFolders::new();
    let recorder = recorder(&folders);
    recorder.start();
    let source = recorder.internal_gps();
    source.record(b"fix");
    wait_until(|| private_names(&folders).len() == 1);
    let names = private_names(&folders);
    assert!(folders.public_names().is_empty());

    assert_ok!(recorder.stop().blocking_recv());
    wait_until(|| private_names(&folders).is_empty());
    assert_eq!(folders.public_names(), names);
    assert_ok!(read_recording(&folders.folders, &names[0]));
}

#[test]
fn app_start_moves_the_recordings_with_all_their_audio() {
    let folders = PhoneFolders::new();
    let segments = ["1.flac", "2.flac.part"].map(|end| format!("{FIRST}.{end}"));
    for name in [FIRST, SECOND, &segments[0], &segments[1], "notes.txt"] {
        folders.write_private(name, name);
    }

    let _recorder = recorder(&folders);

    wait_until(|| private_names(&folders) == ["notes.txt"]);
    let moved = [FIRST, &segments[0], &segments[1], SECOND];
    assert_eq!(folders.public_names(), moved);
}

#[test]
#[traced_test]
fn recording_stays_complete_when_one_audio_file_cannot_move() {
    let folders = PhoneFolders::new();
    let segments = ["1.flac", "2.flac"].map(|end| format!("{FIRST}.{end}"));
    for name in [FIRST, &segments[0], &segments[1]] {
        folders.write_private(name, name);
    }
    folders.write_public(&segments[1], "other");

    let _recorder = recorder(&folders);

    wait_until(|| logs_contain("Could not move the debug recording to the public folder"));
    let private = [FIRST, &segments[0], &segments[1]];
    assert_eq!(private_names(&folders), private);
    // The debug file comes last, so the public recording never appears without its audio.
    assert!(!folders.public_names().contains(&FIRST.to_owned()));
    let recordings = assert_ok!(list_recordings(&folders.folders));
    assert_eq!(recordings.len(), 1);
    assert_eq!(recordings[0].audio, segments);
}

#[test]
#[traced_test]
fn recording_moves_when_its_last_audio_file_closes() {
    let folders = PhoneFolders::new();
    let preferences = assert_ok!(tempfile::tempdir());
    let preference = preferences.path().join("audio.json");
    assert_ok!(json_file::write(&preference, &AudioMode::On));
    let (recorder, starts) = recorder_in(folders.folders.clone(), preferences.path(), true);
    recorder.start();
    let (segment, _) = assert_ok!(starts.recv_timeout(Duration::from_secs(5)));
    folders.write_private(&segment, "audio");

    // The microphone does not stop in time.
    assert_ok!(recorder.stop().blocking_recv());
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(private_names(&folders).len(), 2);
    assert!(folders.public_names().is_empty());

    assert_ok!(recorder.commands.send(event(segment, AudioState::Stopped)));
    wait_until(|| private_names(&folders).is_empty());
    assert_eq!(folders.public_names().len(), 2);
}

#[test]
fn audio_limit_counts_the_recordings_in_both_folders() {
    let folders = PhoneFolders::new();
    folders.write_public(FIRST, "1234");
    folders.write_public(&format!("{FIRST}.1.flac"), "audio");
    folders.write_public(SECOND, "no audio");
    let preferences = assert_ok!(tempfile::tempdir());
    let preference = preferences.path().join("audio.json");
    assert_ok!(json_file::write(&preference, &AudioMode::On));
    let (recorder, starts) = recorder_in(folders.folders.clone(), preferences.path(), false);

    recorder.start();
    let (_, bytes) = assert_ok!(starts.recv_timeout(Duration::from_secs(5)));
    assert_eq!(bytes, 9);
    assert_ok!(recorder.stop().blocking_recv());
}

#[test]
fn retention_counts_both_folders_and_keeps_the_audio() {
    let folders = PhoneFolders::new();
    let with_audio = "2026-12-09T09-00-00Z.pcapng.gz";
    folders.write_private(with_audio, "1234");
    // A crash can separate the files of a recording.
    folders.write_public(&format!("{with_audio}.1.flac"), "audio");
    folders.write_public(FIRST, "1234");
    folders.write_private(SECOND, "1234");

    remove_old_recordings(&folders.folders, 8);
    assert!(folders.public_names().contains(&FIRST.to_owned()));
    remove_old_recordings(&folders.folders, 7);
    assert!(!folders.public_names().contains(&FIRST.to_owned()));
    remove_old_recordings(&folders.folders, 0);

    assert_eq!(private_names(&folders), [with_audio]);
    assert_eq!(folders.public_names(), [format!("{with_audio}.1.flac")]);
}

#[test]
#[traced_test]
fn retention_removes_nothing_when_the_audio_can_be_in_the_other_folder() {
    let folders = PhoneFolders::new();
    folders.write_private(FIRST, "1234");
    folders.set_mounted(false);

    remove_old_recordings(&folders.folders, 0);

    assert_eq!(private_names(&folders), [FIRST]);
    assert!(logs_contain("Could not list the debug recordings"));
}

#[test]
fn replay_reads_a_recording_during_its_move() {
    let folders = PhoneFolders::new();
    folders.write_private(FIRST, "1234");

    let _move = assert_ok!(folders.folders.lock_shared(FIRST));

    assert_ok!(read_recording(&folders.folders, FIRST));
    assert_err!(delete_recording(&folders.folders, FIRST));
}

#[test]
fn share_finds_a_moved_recording_and_its_audio() {
    let folders = PhoneFolders::new();
    let segment = format!("{FIRST}.1.flac");
    folders.write_public(FIRST, "1234");
    folders.write_public(&segment, "audio");

    let paths = |include_audio| recording_paths(&folders.folders, FIRST, include_audio);
    let recording = folders.public_path(FIRST);
    assert_eq!(assert_ok!(paths(false)), [&*recording]);
    assert_eq!(
        assert_ok!(paths(true)),
        [recording, folders.public_path(&segment)]
    );
}

#[test]
fn new_recording_does_not_get_the_name_of_a_moved_one() {
    let folders = PhoneFolders::new();
    let recorder = recorder(&folders);
    let start = || Command::Start {
        utc: time::macros::datetime!(2026-12-09 10:00 UTC),
        started_at: Duration::ZERO,
    };
    assert_ok!(recorder.commands.send(start()));
    assert_ok!(recorder.stop().blocking_recv());
    wait_until(|| folders.public_names() == [FIRST] && private_names(&folders).is_empty());

    assert_ok!(recorder.commands.send(start()));
    assert_ok!(recorder.stop().blocking_recv());
    let second = "2026-12-09T10-00-00Z-1.pcapng.gz";
    wait_until(|| folders.public_names() == [second, FIRST]);
}

#[test]
fn deletion_removes_the_recording_from_both_folders() {
    let folders = PhoneFolders::new();
    let segment = format!("{FIRST}.1.flac");
    folders.write_private(FIRST, "1234");
    folders.write_public(FIRST, "1234");
    folders.write_public(&segment, "audio");
    folders.write_public(SECOND, "1234");
    let recordings = assert_ok!(list_recordings(&folders.folders));
    assert_eq!(recordings[1].size, 9);

    assert_ok!(delete_recording(&folders.folders, FIRST));

    assert!(private_names(&folders).is_empty());
    assert_eq!(folders.public_names(), [SECOND]);
    assert_eq!(folders.revoked(), [&*segment, FIRST]);
}

#[test]
fn large_public_recording_is_listed_but_not_read() {
    let folders = PhoneFolders::new();
    folders.write_public(FIRST, "");
    let file = fs::File::options()
        .write(true)
        .open(folders.public_path(FIRST));
    assert_ok!(file.and_then(|file| file.set_len(super::super::PUBLIC_SIZE_LIMIT + 1)));

    assert_eq!(assert_ok!(list_recordings(&folders.folders)).len(), 1);
    assert_err!(read_recording(&folders.folders, FIRST));
}
