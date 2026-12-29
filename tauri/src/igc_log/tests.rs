use super::*;
use crate::driver::{Callbacks, Driver, StoredState};
use crate::test_support::modes;
use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};
use std::assert_matches;
use std::ops::Range;
use std::time::SystemTime;
use tracing_test::traced_test;
use updraft_core::{
    AddExternalDevice, Bytes, ChangeTask, ConnectionSpec, Core, Effect, EnableIgcLog,
    ExternalDeviceId, Input, NavigationTarget, SettingsSnapshot, StopIgcLog, TaskCommand, TaskId,
    TaskPoint, TaskRules, Tick, Timestamp,
};
use updraft_replay::Replay;

const PATIENCE: Duration = Duration::from_secs(5);
pub(crate) const FIRST: &str = "2026-01-01-XUP-K7M2QX-01.igc";
pub(super) const SECOND: &str = "2026-01-01-XUP-K7M2QX-02.igc";

fn recorder() -> IgcRecorder {
    IgcRecorder {
        serial_id: assert_ok!(IgcSerialId::try_from("K7M2QX".to_owned())),
        app_version: "1.2.3".to_owned(),
        source: IgcSource::Navigation,
    }
}

/// Returns the input that enables the IGC log without an open file.
pub(crate) fn new_igc_log() -> EnableIgcLog {
    EnableIgcLog {
        recorder: recorder(),
        last_log: None,
    }
}

/// Returns a writer without an open file.
pub(crate) fn new_writer(directory: PathBuf) -> IgcLogWriter {
    assert_ok!(IgcLogWriter::spawn(directory, None, None, SYNC_INTERVAL))
}

/// Returns the sentences of a glider in flight, one element for each second after 12:00:00.
pub(crate) fn sentences(seconds: u32) -> impl Iterator<Item = String> {
    (0..seconds).map(|second| sentences_at(second, f64::from(second) * 0.02))
}

/// Returns the sentences of a fix at a position in minutes north of 50°.
fn sentences_at(second: u32, north: f64) -> String {
    let time = format!("12{:02}{:02}.00", second / 60, second % 60);
    let position = format!("50{north:06.3},N,00611.160,E");
    format!(
        "$GPRMC,{time},A,{position},,,010126,,,A\r\n\
         $GPGGA,{time},{position},1,08,1.0,1000.0,M,,M,,\r\n"
    )
}

/// Applies an input at a time in seconds, and returns the writes of the core.
fn writes(core: &mut Core, input: impl Input, seconds: u64) -> Vec<IgcLogWrite> {
    let effects = core.apply(input, Timestamp::from_millis(seconds * 1_000));
    let effects = effects.effects.into_iter();
    let writes = effects.filter_map(|effect| match effect {
        Effect::IgcLog(write) => Some(write),
        _ => None,
    });
    writes.collect()
}

/// Returns the writes of the core for a flight of 1 minute that ends with a long pause. The core has
/// a task with two points.
pub(super) fn flight() -> Vec<IgcLogWrite> {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(new_igc_log(), Timestamp::default());
    let points = [(0, "Aérodrome"), (1, "Finish")].map(|(id, name)| {
        let target = NavigationTarget::Waypoint {
            name: name.to_owned(),
            latitude_degrees: 50.,
            longitude_degrees: 6.,
            elevation_meters: 0.,
        };
        TaskPoint::new(id, target)
    });
    let points = points.into();
    let rules = TaskRules::default();
    let change = ChangeTask::new(TaskId::default(), TaskCommand::Edit { points, rules });
    assert_ok!(core.apply(change, Timestamp::default()).response);
    let device = AddExternalDevice::new(ConnectionSpec::tcp("127.0.0.1", 4353));
    let device = core.apply(device, Timestamp::default()).response;
    let mut flight = Vec::new();
    for (second, data) in (0..).zip(sentences(60)) {
        flight.extend(writes(&mut core, Bytes::new(device, data), second));
    }
    flight.extend(writes(&mut core, Tick, 4 * 3_600));
    assert_matches!(flight[0], IgcLogWrite::Start(_));
    assert_eq!(flight.last(), Some(&IgcLogWrite::End));
    flight
}

