use super::*;
use claims::{assert_err, assert_ok, assert_ok_eq, assert_some, assert_some_eq};
use flate2::read::GzDecoder;
use pcap_file::pcapng::blocks::interface_description::InterfaceDescriptionOption;
use pcap_file::pcapng::{Block, PcapNgReader};
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::Path;
use tracing_test::traced_test;
use updraft_core::{AirspaceState, ChangeSetting, Settings, SettingsSnapshot};

fn tcp() -> ConnectionSpec {
    ConnectionSpec::Tcp {
        host: "192.168.1.1".to_owned(),
        port: 4353,
    }
}

fn bluetooth() -> ConnectionSpec {
    ConnectionSpec::BluetoothSpp {
        address: "00:11:22:33:44:55".to_owned(),
        service_uuid: updraft_core::STANDARD_SPP_SERVICE_UUID,
    }
}

fn recorder(directory: &Path) -> DebugRecorder {
    assert_ok!(DebugRecorder::spawn(
        directory.into(),
        "Updraft 1.2.3".to_owned()
    ))
}

/// Returns a recorder that tries again soon after an error.
fn retrying_recorder(directory: &Path) -> DebugRecorder {
    assert_ok!(DebugRecorder::spawn_with_intervals(
        directory.into(),
        "Updraft 1.2.3".to_owned(),
        FLUSH_INTERVAL,
        Duration::from_millis(50),
    ))
}

fn stop(recorder: &DebugRecorder) {
    assert_ok!(recorder.stop().blocking_recv());
}

pub(crate) fn recording_names(directory: &Path) -> Vec<String> {
    let mut names: Vec<_> = assert_ok!(std::fs::read_dir(directory))
        .map(|entry| assert_ok!(entry).file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// Decompresses a gzip member, also one without a trailer.
fn decompress(path: &Path) -> Vec<u8> {
    let compressed = assert_ok!(std::fs::read(path));
    let mut decoder = GzDecoder::new(compressed.as_slice());
    let mut pcapng = Vec::new();
    let mut buffer = [0; 1024];
    loop {
        match decoder.read(&mut buffer) {
            Ok(0) => return pcapng,
            Ok(read) => pcapng.extend_from_slice(&buffer[..read]),
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return pcapng,
            Err(error) => panic!("debug recording cannot be decompressed: {error}"),
        }
    }
}

/// Describes the interfaces and packets of a debug recording, one per line.
///
/// Packet times are relative to the first packet, because the file starts at
/// the current UTC.
pub(crate) fn summarize(path: &Path) -> String {
    let pcapng = decompress(path);
    let mut reader = assert_ok!(PcapNgReader::new(pcapng.as_slice()));
    let mut summary = String::new();
    let mut first_packet = None;
    while let Some(block) = reader.next_block() {
        match assert_ok!(block).0 {
            Block::InterfaceDescription(interface) => {
                for option in &interface.options {
                    if let InterfaceDescriptionOption::IfDescription(text) = option {
                        writeln!(summary, "interface {text}").unwrap();
                    }
                }
            }
            Block::EnhancedPacket(packet) => {
                let first = *first_packet.get_or_insert(packet.timestamp);
                let name_len = usize::from(u16::from_be_bytes([packet.data[2], packet.data[3]]));
                let name = &packet.data[4..4 + name_len];
                let dissector = String::from_utf8_lossy(name)
                    .trim_end_matches('\0')
                    .to_owned();
                let data = &packet.data[4 + name_len + 4..];
                writeln!(
                    summary,
                    "packet interface={} dissector={dissector} after={:?} data={:?}",
                    packet.interface_id,
                    packet.timestamp - first,
                    String::from_utf8_lossy(data),
                )
                .unwrap();
            }
            block => panic!("unexpected block: {block:?}"),
        }
    }
    summary
}

#[test]
fn recording_contains_open_sources_and_their_packets() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());
    let tcp = recorder.external_device(&tcp(), 0);
    tcp.record(b"before start");

    recorder.start();
    let bluetooth = recorder.external_device(&bluetooth(), 1);
    let now = monotonic_now();
    tcp.record_at(now, b"$GPGGA,1");
    bluetooth.record_at(now + Duration::from_micros(1_500), b"$PFLAU,0");
    tcp.record_at(now + Duration::from_secs(2), b"$GPGGA,2");
    stop(&recorder);
    tcp.record(b"after stop");
    stop(&recorder);

    let names = recording_names(directory.path());
    assert_eq!(names.len(), 1);
    insta::assert_snapshot!(summarize(&directory.path().join(&names[0])), @r#"
    interface {"position":0,"transport":"tcp"}
    interface {"position":1,"transport":"bluetooth"}
    packet interface=0 dissector=nmea0183_stream after=0ns data="$GPGGA,1"
    packet interface=1 dissector=nmea0183_stream after=1.5ms data="$PFLAU,0"
    packet interface=0 dissector=nmea0183_stream after=2s data="$GPGGA,2"
    "#);
}

#[test]
fn internal_gps_packets_use_the_json_dissector() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());
    let gps = recorder.internal_gps();
    let tcp = recorder.external_device(&tcp(), 0);

    recorder.start();
    let now = monotonic_now();
    gps.record_at(now, br#"{"latitudeDegrees":50.823}"#);
    tcp.record_at(now + Duration::from_secs(1), b"$GPGGA,1");
    stop(&recorder);

    let names = recording_names(directory.path());
    assert_eq!(names.len(), 1);
    insta::assert_snapshot!(summarize(&directory.path().join(&names[0])), @r#"
    interface {"sensor":"gps","transport":"internal"}
    interface {"position":0,"transport":"tcp"}
    packet interface=0 dissector=json after=0ns data="{\"latitudeDegrees\":50.823}"
    packet interface=1 dissector=nmea0183_stream after=1s data="$GPGGA,1"
    "#);
}

#[test]
fn each_start_writes_a_new_file_with_the_open_sources() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());
    let tcp = recorder.external_device(&tcp(), 0);
    let bluetooth = recorder.external_device(&bluetooth(), 1);

    recorder.start();
    stop(&recorder);
    drop(bluetooth);
    recorder.start();
    tcp.record(b"second");
    stop(&recorder);

    let mut names = recording_names(directory.path());
    assert_eq!(names.len(), 2);
    names.sort_by_key(|name| recording_order(name));
    let summaries: Vec<_> = names
        .iter()
        .map(|name| summarize(&directory.path().join(name)))
        .collect();
    insta::assert_debug_snapshot!(summaries, @r#"
    [
        "interface {\"position\":0,\"transport\":\"tcp\"}\ninterface {\"position\":1,\"transport\":\"bluetooth\"}\n",
        "interface {\"position\":0,\"transport\":\"tcp\"}\npacket interface=0 dissector=nmea0183_stream after=0ns data=\"second\"\n",
    ]
    "#);
}

#[test]
fn file_names_contain_the_utc_start_time_and_are_unique() {
    let directory = assert_ok!(tempfile::tempdir());
    let start = OffsetDateTime::new_utc(
        time::macros::date!(2026 - 12 - 09),
        time::macros::time!(14:03:27.5),
    );

    let first = assert_ok!(create_recording_file(&directory.path().into(), start));
    let second = assert_ok!(create_recording_file(&directory.path().into(), start));

    assert_eq!(
        first.1.file_name().unwrap(),
        "2026-12-09T14-03-27Z.pcapng.gz"
    );
    assert_eq!(
        second.1.file_name().unwrap(),
        "2026-12-09T14-03-27Z-1.pcapng.gz"
    );
}