/// Returns the complete text of [`flight()`] for a new folder.
pub(crate) fn flight_text() -> String {
    let texts = flight().into_iter().map(|write| match write {
        IgcLogWrite::Start(start) => assert_some!(start.file([], None)).text,
        IgcLogWrite::Append(text) => text,
        IgcLogWrite::End => String::new(),
    });
    texts.collect()
}

fn flight_start() -> IgcLogStart {
    match flight().remove(0) {
        IgcLogWrite::Start(start) => *start,
        write => panic!("a flight should begin with a start, got {write:?}"),
    }
}

pub(super) fn read(directory: &Path, name: &str) -> String {
    assert_ok!(std::fs::read_to_string(directory.join(name)))
}

pub(super) fn names(directory: &Path) -> Vec<String> {
    let mut names = assert_ok!(file_names(directory));
    names.sort();
    names
}

pub(super) fn wait_until(condition: impl Fn() -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !condition() {
        assert!(
            Instant::now() < deadline,
            "the condition should become true"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn app_version_has_the_commit_once() {
    let context = crate::context::<tauri::test::MockRuntime>();
    let mut package = context.package_info().clone();
    for (version, commit, expected) in [
        ("1.2.3", None, "1.2.3"),
        ("1.2.3", Some("76b4eacf"), "1.2.3+76b4eacf"),
        (
            "0.0.0-nightly.20261222+76b4eac",
            Some("76b4eacf"),
            "0.0.0-nightly.20261222+76b4eac",
        ),
    ] {
        package.version = assert_ok!(version.parse());
        assert_eq!(version_with_commit(&package, commit), expected);
    }
}

#[tokio::test]
async fn each_flight_gets_a_file_with_its_text() {
    let directory = assert_ok!(tempfile::tempdir());
    let directory = directory.path().join("igc-logs");
    let writer = assert_ok!(IgcLogWriter::spawn(
        directory.clone(),
        None,
        None,
        SYNC_INTERVAL
    ));
    for write in flight().into_iter().chain(flight()) {
        writer.write(write);
    }
    writer.flush_before_exit().await;

    assert_eq!(names(&directory), [FIRST, SECOND]);
    assert_eq!(read(&directory, FIRST), flight_text());
    let second = flight_text().replace("DATE:010126,01", "DATE:010126,02");
    assert_eq!(read(&directory, SECOND), second);
}

#[test]
fn open_file_already_has_each_line() {
    let directory = assert_ok!(tempfile::tempdir());
    let writer = IgcLogWriter::spawn(directory.path().to_owned(), None, None, SYNC_INTERVAL);
    let writer = assert_ok!(writer);
    let mut writes = flight();
    writes.truncate(10);
    for write in writes {
        writer.write(write);
    }

    let lines = |text: &str| text.lines().filter(|line| line.starts_with('B')).count();
    let path = directory.path().join(FIRST);
    let expected = lines(&assert_some!(flight_start().file([], None)).text) + 9;
    wait_until(|| std::fs::read_to_string(&path).is_ok_and(|text| lines(&text) == expected));
}

#[test]
fn existing_files_are_never_overwritten() {
    let directory = assert_ok!(tempfile::tempdir());
    assert_ok!(std::fs::write(directory.path().join(FIRST), "other"));

    // The list is older than the file of the other app instance.
    let created = assert_ok!(create(directory.path(), &flight_start(), Vec::new(), None));

    let (_, file) = assert_some!(created);
    assert_eq!(file.name, SECOND);
    assert!(file.text.contains("DATE:010126,02"));
    assert_eq!(read(directory.path(), FIRST), "other");
    assert_eq!(names(directory.path()), [FIRST, SECOND]);
}

#[test]
fn log_after_the_last_flight_number_is_not_created() {
    let directory = assert_ok!(tempfile::tempdir());
    let names = vec!["2026-01-01-XUP-K7M2QX-99.igc".to_owned()];
    assert_none!(assert_ok!(create(
        directory.path(),
        &flight_start(),
        names,
        None
    )));
}

#[test]
#[traced_test]
fn flights_are_stored_in_order_when_the_folder_becomes_usable() {
    let directory = assert_ok!(tempfile::tempdir());
    let folder = directory.path().join("igc-logs");
    // A file with the name of the folder prevents the folder.
    assert_ok!(std::fs::write(&folder, ""));
    let writer = IgcLogWriter::spawn(folder.clone(), None, None, Duration::from_millis(50));
    let writer = assert_ok!(writer);

    let first = flight();
    let (start, rest) = assert_some!(first.split_first());
    writer.write(start.clone());
    wait_until(|| logs_contain("Could not store the IGC log"));
    for write in rest.iter().cloned().chain(flight()) {
        writer.write(write);
    }
    assert_ok!(std::fs::remove_file(&folder));

    let second = folder.join(SECOND);
    wait_until(|| std::fs::read_to_string(&second).is_ok_and(|text| text.ends_with("PAUSE\r\n")));
    wait_until(|| logs_contain("Resumed storing the IGC log"));
    assert_eq!(read(&folder, FIRST), flight_text());
    logs_assert(|lines| {
        let failures = lines.iter().filter(|line| line.contains("Could not store"));
        match failures.count() {
            1 => Ok(()),
            count => Err(format!("{count} failures are in the log")),
        }
    });
}

#[test]
fn list_has_each_log_of_the_app_with_the_newest_flight_first() {
    let directory = assert_ok!(tempfile::tempdir());
    let write = |name: &str, text: &str| {
        assert_ok!(std::fs::write(directory.path().join(name), text));
    };
    let next_day = flight_text().replace("DATE:010126", "DATE:020126");
    write(FIRST, &flight_text());
    write("2026-01-02-XUP-ABCDEF-01.igc", &next_day);
    // A file without a usable time has the start of its date.
    write("2026-01-02-XUP-K7M2QX-02.igc", "damaged");
    write(SECOND, &flight_text());
    // Another app instance has just created this file.
    write("2026-01-03-XUP-K7M2QX-01.igc", "");
    write("2026-01-01-XUP-K7M2QX-01 copy.igc", &flight_text());
    write("other.igc", &flight_text());
    write(SERIAL_ID_FILE, "K7M2QX");
    assert_ok!(std::fs::create_dir(
        directory.path().join("2026-01-04-XUP-K7M2QX-01.igc")
    ));

    let logs = assert_ok!(list_logs(directory.path(), Some(SECOND)));

    insta::assert_json_snapshot!(logs, @r#"
    [
      {
        "name": "2026-01-02-XUP-ABCDEF-01.igc",
        "date": 1767312000000,
        "flight": {
          "takeoff": 1767355200000,
          "duration": 59
        },
        "signed": false
      },
      {
        "name": "2026-01-02-XUP-K7M2QX-02.igc",
        "date": 1767312000000,
        "flight": null,
        "signed": false
      },
      {
        "name": "2026-01-01-XUP-K7M2QX-01.igc",
        "date": 1767225600000,
        "flight": {
          "takeoff": 1767268800000,
          "duration": 59
        },
        "signed": false
      }
    ]
    "#);
    let missing = directory.path().join("missing");
    assert_eq!(assert_ok!(list_logs(&missing, None)), []);
}

/// Returns the status with an open log of [`flight()`].
fn open_status(name: Option<&str>, write_failed: bool) -> IgcLogStatus {
    let open_log = OpenLogStatus {
        name: name.map(str::to_owned),
        takeoff: 1_767_268_800_000,
    };
    IgcLogStatus {
        open_log: Some(open_log),
        write_failed,
        missing_key: None,
    }
}

#[test]
fn status_shows_the_open_log() {
    let directory = assert_ok!(tempfile::tempdir());
    let writer = IgcLogWriter::spawn(directory.path().to_owned(), None, None, SYNC_INTERVAL);
    let writer = assert_ok!(writer);
    let status = writer.status();
    assert_eq!(*status.borrow(), IgcLogStatus::default());

    let mut flight = flight();
    let end = flight.split_off(flight.len() - 1);
    for write in flight {
        writer.write(write);
    }
    wait_until(|| *status.borrow() == open_status(Some(FIRST), false));

    for write in end {
        writer.write(write);
    }
    wait_until(|| *status.borrow() == IgcLogStatus::default());
    assert_eq!(read(directory.path(), FIRST), flight_text());
}

#[test]
#[traced_test]
fn status_shows_a_write_error_until_the_next_success() {
    let directory = assert_ok!(tempfile::tempdir());
    let folder = directory.path().join("igc-logs");
    // A file with the name of the folder prevents the folder.
    assert_ok!(std::fs::write(&folder, ""));
    let writer = IgcLogWriter::spawn(folder.clone(), None, None, Duration::from_millis(50));
    let writer = assert_ok!(writer);
    let status = writer.status();

    let mut flight = flight();
    let end = flight.split_off(1);
    writer.write(flight.remove(0));
    wait_until(|| *status.borrow() == open_status(None, true));

    // The log has an end, but its text is not in a file yet.
    for write in end {
        writer.write(write);
    }
    let failed = IgcLogStatus {
        open_log: None,
        write_failed: true,
        missing_key: None,
    };
    wait_until(|| *status.borrow() == failed);

    assert_ok!(std::fs::remove_file(&folder));
    wait_until(|| *status.borrow() == IgcLogStatus::default());
    assert_eq!(read(&folder, FIRST), flight_text());
    assert!(logs_contain("Could not store the IGC log"));
}

#[test]
fn replay_reads_a_file_without_a_warning() {
    let text = flight_text();
    assert!(text.contains("\r\nC5000000N00600000EAérodrome\r\n"));
    let replay = assert_ok!(Replay::from_igc(text.into_bytes()));

    assert_eq!(replay.warnings(), [""; 0]);
    let fixes = replay.events().iter().filter(|event| event.has_fix());
    assert_eq!(fixes.count(), 60);
}

/// A file on a disk with limited space.
struct FullDisk {
    file: File,
    free: usize,
    can_truncate: bool,
}

impl Write for FullDisk {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if self.free == 0 {
            return Err(ErrorKind::StorageFull.into());
        }
        let written = self.file.write(&data[..data.len().min(self.free)])?;
        self.free -= written;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Seek for FullDisk {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.file.seek(position)
    }
}

impl Storage for FullDisk {
    fn set_len(&mut self, length: u64) -> io::Result<()> {
        if !self.can_truncate {
            return Err(ErrorKind::PermissionDenied.into());
        }
        File::set_len(&self.file, length)
    }

    fn sync(&mut self) -> io::Result<()> {
        self.file.sync_data()
    }
}

#[test]
fn partial_line_is_removed_before_the_next_attempt() {
    for can_truncate in [true, false] {
        let directory = assert_ok!(tempfile::tempdir());
        let path = directory.path().join(FIRST);
        let mut file = LogFile::new(FullDisk {
            file: assert_ok!(File::create_new(&path)),
            free: 10,
            can_truncate,
        });

        assert_ok!(file.append(b"first\r\n"));
        assert_err!(file.append(b"second\r\n"));
        let expected = if can_truncate {
            "first\r\n"
        } else {
            "first\r\nsec"
        };
        assert_eq!(read(directory.path(), FIRST), expected);

        file.file.free = 100;
        file.file.can_truncate = true;
        assert_ok!(file.append(b"second\r\nthird\r\n"));
        assert_eq!(
            read(directory.path(), FIRST),
            "first\r\nsecond\r\nthird\r\n"
        );
    }
}

#[test]
fn serial_id_stays_after_a_restart() {
    let directory = assert_ok!(tempfile::tempdir());
    let directory = directory.path().join("igc-logs");
    let first = serial_id(&directory);

    assert_eq!(serial_id(&directory), first);
    assert_eq!(read(&directory, SERIAL_ID_FILE), first.as_str());
}

#[test]
#[traced_test]
fn unusable_serial_id_is_replaced() {
    let directory = assert_ok!(tempfile::tempdir());
    for stored in [&b""[..], b"k7m2qx", b"\xff\xff\xff"] {
        assert_ok!(std::fs::write(
            directory.path().join(SERIAL_ID_FILE),
            stored
        ));
        let id = serial_id(directory.path());
        assert_eq!(read(directory.path(), SERIAL_ID_FILE), id.as_str());
    }
    assert!(logs_contain("Replacing the IGC serial ID"));
}

#[test]
#[traced_test]
fn serial_id_that_cannot_be_stored_is_still_usable() {
    let directory = assert_ok!(tempfile::tempdir());
    let file = directory.path().join("file");
    assert_ok!(std::fs::write(&file, ""));

    serial_id(&file.join("igc-logs"));

    assert!(logs_contain("the IGC serial ID"));
}

/// The IGC log of one app start, with a simulated device.
pub(super) struct App {
    core: Core,
    device: ExternalDeviceId,
    pub writer: IgcLogWriter,
}

impl App {
    fn start(directory: &Path) -> Self {
        Self::start_with(directory, None)
    }

    pub fn start_with(directory: &Path, signing: Option<Signing>) -> Self {
        let (igc_log, writer) = assert_ok!(start(directory.to_owned(), recorder(), signing));
        let mut core = Core::new(SettingsSnapshot::default());
        for write in writes(&mut core, igc_log, 0) {
            writer.write(write);
        }
        let device = AddExternalDevice::new(ConnectionSpec::tcp("127.0.0.1", 4353));
        let device = core.apply(device, Timestamp::default()).response;
        Self {
            core,
            device,
            writer,
        }
    }

    /// Flies in the given seconds after 12:00:00, and stores all complete fixes.
    pub async fn fly(&mut self, seconds: Range<u32>) {
        let sentences = sentences(seconds.end).skip(seconds.start as usize);
        self.receive(sentences).await;
    }

    /// Sends the sentences of one fix in each second, and stores all complete fixes.
    async fn receive(&mut self, sentences: impl Iterator<Item = String>) {
        for (second, data) in (0..).zip(sentences) {
            for write in writes(&mut self.core, Bytes::new(self.device, data), second) {
                self.writer.write(write);
            }
        }
        self.writer.flush_before_exit().await;
    }

    /// Ends the open file like Stop on the Flights page, 1 minute after the start.
    pub fn stop_log(&mut self) {
        for write in writes(&mut self.core, StopIgcLog, 60) {
            self.writer.write(write);
        }
    }

    /// Stops the app without an end of the open file.
    pub fn stop(self, file: &Path) {
        drop(self);
        let file = assert_ok!(File::open(file));
        wait_until(|| file.try_lock().is_ok());
    }
}

fn times(text: &str) -> Vec<&str> {
    let fixes = text.lines().filter(|line| line.starts_with('B'));
    fixes.map(|line| &line[1..7]).collect()
}

#[tokio::test]
async fn flight_continues_in_its_file_after_a_restart() {
    let directory = assert_ok!(tempfile::tempdir());
    let path = directory.path().join(FIRST);
    let mut app = App::start(directory.path());
    app.fly(0..60).await;
    app.stop(&path);
    let before = read(directory.path(), FIRST);
    let mut file = assert_ok!(OpenOptions::new().append(true).open(&path));
    assert_ok!(file.write_all(b"B1200595001"));

    let mut app = App::start(directory.path());
    let status = app.writer.status().borrow().clone();
    assert_eq!(status, open_status(Some(FIRST), false));
    app.fly(300..360).await;

    assert_eq!(names(directory.path()), [FIRST]);
    let text = read(directory.path(), FIRST);
    let added = assert_some!(text.strip_prefix(&before));
    let added = times(added);
    assert_eq!(added.len(), 58);
    assert_eq!(added[0], "120500");
    let replay = assert_ok!(Replay::from_igc(text.into_bytes()));
    assert_eq!(replay.warnings(), [""; 0]);
}

#[tokio::test]
async fn next_flight_after_a_continued_file_gets_a_new_file() {
    let directory = assert_ok!(tempfile::tempdir());
    let mut app = App::start(directory.path());
    app.fly(0..60).await;
    app.stop(&directory.path().join(FIRST));

    let app = App::start(directory.path());
    app.writer
        .write(IgcLogWrite::Append("LXUPEND:LONG PAUSE\r\n".to_owned()));
    app.writer.write(IgcLogWrite::End);
    for write in flight() {
        app.writer.write(write);
    }
    app.writer.flush_before_exit().await;

    assert_eq!(names(directory.path()), [FIRST, SECOND]);
    assert!(read(directory.path(), FIRST).ends_with("LXUPEND:LONG PAUSE\r\n"));
    let second = flight_text().replace("DATE:010126,01", "DATE:010126,02");
    assert_eq!(read(directory.path(), SECOND), second);
}

#[tokio::test]
async fn stop_in_flight_holds_after_a_restart() {
    let directory = assert_ok!(tempfile::tempdir());
    let mut app = App::start(directory.path());
    app.fly(0..60).await;
    app.stop_log();
    app.stop(&directory.path().join(FIRST));
    let stopped = read(directory.path(), FIRST);
    assert!(stopped.ends_with("LXUPEND:STOPPED\r\n"));

    let mut app = App::start(directory.path());
    app.fly(300..360).await;
    assert_eq!(names(directory.path()), [FIRST]);

    for write in flight() {
        app.writer.write(write);
    }
    app.writer.flush_before_exit().await;
    assert_eq!(names(directory.path()), [FIRST, SECOND]);
    assert_eq!(read(directory.path(), FIRST), stopped);
}

#[tokio::test]
async fn quit_ends_the_log_after_the_landing() {
    let directory = assert_ok!(tempfile::tempdir());
    let mut app = App::start(directory.path());
    // The glider rolls until second 75 and then stands still.
    let speeds = (0..150).map(|second| (0.02 * f64::from(75 - second) / 15.).clamp(0., 0.02));
    let mut north = 0.;
    let fixes = (0..).zip(speeds).map(|(second, speed)| {
        north += speed;
        sentences_at(second, north)
    });
    app.receive(fixes).await;
    app.stop(&directory.path().join(FIRST));
    assert!(!read(directory.path(), FIRST).contains("LXUPEND"));

    let (igc_log, writer) = assert_ok!(start(directory.path().to_owned(), recorder(), None));
    let state = StoredState {
        igc_log: Some(igc_log),
        ..StoredState::default()
    };
    let queue = writer.clone();
    let callbacks = Callbacks {
        write_igc_log: Box::new(move |write| queue.write(write)),
        ..Callbacks::default()
    };
    let driver = Driver::spawn(state, callbacks, Duration::from_millis(100));
    let app = tauri::test::mock_app();
    app.manage(writer);
    app.manage(modes(driver));
    crate::quit::shut_down(app.handle()).await;

    let text = read(directory.path(), FIRST);
    assert!(text.ends_with("LXUPEND:LANDING,120110\r\n"), "{text}");
}

#[tokio::test]
#[traced_test]
async fn second_app_instance_does_not_continue_the_open_file() {
    let directory = assert_ok!(tempfile::tempdir());
    let mut first = App::start(directory.path());
    first.fly(0..60).await;
    let text = read(directory.path(), FIRST);

    let mut second = App::start(directory.path());
    second.fly(100..160).await;

    assert!(logs_contain("Could not continue the IGC log"));
    assert_eq!(names(directory.path()), [FIRST, SECOND]);
    assert_eq!(read(directory.path(), FIRST), text);
    assert_eq!(times(&read(directory.path(), SECOND))[0], "120140");
}

#[test]
fn file_that_the_app_cannot_continue_does_not_change() {
    let open = flight_text().replace("LXUPEND:LONG PAUSE\r\n", "");
    let cases = [
        (FIRST, flight_text() + "LXUP"),
        (FIRST, "other\r\nother".to_owned()),
        (FIRST, String::new()),
        // Another program changed the line ends of the last lines.
        (FIRST, open.clone() + "B12\nB12\n"),
        ("2026-01-01-XUP-ABCDEF-01.igc", open.clone()),
        ("2026-01-01-XUP-K7M2QX-01 copy.igc", open.clone()),
    ];
    for (name, text) in cases {
        let directory = assert_ok!(tempfile::tempdir());
        assert_ok!(std::fs::write(directory.path().join(name), &text));
        assert_none!(open_newest_log(directory.path(), &recorder().serial_id));
        assert_eq!(read(directory.path(), name), text);
    }

    let directory = assert_ok!(tempfile::tempdir());
    assert_ok!(std::fs::write(directory.path().join(FIRST), &open));
    assert_some!(open_newest_log(directory.path(), &recorder().serial_id));
}

#[test]
fn newest_file_is_the_last_written_one() {
    let directory = assert_ok!(tempfile::tempdir());
    let write = |name: &str, seconds: u64| {
        let file = assert_ok!(File::create(directory.path().join(name)));
        assert_ok!((&file).write_all(b"text"));
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_268_800 + seconds);
        assert_ok!(file.set_modified(time));
    };
    // A flight simulator can have any date.
    write("2030-01-01-XUP-K7M2QX-01.igc", 1);
    write(FIRST, 2);
    write("notes.txt", 3);

    let newest = assert_ok!(newest_log(directory.path(), &recorder().serial_id));
    assert_some_eq!(newest, directory.path().join(FIRST));

    let missing = directory.path().join("missing");
    assert_none!(assert_ok!(newest_log(&missing, &recorder().serial_id)));
}