#[test]
#[traced_test]
fn a_file_that_cannot_be_created_stops_the_recording_until_the_next_start() {
    let parent = assert_ok!(tempfile::tempdir());
    let directory = parent.path().join("debug-recordings");
    assert_ok!(std::fs::write(&directory, b"not a directory"));
    let recorder = recorder(&directory);
    let tcp = recorder.external_device(&tcp(), 0);

    recorder.start();
    tcp.record(b"lost");
    stop(&recorder);
    assert!(!recorder.is_active());
    assert!(logs_contain("Could not start the debug recording"));

    assert_ok!(std::fs::remove_file(&directory));
    recorder.start();
    assert!(recorder.is_active());
    tcp.record(b"kept");
    stop(&recorder);

    let names = recording_names(&directory);
    assert_eq!(names.len(), 1);
    assert!(summarize(&directory.join(&names[0])).contains(r#"data="kept""#));
}

#[test]
fn recording_is_flushed_while_it_runs() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = assert_ok!(DebugRecorder::spawn_with_intervals(
        directory.path().into(),
        "Updraft".to_owned(),
        Duration::from_millis(10),
        RETRY_INTERVAL,
    ));
    let tcp = recorder.external_device(&tcp(), 0);
    recorder.start();
    tcp.record(b"flushed");

    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let names = recording_names(directory.path());
        if let [name] = names.as_slice()
            && decompress(&directory.path().join(name))
                .windows(b"flushed".len())
                .any(|window| window == b"flushed")
        {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "packet was not flushed"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    stop(&recorder);
}

#[test]
fn stop_without_recording_completes() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());

    assert_ok_eq!(recorder.stop().blocking_recv(), ());
    assert_eq!(recording_names(directory.path()), Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_setting_starts_and_stops_the_recording() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());
    let snapshot = SettingsSnapshot {
        settings: Settings {
            developer_mode: true,
            debug_recording: true,
            ..Settings::default()
        },
        ..SettingsSnapshot::default()
    };
    let driver = crate::test_support::spawn_driver(snapshot, AirspaceState::default());

    recorder.follow_setting(&driver);
    let disable = ChangeSetting::DebugRecording { enabled: false };
    assert_ok!(driver.send(disable).await);
    let enable = ChangeSetting::DebugRecording { enabled: true };
    assert_ok!(driver.send(enable).await);
    assert_ok!(driver.send(disable).await);
    assert_ok!(recorder.stop().await);

    let names = recording_names(directory.path());
    assert_eq!(names.len(), 2);
    for name in names {
        let pcapng = decompress(&directory.path().join(name));
        assert_ok!(PcapNgReader::new(pcapng.as_slice()));
    }
}

/// Waits until the worker has handled all earlier commands.
///
/// The command has no effect, because the recorder has no microphone.
async fn wait_for_worker(recorder: &DebugRecorder) {
    let (done, handled) = oneshot::channel();
    assert_ok!(
        recorder
            .commands
            .send(Command::SetAudio(audio::AudioMode::Off, done))
    );
    assert_err!(assert_ok!(handled.await));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_recording_runs_only_in_developer_mode() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());
    let snapshot = SettingsSnapshot {
        settings: Settings {
            debug_recording: true,
            ..Settings::default()
        },
        ..SettingsSnapshot::default()
    };
    let driver = crate::test_support::spawn_driver(snapshot, AirspaceState::default());
    recorder.follow_setting(&driver);

    let developer_mode = |enabled| ChangeSetting::DeveloperMode { enabled };
    let debug_recording = |enabled| ChangeSetting::DebugRecording { enabled };
    for (change, active) in [
        (developer_mode(false), false),
        (debug_recording(false), false),
        (debug_recording(true), false),
        (developer_mode(true), true),
        (developer_mode(false), false),
        (developer_mode(true), true),
        (debug_recording(false), false),
    ] {
        assert_ok!(driver.send(change).await);
        wait_for_worker(&recorder).await;
        assert_eq!(recorder.is_active(), active, "after {change:?}");
    }

    assert_eq!(recording_names(directory.path()).len(), 2);
}

fn write_recording(directory: &Path, name: &str, bytes: usize) {
    assert_ok!(std::fs::write(directory.join(name), vec![0; bytes]));
}

#[test]
fn retention_keeps_recordings_up_to_the_limit() {
    let directory = assert_ok!(tempfile::tempdir());
    write_recording(directory.path(), "2026-12-09T10-00-00Z.pcapng.gz", 3);
    write_recording(directory.path(), "2026-12-09T11-00-00Z.pcapng.gz", 3);

    remove_old_recordings(&directory.path().into(), 6);

    assert_eq!(recording_names(directory.path()).len(), 2);
}

#[test]
fn retention_removes_the_oldest_recordings_above_the_limit() {
    let directory = assert_ok!(tempfile::tempdir());
    write_recording(directory.path(), "2026-12-09T11-00-00Z.pcapng.gz", 3);
    write_recording(directory.path(), "2026-12-09T10-00-00Z-1.pcapng.gz", 3);
    write_recording(directory.path(), "2026-12-09T10-00-00Z.pcapng.gz", 3);
    write_recording(directory.path(), "2026-12-09T12-00-00Z.pcapng.gz", 3);
    write_recording(directory.path(), "unrelated.txt", 100);

    remove_old_recordings(&directory.path().into(), 7);

    assert_eq!(
        recording_names(directory.path()),
        [
            "2026-12-09T11-00-00Z.pcapng.gz",
            "2026-12-09T12-00-00Z.pcapng.gz",
            "unrelated.txt",
        ]
    );
}

#[test]
fn retention_keeps_a_recording_that_is_being_written() {
    let directory = assert_ok!(tempfile::tempdir());
    let start = OffsetDateTime::new_utc(
        time::macros::date!(2026 - 12 - 09),
        time::macros::time!(10:00),
    );
    let (_locked, _) = assert_ok!(create_recording_file(&directory.path().into(), start));
    write_recording(directory.path(), "2026-12-09T11-00-00Z.pcapng.gz", 3);
    write_recording(directory.path(), "2026-12-09T12-00-00Z.pcapng.gz", 3);

    remove_old_recordings(&directory.path().into(), 0);

    assert_eq!(
        recording_names(directory.path()),
        ["2026-12-09T10-00-00Z.pcapng.gz"]
    );
}

#[test]
fn retention_accepts_a_missing_directory() {
    let parent = assert_ok!(tempfile::tempdir());

    remove_old_recordings(&parent.path().join("missing").as_path().into(), 0);
}

#[tokio::test]
async fn stop_before_exit_waits_until_the_file_is_closed() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());
    recorder.start();

    assert!(recorder.stop_within(Duration::from_secs(5)).await);
    let names = recording_names(directory.path());
    let mut pcapng = Vec::new();
    let compressed = assert_ok!(std::fs::read(directory.path().join(&names[0])));
    assert_ok!(GzDecoder::new(compressed.as_slice()).read_to_end(&mut pcapng));
}

#[tokio::test]
#[traced_test]
async fn stop_before_exit_gives_up_when_the_worker_does_not_respond() {
    let (commands, _unread) = mpsc::channel();
    let recorder = DebugRecorder {
        commands,
        active: Arc::default(),
        next_source: Arc::default(),
        status: watch::channel(DebugRecordingStatus::default()).1,
        folders: Path::new("debug-recordings").into(),
    };

    assert!(!recorder.stop_within(Duration::from_millis(10)).await);
    assert!(logs_contain(
        "Debug recording did not close before the exit"
    ));
}

async fn next_status(
    status: &mut tokio::sync::watch::Receiver<DebugRecordingStatus>,
) -> DebugRecordingStatus {
    let changed = tokio::time::timeout(Duration::from_secs(5), status.changed()).await;
    assert_ok!(assert_ok!(changed));
    status.borrow_and_update().clone()
}

#[tokio::test]
async fn status_names_the_file_that_is_being_written() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());
    let mut status = recorder.status();
    assert_eq!(*status.borrow_and_update(), DebugRecordingStatus::default());

    recorder.start();
    let started = next_status(&mut status).await;
    assert_ok!(recorder.stop().await);
    let stopped = next_status(&mut status).await;

    let names = recording_names(directory.path());
    assert_eq!(names.len(), 1);
    let expected = DebugRecordingStatus {
        active_file: Some(names[0].clone()),
        audio: None,
        last_error: None,
    };
    assert_eq!(started, expected);
    assert_eq!(stopped, DebugRecordingStatus::default());
}

#[tokio::test]
#[traced_test]
async fn status_shows_a_start_error_until_the_stop() {
    let parent = assert_ok!(tempfile::tempdir());
    let directory = parent.path().join("debug-recordings");
    assert_ok!(std::fs::write(&directory, b"not a directory"));
    let cause = assert_err!(std::fs::create_dir_all(&directory));
    let recorder = recorder(&directory);
    let mut status = recorder.status();

    recorder.start();
    let failed = next_status(&mut status).await;
    assert_ok!(recorder.stop().await);
    let stopped = next_status(&mut status).await;
    assert_ok!(std::fs::remove_file(&directory));
    recorder.start();
    let started = next_status(&mut status).await;
    assert_ok!(recorder.stop().await);

    assert_eq!(failed.active_file, None);
    let expected = format!("I/O error during writing: {cause}");
    assert_some_eq!(&failed.last_error, &expected);
    assert!(logs_contain(&expected));
    assert_eq!(stopped, DebugRecordingStatus::default());
    assert_some!(started.active_file);
    assert_eq!(started.last_error, None);
}

#[tokio::test]
#[traced_test]
async fn a_failed_start_is_tried_again() {
    let parent = assert_ok!(tempfile::tempdir());
    let directory = parent.path().join("debug-recordings");
    assert_ok!(std::fs::write(&directory, b"not a directory"));
    let recorder = retrying_recorder(&directory);
    let tcp = recorder.external_device(&tcp(), 0);
    let mut status = recorder.status();

    recorder.start();
    assert_some!(next_status(&mut status).await.last_error);
    // Several attempts fail before the directory becomes available.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_ok!(std::fs::remove_file(&directory));
    let started = next_status(&mut status).await;
    tcp.record(b"kept");
    assert_ok!(recorder.stop().await);

    assert_eq!(started.last_error, None);
    let name = assert_some!(started.active_file);
    assert!(summarize(&directory.join(name)).contains(r#"data="kept""#));
    logs_assert(|lines| {
        let message = "Could not start the debug recording";
        match lines.iter().filter(|line| line.contains(message)).count() {
            1 => Ok(()),
            count => Err(format!("{count} warnings for the same error")),
        }
    });
}

#[tokio::test]
#[traced_test]
async fn a_write_error_starts_a_new_file() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = retrying_recorder(directory.path());
    let tcp = recorder.external_device(&tcp(), 0);
    let mut status = recorder.status();

    recorder.start();
    let first = next_status(&mut status).await;
    tcp.record(b"before");
    // The writer rejects a timestamp that does not fit into 64 bits of microseconds.
    tcp.record_at(Duration::from_secs(u64::MAX / 2), b"invalid");
    let restarted = status
        .wait_for(|status| status.active_file.is_some() && status.active_file != first.active_file);
    let restarted = tokio::time::timeout(Duration::from_secs(5), restarted).await;
    let second = assert_ok!(assert_ok!(restarted)).clone();
    tcp.record(b"after");
    assert_ok!(recorder.stop().await);

    assert!(logs_contain("Could not write the debug recording"));
    assert_eq!(second.last_error, None);
    let first = summarize(&directory.path().join(assert_some!(first.active_file)));
    let second = summarize(&directory.path().join(assert_some!(second.active_file)));
    assert!(first.contains(r#"data="before""#));
    assert!(second.contains(r#"data="after""#));
}

#[tokio::test]
#[traced_test]
async fn stop_ends_the_attempts_to_start() {
    let parent = assert_ok!(tempfile::tempdir());
    let directory = parent.path().join("debug-recordings");
    assert_ok!(std::fs::write(&directory, b"not a directory"));
    let recorder = retrying_recorder(&directory);
    let mut status = recorder.status();

    recorder.start();
    assert_some!(next_status(&mut status).await.last_error);
    assert_ok!(recorder.stop().await);
    assert_ok!(std::fs::remove_file(&directory));
    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(!recorder.is_active());
    assert!(!directory.exists());
}

#[tokio::test]
#[traced_test]
async fn a_failed_start_leaves_no_file() {
    let directory = assert_ok!(tempfile::tempdir());
    let recorder = recorder(directory.path());
    let mut status = recorder.status();
    // The length of a pcapng option has 16 bits, so the file cannot contain this description.
    let _source = recorder.source("x".repeat(70_000), Dissector::Json);

    recorder.start();
    let failed = next_status(&mut status).await;
    assert_ok!(recorder.stop().await);

    assert!(logs_contain("Could not start the debug recording"));
    assert_some!(failed.last_error);
    assert_eq!(recording_names(directory.path()), Vec::<String>::new());
}

#[test]
fn list_contains_the_recordings_newest_first() {
    let directory = assert_ok!(tempfile::tempdir());
    write_recording(directory.path(), "2026-12-09T14-03-27Z.pcapng.gz", 3);
    write_recording(directory.path(), "2026-12-10T08-00-00Z.pcapng.gz", 5);
    write_recording(directory.path(), "2026-12-10T08-00-00Z-1.pcapng.gz", 7);
    write_recording(directory.path(), "notes.txt", 11);

    insta::assert_json_snapshot!(assert_ok!(list_recordings(&directory.path().into())), @r#"
    [
      {
        "name": "2026-12-10T08-00-00Z-1.pcapng.gz",
        "startedAt": 1796889600000,
        "size": 7
      },
      {
        "name": "2026-12-10T08-00-00Z.pcapng.gz",
        "startedAt": 1796889600000,
        "size": 5
      },
      {
        "name": "2026-12-09T14-03-27Z.pcapng.gz",
        "startedAt": 1796825007000,
        "size": 3
      }
    ]
    "#);
}

#[test]
fn list_of_a_missing_directory_is_empty() {
    let directory = assert_ok!(tempfile::tempdir());

    let recordings = assert_ok!(list_recordings(
        &directory.path().join("missing").as_path().into()
    ));

    assert_eq!(recordings, []);
}

#[test]
fn delete_removes_a_recording() {
    let directory = assert_ok!(tempfile::tempdir());
    write_recording(directory.path(), "2026-12-09T14-03-27Z.pcapng.gz", 3);
    write_recording(directory.path(), "2026-12-10T08-00-00Z.pcapng.gz", 5);

    assert_ok!(delete_recording(
        &directory.path().into(),
        "2026-12-09T14-03-27Z.pcapng.gz"
    ));

    let names = recording_names(directory.path());
    assert_eq!(names, ["2026-12-10T08-00-00Z.pcapng.gz"]);
}

#[test]
fn delete_keeps_a_recording_that_is_being_written() {
    let directory = assert_ok!(tempfile::tempdir());
    let start = OffsetDateTime::new_utc(
        time::macros::date!(2026 - 12 - 09),
        time::macros::time!(14:03:27),
    );
    let (_file, path) = assert_ok!(create_recording_file(&directory.path().into(), start));
    let name = path.file_name().unwrap().to_str().unwrap();

    std::assert_matches!(
        delete_recording(&directory.path().into(), name),
        Err(RecordingFileError::BeingWritten)
    );
    assert_eq!(recording_names(directory.path()), [name]);
}

#[test]
fn delete_rejects_other_files() {
    let parent = assert_ok!(tempfile::tempdir());
    let directory = parent.path().join("debug-recordings");
    assert_ok!(std::fs::create_dir(&directory));
    write_recording(parent.path(), "2026-12-09T14-03-27Z.pcapng.gz", 3);

    for name in ["../2026-12-09T14-03-27Z.pcapng.gz", "notes.txt"] {
        std::assert_matches!(
            delete_recording(&directory.as_path().into(), name),
            Err(RecordingFileError::UnknownFile)
        );
    }
    assert_eq!(
        recording_names(parent.path()),
        ["2026-12-09T14-03-27Z.pcapng.gz", "debug-recordings"]
    );
}

#[test]
fn read_returns_the_content_of_a_closed_recording() {
    let directory = assert_ok!(tempfile::tempdir());
    let name = "2026-12-09T14-03-27Z.pcapng.gz";
    write_recording(directory.path(), name, 3);

    let content = read_recording(&directory.path().into(), name);

    assert_eq!(assert_ok!(content), [0; 3]);
}

#[test]
fn read_rejects_a_recording_that_is_being_written() {
    let directory = assert_ok!(tempfile::tempdir());
    let start = OffsetDateTime::new_utc(
        time::macros::date!(2026 - 12 - 09),
        time::macros::time!(14:03:27),
    );
    let (_file, path) = assert_ok!(create_recording_file(&directory.path().into(), start));
    let name = path.file_name().unwrap().to_str().unwrap();

    std::assert_matches!(
        read_recording(&directory.path().into(), name),
        Err(RecordingFileError::BeingWritten)
    );
}

#[test]
fn read_rejects_other_files() {
    let parent = assert_ok!(tempfile::tempdir());
    let directory = parent.path().join("debug-recordings");
    write_recording(parent.path(), "2026-12-09T14-03-27Z.pcapng.gz", 3);

    std::assert_matches!(
        read_recording(
            &directory.as_path().into(),
            "../2026-12-09T14-03-27Z.pcapng.gz"
        ),
        Err(RecordingFileError::UnknownFile)
    );
}

#[test]
fn cleanup_and_sharing_preserve_audio_groups() {
    let temp = assert_ok!(tempfile::tempdir());
    let dir = temp.path();
    let name = "2026-12-09T14-03-27Z.pcapng.gz";
    let segment = format!("{name}.2.flac");
    let partial = format!("{name}.10.flac.part");
    let unrelated = format!("{name}.notes.flac");
    write_recording(dir, name, 5);
    write_recording(dir, &segment, 7);
    write_recording(dir, &partial, 11);
    write_recording(dir, &unrelated, 13);
    write_recording(dir, "2026-12-09T14-03-27Z-1.pcapng.gz", 17);

    remove_old_recordings(&dir.into(), 0);
    let files = assert_ok!(list_recordings(&dir.into()));
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].size, 23);
    assert_eq!(
        assert_ok!(recording_paths(&dir.into(), name, false)),
        [dir.join(name)]
    );
    assert_eq!(
        assert_ok!(recording_paths(&dir.into(), name, true)),
        [dir.join(name), dir.join(segment), dir.join(partial)]
    );

    assert_ok!(delete_recording(&dir.into(), name));
    assert_eq!(recording_names(dir), [unrelated]);
}

#[test]
fn an_interrupted_first_segment_protects_the_entire_group() {
    let temp = assert_ok!(tempfile::tempdir());
    let dir = temp.path();
    let name = "2026-12-09T14-03-27Z.pcapng.gz";
    write_recording(dir, name, 1);
    write_recording(dir, &format!("{name}.1.flac.part"), 0);
    remove_old_recordings(&dir.into(), 0);
    assert_eq!(recording_names(dir).len(), 2);
    let file = assert_ok!(File::open(dir.join(name)));
    assert_ok!(file.lock());
    std::assert_matches!(
        delete_recording(&dir.into(), name),
        Err(RecordingFileError::BeingWritten)
    );
    assert_eq!(recording_names(dir).len(), 2);
}
