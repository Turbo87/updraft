use super::super::*;
use super::support::*;
use crate::{
    AddAircraft, AddExternalDevice, AircraftChange, ChangeAircraft, ChangePilot, ChangeSetting,
    ConnectionSpec, CopySetup, DeleteExternalDevice, EnableIgcLog, EndLandedIgcLog, IgcFlightTimes,
    IgcLogWrite, IgcRecorder, IgcSerialId, IgcSource, InternalBarometer, LastIgcLog, Locale,
    NavigationTarget, PilotChange, PressureSample, RestartWithSetup, Satellite, SetAutomaticLocale,
    StopIgcLog, UsedSatellites,
};
use claims::{assert_ok, assert_some, assert_some_eq};
use igcfile::{Policy, Reader, Record};
use std::fmt::Write as _;
use std::time::Duration;
use updraft_geo::LatLon;
use updraft_units::{EllipsoidAltitude, Length, Pressure};

/// 2026-01-01T12:00:00Z
const NOON: i64 = 1_767_268_800_000;
const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

/// The time between two ticks in milliseconds.
const TICK: u64 = 250;

/// One fix of a simulated receiver.
#[derive(Clone, Copy)]
struct GpsFix {
    utc: i64,
    north: f64,
    altitude: f64,
}

impl GpsFix {
    fn time(&self) -> String {
        let utc = self.utc.rem_euclid(DAY);
        let (seconds, millis) = (utc / 1_000, utc % 1_000);
        let (hour, minute, second) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
        format!("{hour:02}{minute:02}{second:02}.{millis:03}")
    }

    fn position(&self) -> String {
        let minutes = self.north / 1_852.;
        format!("50{minutes:08.5},N,00611.16000,E")
    }

    fn date(&self) -> String {
        let date = time::OffsetDateTime::from_unix_timestamp(self.utc / 1_000).unwrap();
        let (year, month, day) = date.to_calendar_date();
        format!("{day:02}{:02}{:02}", u8::from(month), year % 100)
    }

    fn rmc(&self) -> String {
        self.rmc_with(&self.date(), "A")
    }

    fn rmc_with(&self, date: &str, mode: &str) -> String {
        let (time, position) = (self.time(), self.position());
        format!("$GPRMC,{time},A,{position},,,{date},,,{mode}\r\n")
    }

    fn gga(&self) -> String {
        self.gga_with(1)
    }

    fn gga_with(&self, quality: u8) -> String {
        let (time, position, altitude) = (self.time(), self.position(), self.altitude);
        format!("$GPGGA,{time},{position},{quality},08,1.0,{altitude:.1},M,,M,,\r\n")
    }

    /// Returns the fix as the internal GNSS of a phone reports it after a measurement at the
    /// monotonic time `at`. The altitude is above the ellipsoid.
    fn internal(&self, at: u64) -> InternalGps {
        let north = 50. + self.north / 1_852. / 60.;
        let fix = Fix {
            position: LatLon::from_degrees(north, 6.186),
            altitude_ellipsoid: Some(EllipsoidAltitude::new(Length::from_meters(self.altitude))),
            track: None,
            ground_speed: None,
            fix_time: Some(UtcInstant::from_unix_milliseconds(self.utc)),
        };
        let satellites = [Satellite::Glonass(3), Satellite::Gps(24), Satellite::Gps(5)];
        let satellites = satellites.into_iter().chain([Satellite::Other; 9]);
        InternalGps {
            accuracy: Some(Length::from_meters(3.8)),
            satellites: Some(satellites.collect()),
            is_mock: Some(false),
            measured_at: Some(sensor_time(at)),
            ..InternalGps::new(fix)
        }
    }
}

/// Returns a monotonic time in milliseconds on the clock of the sensors, which has another origin.
fn sensor_time(at: u64) -> Duration {
    Duration::from_millis(3_600_000 + at)
}

/// Returns a sample of the barometer at a pressure altitude in meters.
fn pressure_sample(at: u64, altitude: f64) -> PressureSample {
    let ratio = (1. - altitude / 44_330.769).powf(1. / 0.190_263);
    PressureSample {
        measured_at: sensor_time(at),
        pressure: Pressure::from_hectopascals(1013.25 * ratio),
    }
}

fn microphone(at: u64, level: u16) -> MicrophoneEngineNoise {
    let measured_at = sensor_time(at);
    MicrophoneEngineNoise(vec![EngineNoiseSample { measured_at, level }])
}

#[derive(Default)]
struct File {
    name: String,
    /// The text at the creation of the file.
    start: String,
    /// The takeoff at the creation of the file in Unix milliseconds.
    takeoff: i64,
    text: String,
    is_complete: bool,
}

impl File {
    /// Returns the lines, with only the first and the last of consecutive `B` records.
    fn summary(&self) -> String {
        let lines: Vec<_> = self.text.lines().collect();
        let mut summary = format!("{}\n", self.name);
        for run in lines.chunk_by(|a, b| a.starts_with('B') && b.starts_with('B')) {
            match run {
                [first, _, .., last] => {
                    let hidden = run.len() - 2;
                    write!(summary, "{first}\n... {hidden} B records\n{last}\n").unwrap();
                }
                _ => run.iter().for_each(|it| writeln!(summary, "{it}").unwrap()),
            }
        }
        let end = if self.is_complete { "complete" } else { "open" };
        summary + end
    }

    fn fixes(&self) -> Vec<&str> {
        let lines = self.text.lines();
        lines.filter(|line| line.starts_with('B')).collect()
    }

    /// Returns the times of the `B` records as `HHMMSS`.
    fn times(&self) -> Vec<&str> {
        self.fixes().iter().map(|line| &line[1..7]).collect()
    }

    /// Returns the pressure altitudes of the `B` records.
    fn pressure_altitudes(&self) -> Vec<&str> {
        self.fixes().iter().map(|line| &line[25..30]).collect()
    }

    /// Returns the engine noise levels of the `B` records.
    fn engine_noise_levels(&self) -> Vec<&str> {
        self.fixes().iter().map(|line| &line[40..43]).collect()
    }

    /// Returns the `F` records.
    fn satellites(&self) -> Vec<&str> {
        let lines = self.text.lines();
        lines.filter(|line| line.starts_with('F')).collect()
    }

    /// Returns the header lines for the pilot and the aircraft.
    fn names(&self) -> Vec<&str> {
        let codes = ["HFPLT", "HFGTY", "HFGID", "HFCID"];
        let lines = self.text.lines();
        let names = lines.filter(|line| codes.iter().any(|code| line.starts_with(code)));
        names.collect()
    }

    /// Returns the lines of the declared task.
    fn declaration(&self) -> Vec<&str> {
        let lines = self.text.lines();
        lines.filter(|line| line.starts_with('C')).collect()
    }

    /// Returns the times of the records for a loss of GNSS as `HHMMSS`.
    fn lost_times(&self) -> Vec<&str> {
        let fixes = self.fixes();
        let lost = fixes.iter().filter(|line| &line[38..40] == "00");
        lost.map(|line| &line[1..7]).collect()
    }

    fn comments(&self) -> Vec<&str> {
        let lines = self.text.lines();
        lines.filter(|line| line.starts_with('L')).collect()
    }
}

/// A core that gets the data of simulated receivers, and the files that it writes.
struct Logger {
    core: Core,
    devices: [ExternalDeviceId; 2],
    /// The monotonic time in milliseconds.
    at: u64,
    fix: GpsFix,
    /// The time between two fixes in milliseconds.
    interval: i64,
    /// The source of the files after the next start.
    source: IgcSource,
    files: Vec<File>,
}

impl Logger {
    fn new() -> Self {
        Self::at_utc(NOON)
    }

    /// Returns a phone without a barometer that writes the fixes of its internal GNSS.
    fn on_phone() -> Self {
        Self::on_phone_with(None)
    }

    fn on_phone_with(barometer: Option<&str>) -> Self {
        let mut logger = Self::new();
        logger.source = IgcSource::InternalGnss {
            phone: "samsung SM-S911B".to_owned(),
            receiver: "Qualcomm GNSS GEN9".to_owned(),
            barometer: barometer.map(str::to_owned),
        };
        logger.enable(None);
        logger
    }

    fn at_utc(utc: i64) -> Self {
        let (core, first, second) = core_with_two_external_devices();
        let mut logger = Self {
            core,
            devices: [first, second],
            at: 0,
            fix: GpsFix {
                utc,
                north: 0.,
                altitude: 200.,
            },
            interval: 1_000,
            source: IgcSource::Navigation,
            files: Vec::new(),
        };
        logger.enable(None);
        logger
    }

    fn enable(&mut self, last_log: Option<LastIgcLog>) {
        let recorder = IgcRecorder {
            serial_id: assert_ok!(IgcSerialId::try_from("K7M2QX".to_owned())),
            app_version: "1.2.3+abcdef12".to_owned(),
            source: self.source.clone(),
        };
        self.apply(EnableIgcLog { recorder, last_log });
    }

    /// Starts the app again after `pause` milliseconds, with the text of the last file.
    fn restart(&mut self, pause: i64) {
        let (core, first, second) = core_with_two_external_devices();
        self.core = core;
        self.devices = [first, second];
        self.at = 0;
        self.jump(pause);
        let text = self.files.last().map(|file| file.text.clone().into_bytes());
        let last_log = text.and_then(|text| assert_ok!(LastIgcLog::read(text)));
        self.enable(last_log);
    }

    /// Waits until the file has all fixes.
    fn write_held_fixes(&mut self) {
        self.wait(2_000);
        self.jump(2_000);
    }

    fn apply(&mut self, input: impl Input) {
        for effect in self.core.apply(input, at(self.at)).effects {
            let Effect::IgcLog(write) = effect else {
                continue;
            };
            match write {
                IgcLogWrite::Start(start) => {
                    assert!(self.files.last().is_none_or(|file| file.is_complete));
                    let names = self.files.iter().map(|file| file.name.as_str());
                    let file = assert_some!(start.file(names, None));
                    self.files.push(File {
                        name: file.name,
                        start: file.text.clone(),
                        takeoff: start.takeoff().unix_milliseconds(),
                        text: file.text,
                        is_complete: false,
                    });
                }
                IgcLogWrite::Append(text) => self.open_file().text += &text,
                IgcLogWrite::End => self.open_file().is_complete = true,
            }
        }
    }

    fn name_pilot(&mut self, name: &str) {
        let name = Some(name.to_owned());
        let change = ChangePilot {
            pilot_id: PilotId(uuid::Uuid::nil()),
            change: PilotChange::Name { name },
        };
        assert_ok!(self.core.apply(change, at(self.at)).response);
    }

    /// Adds an LS 8 with two configurations and makes it active.
    fn fly_ls_8(&mut self, id: u128, registration: &str, competition_id: Option<&str>) {
        let [id, second] = [id, id + 1].map(uuid::Uuid::from_u128);
        let aircraft = serde_json::json!({
            "id": id,
            "registration": registration,
            "competitionId": competition_id,
            "presetId": "ls-8",
            "configurations": [
                { "id": id, "presetConfigurationId": "15m" },
                { "id": second, "presetConfigurationId": "18m" },
            ],
        });
        let add = AddAircraft {
            aircraft: assert_ok!(serde_json::from_value(aircraft)),
            fly: Some(AircraftConfigurationId(second)),
        };
        assert_ok!(self.core.apply(add, at(self.at)).response);
    }

    fn add_task_point(&mut self, name: &str, latitude_degrees: f64, longitude_degrees: f64) {
        let target = NavigationTarget::Waypoint {
            name: name.to_owned(),
            latitude_degrees,
            longitude_degrees,
            elevation_meters: Some(0.),
        };
        add_task_point(&mut self.core, target, at(self.at));
    }

    fn open_file(&mut self) -> &mut File {
        let file = self.files.last_mut().filter(|file| !file.is_complete);
        file.expect("a file should be open")
    }

    /// Advances only the monotonic clock.
    fn wait(&mut self, millis: u64) {
        let end = self.at + millis;
        while self.at < end {
            self.at = end.min((self.at / TICK + 1) * TICK);
            self.apply(Tick);
        }
    }

    /// Changes the time of the receiver, but not the monotonic clock.
    fn jump(&mut self, millis: i64) {
        self.fix.utc += millis;
    }

    fn send(&mut self, sentences: impl Into<String>) {
        self.send_from(0, sentences);
    }

    fn send_from(&mut self, device: usize, sentences: impl Into<String>) {
        let bytes = Bytes::new(self.devices[device], sentences.into());
        self.apply(bytes);
    }

    /// Waits for the next fix.
    fn advance(&mut self, speed: f64, climb: f64) {
        self.wait(self.interval as u64);
        self.fix.utc += self.interval;
        let seconds = self.interval as f64 / 1_000.;
        self.fix.north += speed * seconds;
        self.fix.altitude += climb * seconds;
    }

    /// Waits for the next fix, and sends the sentences for it.
    fn step(&mut self, speed: f64, climb: f64, sentences: impl Fn(&GpsFix) -> String) {
        self.advance(speed, climb);
        self.send(sentences(&self.fix));
    }

    /// Flies from a standstill to the next one. The internal GNSS reports each fix, after `report`
    /// changed it.
    fn fly_on_phone(&mut self, mut report: impl FnMut(&mut Self, &mut InternalGps)) {
        let mut fly = |seconds, speed, climb| {
            for _ in 0..seconds {
                self.advance(speed, climb);
                let mut input = self.fix.internal(self.at);
                report(self, &mut input);
                self.apply(input);
            }
        };
        fly(60, 0., 0.);
        fly(60, 30., 2.);
        fly(60, 30., -2.);
        for speed in [25., 20., 15., 10., 5.] {
            fly(2, speed, 0.);
        }
        fly(310, 0., 0.);
    }

    /// Flies with a ground speed and a climb rate in m/s.
    fn fly_with(
        &mut self,
        seconds: i64,
        (speed, climb): (f64, f64),
        sentences: impl Fn(&GpsFix) -> String,
    ) {
        for _ in 0..seconds * 1_000 / self.interval {
            self.step(speed, climb, &sentences);
        }
    }

    fn fly(&mut self, seconds: i64, speed: f64, climb: f64) {
        self.fly_with(seconds, (speed, climb), rmc_and_gga);
    }

    fn stand(&mut self, seconds: i64) {
        self.fly(seconds, 0., 0.);
    }

    fn take_off(&mut self) {
        self.fly(60, 30., 2.);
    }

    /// Flies down to the ground and rolls until the standstill.
    fn land(&mut self) {
        self.fly(60, 30., -2.);
        for speed in [25., 20., 15., 10., 5.] {
            self.fly(2, speed, 0.);
        }
    }
}

fn rmc_and_gga(fix: &GpsFix) -> String {
    fix.rmc() + &fix.gga()
}

/// Returns the sentences of a device with a pressure sensor.
fn fix_and_pressure(fix: &GpsFix) -> String {
    rmc_and_gga(fix) + &pressure(fix)
}

/// Returns the sentences of a device with a pressure sensor that lost GNSS.
fn pressure(fix: &GpsFix) -> String {
    pgrmz(fix.altitude - 50.)
}

fn pgrmz(altitude: f64) -> String {
    format!("$PGRMZ,{altitude:.1},m,3\r\n")
}

/// Returns the text of the files for two flights with a short stop between them.
///
/// `interrupt` gets the logger after the given number of seconds. Each flight has the same length.
fn two_flights(second: usize, mut interrupt: impl FnMut(&mut Logger)) -> Vec<String> {
    let mut speeds = vec![(0., 0.); 60];
    for _ in 0..2 {
        speeds.extend([(30., 2.); 60]);
        speeds.extend([(30., -2.); 60]);
        speeds.extend(
            [25., 20., 15., 10., 5.]
                .map(|speed| [(speed, 0.); 2])
                .concat(),
        );
        speeds.extend([(0., 0.); 120]);
    }
    speeds.extend([(0., 0.); 200]);

    let mut logger = Logger::new();
    for (index, (speed, climb)) in speeds.into_iter().enumerate() {
        if index == second {
            interrupt(&mut logger);
        }
        logger.step(speed, climb, fix_and_pressure);
    }
    logger.files.into_iter().map(|file| file.text).collect()
}

/// Checks that no second is missing between the first and the last record.
#[track_caller]
fn assert_no_gap(file: &File) {
    let seconds = |time: &&str| {
        let time: u32 = time.parse().unwrap();
        time / 10_000 * 3_600 + time / 100 % 100 * 60 + time % 100
    };
    let times: Vec<_> = file.times().iter().map(seconds).collect();
    assert!(times.windows(2).all(|pair| pair[1] == pair[0] + 1));
}

#[test]
fn flight_gives_one_file_from_before_the_takeoff_to_after_the_landing() {
    let mut logger = Logger::new();
    logger.stand(400);
    assert!(logger.files.is_empty());
    logger.take_off();
    logger.land();
    logger.stand(400);

    let [file] = &logger.files[..] else {
        panic!("the flight should give one file");
    };
    insta::assert_snapshot!(file.summary());
    assert_no_gap(file);

    let reader = Reader::new(file.text.clone().into_bytes(), Policy::strict());
    let records: Vec<_> = reader.map(|line| assert_ok!(line).record).collect();
    let fixes = records.iter().filter(|it| matches!(it, Record::B(_)));
    assert_eq!(fixes.count(), file.fixes().len());
}

#[test]
fn new_file_already_has_the_takeoff() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();

    let last_line = logger.files[0].start.lines().last();
    assert_some_eq!(last_line, "LXUPTAKEOFF:120103");
    assert_eq!(logger.files[0].takeoff, NOON + 63_000);
}

#[test]
fn next_flight_gets_the_next_number_and_no_record_from_before_the_landing() {
    let mut logger = Logger::new();
    for _ in 0..2 {
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(310);
    }

    let files: Vec<_> = logger.files.iter().map(File::summary).collect();
    insta::assert_snapshot!(files.join("\n\n"));
}

#[test]
fn header_has_the_pilot_and_the_aircraft_at_the_start_of_the_file() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.name_pilot("Luka Žnidaršič");
    logger.fly_ls_8(10, "D-0008", Some("aB"));
    logger.take_off();
    logger.name_pilot("Otto");
    logger.fly_ls_8(20, "D-0009", None);
    logger.land();
    logger.stand(310);
    logger.take_off();

    let [first, second] = &logger.files[..] else {
        panic!("each flight should have a file");
    };
    let names = [first.names().join("\n"), second.names().join("\n")];
    insta::assert_snapshot!(names.join("\n\n"), @"
    HFPLTPILOT:Luka Žnidaršič
    HFGTYGLIDERTYPE:LS 8
    HFGIDGLIDERID:D-0008
    HFCIDCOMPETITIONID:aB

    HFPLTPILOT:Otto
    HFGTYGLIDERTYPE:LS 8
    HFGIDGLIDERID:D-0009
    ");
}

#[test]
fn example_aircraft_has_only_a_competition_id_in_the_header() {
    let mut logger = Logger::new();
    let change = ChangeAircraft {
        aircraft_id: AircraftId(uuid::Uuid::nil()),
        change: AircraftChange::CompetitionId {
            competition_id: Some("aB".to_owned()),
        },
    };
    assert_ok!(logger.core.apply(change, at(0)).response);
    logger.fly(60, 30., 0.);

    let names = logger.files[0].names();
    let expected = [
        "HFPLTPILOT:",
        "HFGTYGLIDERTYPE:",
        "HFGIDGLIDERID:",
        "HFCIDCOMPETITIONID:aB",
    ];
    assert_eq!(names, expected);
}

#[test]
fn task_change_in_flight_affects_only_the_next_file() {
    let mut logger = Logger::new();
    logger.apply(UtcTick::new(UtcInstant::from_unix_milliseconds(NOON - DAY)));
    logger.stand(60);
    logger.add_task_point("Stolberg", 50.7685, 6.3045);
    logger.add_task_point("Río Cuarto", -33.0851, -64.2613);
    logger.stand(60);
    logger.take_off();
    logger.add_task_point("Utscheid", 49.9904, 6.3512);
    logger.land();
    logger.stand(310);
    logger.take_off();

    let [first, second] = &logger.files[..] else {
        panic!("each flight should have a file");
    };
    let declarations = [first.declaration(), second.declaration()];
    insta::assert_snapshot!(declarations.map(|it| it.join("\n")).join("\n\n"), @"
    C311225120100000000000100
    C0000000N00000000ETAKEOFF
    C5046110N00618270EStolberg
    C3305106S06415678WRío Cuarto
    C0000000N00000000ELANDING

    C311225120300000000000101
    C0000000N00000000ETAKEOFF
    C5046110N00618270EStolberg
    C3305106S06415678WRío Cuarto
    C4959424N00621072EUtscheid
    C0000000N00000000ELANDING
    ");

    let types: Vec<_> = first.text.lines().map(|line| &line[..1]).collect();
    let mut types = types.chunk_by(|a, b| a == b).map(|run| run[0]);
    assert_eq!(types.by_ref().take(6).collect::<String>(), "AHICEB");
    assert!(!types.any(|it| it == "C"));
}

#[test]
fn free_points_have_a_name_in_the_language_of_the_app() {
    let name = |automatic, setting: Option<Locale>| {
        let mut logger = Logger::new();
        logger.apply(SetAutomaticLocale(automatic));
        if let Some(locale) = setting {
            logger.apply(ChangeSetting::Locale { locale });
        }
        for latitude_degrees in [50., 51.] {
            let target = NavigationTarget::MapPosition {
                latitude_degrees,
                longitude_degrees: 6.,
            };
            add_task_point(&mut logger.core, target, at(0));
        }
        logger.stand(60);
        logger.take_off();
        logger.files[0].declaration()[2][18..].to_owned()
    };
    assert_eq!(name(Locale::En, None), "Free point 1");
    assert_eq!(name(Locale::De, None), "Freier Punkt 1");
    assert_eq!(name(Locale::De, Some(Locale::En)), "Free point 1");
    assert_eq!(name(Locale::En, Some(Locale::De)), "Freier Punkt 1");
}

/// Returns a logger whose pilot added the task point "Utscheid" during a provisional takeoff.
fn task_change_during_a_provisional_takeoff() -> Logger {
    let mut logger = Logger::new();
    logger.add_task_point("Start", 50., 6.);
    logger.add_task_point("Finish", 51., 6.);
    logger.stand(60);
    logger.fly(8, 15., 0.);
    assert!(logger.files.is_empty());
    logger.add_task_point("Utscheid", 49.9904, 6.3512);
    logger
}

#[test]
fn task_change_during_a_provisional_takeoff_does_not_affect_the_file() {
    let mut logger = task_change_during_a_provisional_takeoff();
    logger.take_off();

    insta::assert_snapshot!(logger.files[0].declaration().join("\n"), @"
    C010126120001000000000100
    C0000000N00000000ETAKEOFF
    C5000000N00600000EStart
    C5100000N00600000EFinish
    C0000000N00000000ELANDING
    ");
}

#[test]
fn file_declares_a_task_change_during_a_takeoff_that_disappears() {
    let mut logger = task_change_during_a_provisional_takeoff();
    logger.fly(2, 8., 0.);
    logger.stand(60);
    assert!(logger.files.is_empty());
    logger.take_off();

    insta::assert_snapshot!(logger.files[0].declaration().join("\n"), @"
    C010126120019000000000101
    C0000000N00000000ETAKEOFF
    C5000000N00600000EStart
    C5100000N00600000EFinish
    C4959424N00621072EUtscheid
    C0000000N00000000ELANDING
    ");
}

#[test]
fn short_stop_on_the_ground_continues_the_file() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.stand(120);
    logger.take_off();

    let [file] = &logger.files[..] else {
        panic!("both flights should be in one file");
    };
    assert_eq!(
        file.comments(),
        ["LXUPTAKEOFF:120103", "LXUPTAKEOFF:120513"]
    );
}

#[test]
fn start_in_the_air_has_no_takeoff() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);

    insta::assert_snapshot!(logger.files[0].summary());
}

#[test]
fn file_without_a_landing_stays_open() {
    let mut logger = Logger::new();
    logger.fly(3_600, 30., 0.);

    assert_eq!(logger.files.len(), 1);
    assert!(!logger.files[0].is_complete);
    assert_no_gap(&logger.files[0]);
}

#[test]
fn slow_movement_after_the_landing_delays_the_end() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.stand(240);
    logger.fly(20, 1., 0.);
    // The first meters of the movement are more than 15 m from the last position.
    logger.stand(280);
    assert!(!logger.files[0].is_complete);

    logger.stand(10);
    assert!(logger.files[0].is_complete);
}

#[test]
fn drifting_gnss_altitude_delays_the_end_only_without_a_pressure_altitude() {
    for (has_pressure_altitude, is_complete) in [(false, false), (true, true)] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.fly_with(400, (0., 0.5), |fix| {
            let pressure = has_pressure_altitude.then(|| pgrmz(150.));
            rmc_and_gga(fix) + &pressure.unwrap_or_default()
        });
        assert_eq!(logger.files[0].is_complete, is_complete);
    }
}

#[test]
fn pressure_altitude_change_across_a_gap_is_no_climb() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    // Each value is also the nearest one of the fixes 1 s before and after it. The fixes between them
    // have none.
    for block in 0..80 {
        logger.stand(4);
        let altitude = 100. * f64::from(block);
        logger.step(0., 0., |fix| rmc_and_gga(fix) + &pgrmz(altitude));
    }

    let file = &logger.files[0];
    assert!(file.is_complete);
    assert!(file.pressure_altitudes().contains(&"00200"));
}

#[test]
fn change_of_the_pressure_altitude_source_is_no_climb() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    for second in 0..400 {
        logger.step(0., 0., rmc_and_gga);
        logger.send_from(1, pgrmz(200.));
        // Navigation selects the first device for 3 s after each of its values.
        if second % 5 == 0 {
            logger.send(pgrmz(100.));
        }
    }

    let file = &logger.files[0];
    assert!(file.is_complete);
    let altitudes = file.pressure_altitudes();
    assert!(altitudes.contains(&"00100") && altitudes.contains(&"00200"));
}

#[test]
fn time_without_fixes_after_the_landing_ends_the_file() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.stand(60);
    logger.wait(200_000);
    assert!(!logger.files[0].is_complete);

    logger.wait(100_000);
    assert!(logger.files[0].is_complete);
}

#[test]
fn flight_after_a_sleep_of_the_device_gets_a_new_file() {
    for pause in [HOUR, 4 * HOUR] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(60);
        let last = logger.fix.utc;
        // The monotonic clock stops during the sleep.
        logger.jump(pause);
        logger.fly(60, 30., 0.);

        let [first, second] = &logger.files[..] else {
            panic!("each flight should have a file");
        };
        assert_eq!(first.comments().last(), Some(&"LXUPEND:LANDING,120307"));
        let last = GpsFix {
            utc: last,
            ..logger.fix
        }
        .time();
        assert_some!(first.times().last().filter(|time| last.starts_with(**time)));
        assert!(second.comments().iter().all(|it| !it.contains("END")));
    }
}

#[test]
fn pause_of_three_hours_between_two_fixes_starts_a_new_file() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.jump(3 * HOUR - 1_000);
    logger.fly(60, 30., 0.);

    let files: Vec<_> = logger.files.iter().map(File::summary).collect();
    insta::assert_snapshot!(files.join("\n\n"));
}

#[test]
fn shorter_pause_continues_the_file() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.jump(3 * HOUR - 2_000);
    logger.fly(60, 30., 0.);

    assert_eq!(logger.files.len(), 1);
    assert_eq!(logger.files[0].fixes().len(), 118);
}

#[test]
fn three_hours_without_a_fix_end_the_file() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.wait(3 * HOUR as u64 - 1_000);
    assert!(!logger.files[0].is_complete);

    logger.wait(1_000);
    assert!(logger.files[0].is_complete);
    assert_eq!(logger.files[0].comments(), ["LXUPEND:LONG PAUSE"]);
    assert_eq!(logger.files[0].fixes().len(), 60);
}

#[test]
fn lost_gnss_leaves_a_gap() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.fly_with(120, (30., 0.), |fix| fix.gga_with(0));
    logger.fly(60, 30., 0.);

    assert_eq!(logger.files.len(), 1);
    // The newest two fixes are held.
    assert_eq!(logger.files[0].fixes().len(), 118);
}

#[test]
fn lost_gnss_gives_one_record_for_each_second_with_a_pressure_altitude() {
    let mut logger = Logger::new();
    logger.jump(250);
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    logger.fly_with(3, (30., 2.), pressure);
    // Without a new pressure altitude, the file has a gap.
    logger.fly_with(2, (30., 2.), |_| String::new());
    logger.fly_with(3, (30., 2.), pressure);
    logger.fly_with(5, (30., 2.), fix_and_pressure);

    let file = &logger.files[0];
    insta::assert_snapshot!(file.fixes()[18..].join("\n"), @"
    B1200195000308N00611160EA0015000248???08???250
    B1200205000324N00611160EA0015000248???08???250
    B1200215000324N00611160EV0015200000???00???250
    B1200225000324N00611160EV0015400000???00???250
    B1200235000324N00611160EV0015600000???00???250
    B1200265000324N00611160EV0016200000???00???250
    B1200275000324N00611160EV0016400000???00???250
    B1200285000324N00611160EV0016600000???00???250
    B1200295000470N00611160EA0016800266???08???250
    B1200305000486N00611160EA0017000268???08???250
    B1200315000502N00611160EA0017200270???08???250
    ");
}

#[test]
fn position_that_is_no_fix_gives_records_with_the_last_fix() {
    let mut logger = Logger::new();
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    logger.fly_with(10, (30., 0.), |fix| {
        fix.gga_with(0) + &fix.rmc_with(&fix.date(), "E") + &pressure(fix)
    });
    logger.write_held_fixes();

    let file = &logger.files[0];
    assert_no_gap(file);
    let fixes = file.fixes();
    assert_eq!(fixes.len(), 30);
    assert!(fixes[19..].iter().all(|it| it[7..24] == fixes[19][7..24]));
}

#[test]
fn late_fix_replaces_the_record_for_a_loss_of_gnss() {
    // The delays are in milliseconds.
    for (delay, is_lost) in [(500, false), (1_250, false), (1_750, true)] {
        let mut logger = Logger::new();
        logger.fly_with(20, (30., 0.), fix_and_pressure);
        logger.step(30., 0., pressure);
        let fix = logger.fix;
        logger.wait(delay);
        logger.send(rmc_and_gga(&fix));
        logger.write_held_fixes();

        let file = &logger.files[0];
        assert_eq!(file.fixes().len(), 21, "{delay}");
        assert_eq!(!file.lost_times().is_empty(), is_lost, "{delay}");
    }
}

#[test]
fn fixes_without_a_delay_give_no_record_for_a_loss_of_gnss() {
    let mut logger = Logger::new();
    logger.jump(-1);
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    // No fix is in the second between these two fixes.
    logger.jump(2);
    logger.fly_with(5, (30., 0.), fix_and_pressure);
    logger.interval = 2_000;
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    logger.interval = 100;
    logger.fly_with(20, (30., 0.), fix_and_pressure);

    let lost = logger.files[0].lost_times();
    assert_eq!(lost, [""; 0]);
}

#[test]
fn fixes_after_a_loss_of_gnss_are_later_than_its_records() {
    let mut logger = Logger::new();
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    logger.fly_with(10, (30., 0.), pressure);
    // The receiver now sends its fixes 5 s late, and then loses GNSS again.
    logger.jump(-5_000);
    logger.fly_with(3, (30., 0.), fix_and_pressure);
    logger.fly_with(10, (30., 0.), pressure);
    logger.fly_with(5, (30., 0.), fix_and_pressure);

    assert_eq!(logger.files[0].fixes().len(), 20 + 10 + 11);
    assert_no_gap(&logger.files[0]);
}

#[test]
fn future_time_before_a_loss_of_gnss_does_not_prevent_its_records() {
    let mut logger = Logger::new();
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    logger.step(30., 0., |fix| {
        let wrong = GpsFix {
            utc: fix.utc + HOUR,
            ..*fix
        };
        fix_and_pressure(&wrong)
    });
    logger.fly_with(10, (30., 0.), pressure);
    logger.fly_with(5, (30., 0.), fix_and_pressure);

    let lost = logger.files[0].lost_times();
    assert_eq!((lost.len(), lost[0]), (10, "120022"));
}

#[test]
fn loss_of_gnss_over_midnight_continues_on_the_next_day() {
    let mut logger = Logger::at_utc(NOON + 12 * HOUR - 25_000);
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    logger.fly_with(10, (30., 0.), pressure);
    logger.fly_with(5, (30., 0.), fix_and_pressure);

    assert_eq!(logger.files.len(), 1);
    let times = logger.files[0].times();
    assert_eq!(times.len(), 33);
    assert_eq!(times[23..26], ["235959", "000000", "000001"]);
}

#[test]
fn loss_of_gnss_in_flight_is_no_landing() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.fly_with(60, (30., 2.), fix_and_pressure);
    logger.fly_with(1_200, (30., 0.), pressure);
    logger.fly_with(60, (30., 0.), fix_and_pressure);

    let file = &logger.files[0];
    assert_no_gap(file);
    assert_eq!(file.comments(), ["LXUPTAKEOFF:120103"]);
}

#[test]
fn loss_of_gnss_ends_the_file_after_three_hours() {
    let mut logger = Logger::new();
    logger.fly_with(60, (30., 0.), fix_and_pressure);
    logger.fly_with(3 * 3_600 + 60, (0., 0.), pressure);
    logger.fly_with(60, (30., 0.), fix_and_pressure);

    let [first, second] = &logger.files[..] else {
        panic!("the long pause should start a new file");
    };
    assert_no_gap(first);
    assert_eq!(first.times().last(), Some(&"150059"));
    assert_eq!(first.comments(), ["LXUPEND:LONG PAUSE"]);
    assert_eq!(second.lost_times(), [""; 0]);
}

#[test]
fn loss_of_gnss_after_the_landing_ends_the_file() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.fly_with(60, (0., 0.), fix_and_pressure);
    logger.fly_with(400, (0., 0.), pressure);

    let file = &logger.files[0];
    assert!(file.is_complete);
    assert_no_gap(file);
    // The standstill starts at 12:03:07.
    assert_eq!(file.times().last(), Some(&"120806"));
}

#[test]
fn records_for_a_loss_of_gnss_are_no_movement() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.fly_with(60, (0., 0.), fix_and_pressure);
    // Single fixes at different places follow after some minutes.
    for _ in 0..2 {
        logger.fly_with(210, (0.2, 0.), pressure);
        logger.step(0., 0., fix_and_pressure);
    }

    // The last fix before the first of these places is at 12:04:10.
    let file = &logger.files[0];
    assert!(file.is_complete);
    assert_eq!(file.times().last(), Some(&"120909"));
}

#[test]
fn parked_source_without_an_altitude_ends_the_file() {
    let mut logger = Logger::new();
    let sentences = |fix: &GpsFix| fix.rmc() + &pressure(fix);
    logger.fly_with(60, (0., 0.), sentences);
    logger.fly_with(60, (30., 2.), sentences);
    logger.fly_with(60, (30., -2.), sentences);
    for speed in [25., 20., 15., 10., 5.] {
        logger.fly_with(2, (speed, 0.), sentences);
    }
    logger.fly_with(310, (0., 0.), sentences);

    assert!(logger.files[0].is_complete);
    assert_eq!(logger.files[0].lost_times(), [""; 0]);
}

#[test]
fn file_contains_the_loss_of_gnss_before_the_takeoff() {
    let mut logger = Logger::new();
    logger.fly_with(60, (0., 0.), fix_and_pressure);
    logger.fly_with(20, (0., 0.), pressure);
    logger.fly_with(60, (30., 2.), fix_and_pressure);

    assert_no_gap(&logger.files[0]);
    assert_eq!(logger.files[0].lost_times().len(), 20);
}

#[test]
fn file_does_not_begin_with_a_loss_of_gnss() {
    let mut logger = Logger::new();
    let sentences = |fix: &GpsFix| fix.rmc() + &pressure(fix);
    logger.fly_with(20, (0., 0.), sentences);
    logger.fly_with(140, (0., 0.), pressure);
    logger.fly_with(60, (30., 2.), sentences);

    let file = &logger.files[0];
    assert_eq!(file.times()[0], "120241");
    assert_eq!(file.lost_times(), [""; 0]);
}

#[test]
fn no_record_for_a_loss_of_gnss_is_before_the_first_fix() {
    let mut logger = Logger::new();
    logger.fly_with(20, (30., 0.), pressure);
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    logger.write_held_fixes();
    logger.restart(0);
    logger.fly_with(20, (30., 0.), pressure);
    logger.fly_with(20, (30., 0.), fix_and_pressure);

    assert_eq!(logger.files[0].fixes().len(), 20 + 18);
    assert_eq!(logger.files[0].lost_times(), [""; 0]);
}

#[test]
fn wrong_time_before_a_loss_of_gnss_does_not_hide_the_takeoff() {
    let mut logger = Logger::at_utc(NOON + 20 * 60_000);
    logger.fly_with(60, (0., 0.), fix_and_pressure);
    logger.fly_with(1_500, (0., 0.), pressure);
    logger.jump(-20 * 60_000);
    logger.fly_with(60, (0., 0.), fix_and_pressure);
    logger.fly_with(60, (30., 2.), fix_and_pressure);

    assert_eq!(logger.files[0].comments(), ["LXUPTAKEOFF:122703"]);
    assert!(logger.files[0].times().is_sorted_by(|a, b| a < b));
}

#[test]
fn stop_writes_the_waiting_records_for_a_loss_of_gnss() {
    let mut logger = Logger::new();
    logger.fly_with(20, (30., 0.), fix_and_pressure);
    logger.fly_with(5, (30., 0.), pressure);
    logger.wait(500);
    logger.apply(StopIgcLog);

    assert_eq!(logger.files[0].fixes().len(), 25);
    assert_no_gap(&logger.files[0]);
}

#[test]
fn order_of_the_sentences_does_not_matter() {
    let record = |sentences: fn(&GpsFix) -> String| {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.fly_with(60, (30., 2.), sentences);
        logger.files.remove(0).text
    };

    let expected = record(rmc_and_gga);
    assert_eq!(record(|fix| fix.gga() + &fix.rmc()), expected);
}

#[test]
fn second_sentence_can_arrive_until_the_end_of_the_hold_time() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    for (delay, validity) in [(1_250, "A"), (1_750, "V")] {
        logger.step(30., 0., GpsFix::rmc);
        let fix = logger.fix;
        logger.wait(delay);
        logger.send(fix.gga());
        logger.wait(2_000 - delay);

        logger.jump(1_000);
        let record = *logger.files[0].fixes().last().unwrap();
        assert_eq!(&record[1..7], &fix.time()[..6]);
        assert_eq!(&record[24..25], validity, "{delay}");
    }
}

#[test]
fn fast_source_gives_the_first_fix_of_each_second() {
    let mut logger = Logger::new();
    logger.jump(350);
    logger.interval = 100;
    logger.fly(60, 30., 0.);

    let file = &logger.files[0];
    assert_no_gap(file);
    let fractions: Vec<_> = file.fixes().iter().map(|it| &it[43..]).collect();
    assert_eq!(fractions[0], "450");
    assert!(fractions[1..].iter().all(|fraction| *fraction == "050"));
}

#[test]
fn fix_without_an_altitude_is_not_valid() {
    let mut logger = Logger::new();
    logger.fly_with(5, (30., 0.), GpsFix::rmc);
    logger.fly(20, 30., 0.);
    logger.step(30., 0., GpsFix::rmc);
    logger.fly(5, 30., 0.);

    insta::assert_snapshot!(logger.files[0].text);
}

#[test]
fn file_of_a_source_without_altitude_begins_with_the_first_record() {
    let mut logger = Logger::new();
    logger.fly_with(60, (30., 0.), GpsFix::rmc);

    let file = &logger.files[0];
    assert_eq!(file.times()[0], "120001");
    assert!(!file.text.contains("BFI"));
}

#[test]
fn estimated_and_manual_positions_are_not_fixes() {
    let sentences: [fn(&GpsFix) -> String; 4] = [
        |fix| fix.rmc_with(&fix.date(), "E") + &fix.gga(),
        |fix| fix.gga() + &fix.rmc_with(&fix.date(), "M"),
        |fix| fix.rmc() + &fix.gga_with(6),
        |fix| fix.gga_with(0) + &fix.rmc(),
    ];
    for sentences in sentences {
        let mut logger = Logger::new();
        logger.fly_with(60, (30., 0.), sentences);
        assert!(logger.files.is_empty());
    }
}

#[test]
fn simulated_positions_are_fixes() {
    let mut logger = Logger::new();
    logger.fly_with(60, (30., 0.), |fix| {
        fix.rmc_with(&fix.date(), "S") + &fix.gga_with(8)
    });

    assert_eq!(logger.files.len(), 1);
}

#[test]
fn late_fix_is_dropped() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    let late = GpsFix {
        utc: logger.fix.utc - 10_000,
        ..logger.fix
    };
    logger.send(rmc_and_gga(&late));
    logger.fly(60, 30., 0.);

    assert_eq!(logger.files.len(), 1);
    assert_no_gap(&logger.files[0]);
}

#[test]
fn time_that_goes_back_keeps_an_open_file() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.jump(-HOUR);
    logger.fly(60, 30., 0.);
    assert_eq!(logger.files.len(), 1);
    assert_eq!(logger.files[0].fixes().len(), 60);

    logger.jump(HOUR);
    logger.fly(60, 30., 0.);
    assert_eq!(logger.files.len(), 1);
    assert_eq!(logger.files[0].fixes().len(), 118);
}

#[test]
fn time_that_goes_back_before_the_takeoff_clears_the_memory() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.jump(-DAY);
    logger.stand(60);
    logger.take_off();

    let file = &logger.files[0];
    assert_eq!(file.name, "2025-12-31-XUP-K7M2QX-01.igc");
    assert_eq!(file.times()[0], "120101");
    assert_no_gap(file);
}

#[test]
fn single_fix_with_a_future_time_is_dropped() {
    for seconds in [20, 60] {
        let mut logger = Logger::new();
        logger.fly(seconds, 30., 0.);
        let wrong = GpsFix {
            utc: logger.fix.utc + DAY,
            ..logger.fix
        };
        logger.send(rmc_and_gga(&wrong));
        logger.fly(60, 30., 0.);

        assert_eq!(logger.files.len(), 1);
        assert_eq!(logger.files[0].name, "2026-01-01-XUP-K7M2QX-01.igc");
        assert_no_gap(&logger.files[0]);
    }
}

#[test]
fn wrong_time_after_the_app_start_does_not_prevent_the_file() {
    let mut logger = Logger::at_utc(NOON + 30 * DAY);
    logger.stand(10);
    logger.jump(-30 * DAY);
    logger.stand(60);
    logger.take_off();

    assert_eq!(logger.files[0].name, "2026-01-01-XUP-K7M2QX-01.igc");
}

#[test]
fn later_fix_after_a_gap_continues_the_file() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    // The device clock also advances, so the fix has the expected time.
    logger.wait(60_000);
    logger.jump(60_000);
    logger.fly(10, 30., 0.);

    assert_eq!(logger.files[0].fixes().len(), 68);
}

#[test]
fn flight_over_midnight_keeps_the_date_of_its_first_fix() {
    let mut logger = Logger::at_utc(NOON + 12 * HOUR - 60_000);
    // The time of the first sentence after midnight has no date.
    logger.fly_with(120, (30., 0.), |fix| fix.gga() + &fix.rmc());

    let file = &logger.files[0];
    assert_eq!(file.name, "2026-01-01-XUP-K7M2QX-01.igc");
    assert_eq!(file.fixes().len(), 118);
    assert_eq!(file.times().last(), Some(&"000058"));
}

#[test]
fn sentences_without_a_date_use_the_device_clock() {
    let mut logger = Logger::new();
    // The device clock is 3 minutes slow.
    let utc = crate::UtcInstant::from_unix_milliseconds(NOON - 180_000);
    logger.apply(UtcTick::new(utc));
    logger.fly_with(60, (30., 0.), GpsFix::gga);

    let file = &logger.files[0];
    assert_eq!(file.name, "2026-01-01-XUP-K7M2QX-01.igc");
    assert_eq!(file.times()[0], "120001");
}

#[test]
fn wrong_date_of_the_device_does_not_affect_an_open_file() {
    for days in [-1, 1] {
        let mut logger = Logger::new();
        let utc = crate::UtcInstant::from_unix_milliseconds(NOON + days * DAY);
        logger.apply(UtcTick::new(utc));
        logger.fly(60, 30., 0.);
        logger.wait(5_000);
        logger.jump(5_000);
        logger.fly_with(10, (30., 0.), GpsFix::gga);
        logger.fly(10, 30., 0.);

        assert_eq!(logger.files.len(), 1);
        assert_eq!(logger.files[0].fixes().len(), 78);
    }
}

#[test]
fn file_continues_with_another_source() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    // Navigation uses the second device when the first one is silent for 3 s, so 2 fixes are missing.
    for _ in 0..10 {
        logger.step(30., 0., |_| String::new());
        logger.send_from(1, rmc_and_gga(&logger.fix));
    }
    logger.fly(10, 30., 0.);

    assert_eq!(logger.files.len(), 1);
    let times = logger.files[0].times();
    // The newest two fixes are held.
    assert_eq!(times.len(), 60 + 8 + 8);
    assert!(times.is_sorted());
}

#[test]
fn sentences_of_an_unselected_source_are_ignored() {
    let mut logger = Logger::new();
    for _ in 0..60 {
        logger.step(30., 0., rmc_and_gga);
        let other = GpsFix {
            north: 0.,
            altitude: 9_000.,
            utc: logger.fix.utc + 500,
        };
        logger.send_from(1, rmc_and_gga(&other));
    }

    let expected = {
        let mut logger = Logger::new();
        logger.fly(60, 30., 0.);
        logger.files.remove(0).text
    };
    assert_eq!(logger.files[0].text, expected);
}

#[test]
fn record_has_the_nearest_pressure_altitude_within_one_second() {
    // The arrival times are in milliseconds after the arrival of the fix.
    let cases: [(&[(i64, f64)], &str); 9] = [
        (&[(-1_000, 500.)], "00500"),
        (&[(-1_001, 500.)], "00000"),
        (&[(1_000, 500.)], "00500"),
        (&[(1_001, 500.)], "00000"),
        (&[(-600, 500.), (400, 600.)], "00600"),
        (&[(-400, 500.), (600, 600.)], "00500"),
        (&[(-900, 400.), (-200, 500.), (300, 600.)], "00500"),
        (&[(0, -50.4)], "-0050"),
        (&[(0, 40_000.)], "00000"),
    ];
    for (altitudes, expected) in cases {
        let mut logger = Logger::new();
        logger.fly(60, 30., 0.);
        let fix_at = logger.at as i64 + 2_000;
        logger.jump(2_000);
        let mut inputs = vec![(0, rmc_and_gga(&logger.fix))];
        inputs.extend(altitudes.iter().map(|(offset, it)| (*offset, pgrmz(*it))));
        inputs.sort_by_key(|(offset, _)| *offset);
        for (offset, sentences) in inputs {
            logger.wait((fix_at + offset) as u64 - logger.at);
            logger.send(sentences);
        }
        logger.wait(1_500);

        // The seconds before and after the fix can also have a record.
        let file = &logger.files[0];
        let index = assert_some!(file.times().iter().position(|time| *time == "120102"));
        assert_eq!(file.pressure_altitudes()[index], expected, "{altitudes:?}");
    }
}

#[test]
fn pressure_altitude_comes_from_the_source_that_navigation_selects() {
    let mut logger = Logger::new();
    for second in 0..60 {
        logger.step(30., 0., rmc_and_gga);
        logger.send_from(1, pgrmz(200.));
        if (20..40).contains(&second) {
            logger.send(pgrmz(100.));
        }
    }

    let altitudes = logger.files[0].pressure_altitudes();
    let runs = altitudes.chunk_by(|a, b| a == b);
    let runs: Vec<_> = runs.map(|run| (run[0], run.len())).collect();
    // The first device is selected from its first value until its last one is 3 s old. A fix that
    // still waits then gets the value that the second device sent for it.
    let expected = [("00200", 21), ("00100", 20), ("00200", 17)];
    assert_eq!(runs, expected);
}

#[test]
fn file_starts_with_the_two_minutes_before_the_confirmation() {
    let mut logger = Logger::new();
    logger.stand(1_000);
    logger.take_off();

    let file = &logger.files[0];
    let takeoff = file.text.find("LXUPTAKEOFF").unwrap();
    let memory = file.text[..takeoff].lines();
    assert_eq!(memory.filter(|line| line.starts_with('B')).count(), 121);
}

#[test]
fn recorded_flarm_data_gives_one_record_for_each_fix() {
    let recording =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/flight_1.nmea");
    let recording = assert_ok!(std::fs::read_to_string(recording));
    let mut logger = Logger::new();
    for line in recording.split_inclusive('\n') {
        if line.starts_with("$GPRMC") {
            logger.wait(1_000);
        }
        logger.send(line);
    }
    logger.wait(2_000);

    insta::assert_snapshot!(logger.files[0].summary());
}

#[test]
fn copies_of_the_core_write_no_file() {
    let mut logger = Logger::new();
    let copy = logger.core.apply(CopySetup, at(0)).response;
    let restarted = logger.core.apply(RestartWithSetup, at(0)).response;
    let new = Core::new(config());

    for core in [copy, restarted, new] {
        let mut logger = Logger {
            core,
            ..Logger::new()
        };
        if logger
            .core
            .external_device_position(logger.devices[0])
            .is_none()
        {
            let device = AddExternalDevice::new(ConnectionSpec::tcp("replay", 0));
            logger.devices[0] = logger.core.apply(device, at(0)).response;
        }
        logger.fly(60, 30., 0.);
        assert_some!(instruments(&logger.core).gps);
        assert!(logger.files.is_empty());
    }
}

#[test]
fn stop_in_flight_ends_the_file_until_the_next_takeoff() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.apply(StopIgcLog);
    logger.fly(60, 30., 0.);
    logger.land();
    logger.stand(30);
    logger.take_off();

    let files: Vec<_> = logger.files.iter().map(File::summary).collect();
    insta::assert_snapshot!(files.join("\n\n"));
}

#[test]
fn stop_after_the_landing_does_not_prevent_the_next_file() {
    // The next takeoff can start before the stop. After 9 s, it is confirmed.
    for roll in [0, 5, 8] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(30);
        logger.fly(roll, 30., 2.);
        logger.apply(StopIgcLog);
        logger.take_off();

        let [first, second] = &logger.files[..] else {
            panic!("each flight should have a file");
        };
        assert_eq!(first.comments(), ["LXUPTAKEOFF:120103", "LXUPEND:STOPPED"]);
        assert_eq!(second.comments(), ["LXUPTAKEOFF:120343"]);
        // The first fix is from the landing.
        assert_eq!(second.times()[0], "120307");
    }
}

/// A hover of more than 10 s is a provisional landing.
#[test]
fn stop_holds_while_the_glider_hovers() {
    for (before, after) in [(0, 14), (14, 0), (7, 7)] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        // A sudden standstill would count as a GPS error.
        for speed in [20., 10., 5.] {
            logger.fly(2, speed, 0.);
        }
        logger.stand(before);
        logger.apply(StopIgcLog);
        logger.stand(after);
        logger.fly(60, 30., 0.);

        assert_eq!(logger.files.len(), 1, "{before}, {after}");
    }
}

#[test]
fn stop_holds_for_a_pause_of_less_than_three_hours() {
    for (pause, files) in [(3 * HOUR - 2_000, 1), (3 * HOUR, 2)] {
        let mut logger = Logger::new();
        logger.fly(60, 30., 0.);
        logger.apply(StopIgcLog);
        logger.jump(pause);
        logger.fly(60, 30., 0.);

        assert_eq!(logger.files.len(), files, "{pause}");
    }
}

#[test]
fn stop_writes_the_fixes_that_wait() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.apply(StopIgcLog);

    let file = &logger.files[0];
    assert!(file.is_complete);
    assert_eq!(file.times().last(), Some(&"120100"));
    assert!(file.text.ends_with("LXUPEND:STOPPED\r\n"));
}

#[test]
fn stop_without_an_open_file_has_no_effect() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.apply(StopIgcLog);
    logger.take_off();
    logger.apply(StopIgcLog);
    logger.apply(StopIgcLog);
    logger.land();
    logger.stand(30);
    logger.apply(StopIgcLog);
    logger.take_off();

    let stopped = ["LXUPTAKEOFF:120103", "LXUPEND:STOPPED"];
    assert_eq!(logger.files.len(), 2);
    assert_eq!(logger.files[0].comments(), stopped);
}

#[test]
fn stop_does_not_change_a_file_that_a_long_pause_ends() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.jump(4 * HOUR);
    // Both fixes still wait. The second one confirms the pause.
    logger.fly(2, 30., 0.);
    logger.apply(StopIgcLog);
    logger.fly(60, 30., 0.);

    assert_eq!(logger.files.len(), 2);
    assert_eq!(logger.files[0].comments(), ["LXUPEND:LONG PAUSE"]);
}

#[test]
fn stop_without_an_open_file_keeps_the_fix_that_waits() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.step(0., 0., GpsFix::rmc);
    logger.apply(StopIgcLog);
    logger.send(logger.fix.gga());
    logger.take_off();

    // A record without the GGA sentence would have the validity `V`.
    let fixes = logger.files[0].fixes();
    assert!(fixes.iter().all(|line| &line[24..25] == "A"));
}

#[test]
fn stop_before_the_first_fix_after_a_restart_holds_for_three_hours() {
    for (pause, files) in [(HOUR, 1), (4 * HOUR, 2)] {
        let mut logger = Logger::new();
        logger.fly(60, 30., 0.);
        logger.restart(pause);
        logger.apply(StopIgcLog);
        logger.fly(60, 30., 0.);

        assert_eq!(logger.files.len(), files, "{pause}");
        assert_eq!(logger.files[0].comments(), ["LXUPEND:STOPPED"]);
    }
}

#[test]
fn stop_after_the_landing_and_a_restart_does_not_affect_the_next_file() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.stand(60);
    logger.restart(HOUR);
    logger.apply(StopIgcLog);
    logger.fly(60, 30., 0.);

    let [first, second] = &logger.files[..] else {
        panic!("each flight should have a file");
    };
    assert_eq!(first.comments().last(), Some(&"LXUPEND:STOPPED"));
    // The app did not see the takeoff.
    assert_eq!(second.comments(), [""; 0]);
}

#[test]
fn stop_in_flight_holds_after_a_restart_for_three_hours() {
    for (pause, files) in [(HOUR, 1), (4 * HOUR, 2)] {
        let mut logger = Logger::new();
        logger.fly(60, 30., 0.);
        logger.apply(StopIgcLog);
        logger.restart(pause);
        logger.fly(60, 30., 0.);

        assert_eq!(logger.files.len(), files, "{pause}");
    }
}

#[test]
fn landing_after_a_restart_ends_the_stop() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.apply(StopIgcLog);
    logger.restart(HOUR);
    logger.land();
    logger.stand(30);
    logger.take_off();

    let [_, second] = &logger.files[..] else {
        panic!("each flight should have a file");
    };
    // The first fix is from the landing.
    assert_eq!(second.times()[0], "130307");
}

/// The first flight has a landing roll before the standstill. A landing is provisional after 10 s.
#[test]
fn stop_on_the_ground_does_not_hold_after_a_restart() {
    let cases = [(5, 1), (12, 2), (60, 2)];
    let cases = cases.map(|case| [(case, false), (case, true)]);
    for ((standstill, files), restart_first) in cases.into_iter().flatten() {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(standstill);
        if restart_first {
            logger.write_held_fixes();
            logger.restart(HOUR);
            logger.apply(StopIgcLog);
        } else {
            logger.apply(StopIgcLog);
            logger.restart(HOUR);
        }
        logger.fly(60, 30., 0.);

        assert_eq!(logger.files.len(), files, "{standstill}, {restart_first}");
        // The app did not see the takeoff.
        assert_eq!(logger.files[files - 1].text.contains("TAKEOFF"), files == 1);
    }
}

#[test]
fn stop_in_a_takeoff_roll_does_not_hold_after_a_restart() {
    for roll in [5, 8] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(30);
        logger.fly(roll, 30., 2.);
        logger.apply(StopIgcLog);
        logger.restart(HOUR);
        logger.fly(60, 30., 0.);

        assert_eq!(logger.files.len(), 2, "{roll}");
    }
}

/// A landing is provisional after a standstill of 10 s and confirmed after 15 s.
#[test]
fn quit_on_the_ground_ends_the_file_with_the_landing() {
    for (standstill, restart_first) in [(12, false), (60, false), (12, true), (60, true)] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(standstill);
        if restart_first {
            logger.write_held_fixes();
            logger.restart(HOUR);
        }
        logger.apply(EndLandedIgcLog);

        let file = &logger.files[0];
        assert!(file.is_complete, "{standstill}, {restart_first}");
        assert_eq!(
            file.comments(),
            ["LXUPTAKEOFF:120103", "LXUPEND:LANDING,120307"]
        );

        logger.restart(HOUR);
        logger.fly(60, 30., 0.);
        assert_eq!(logger.files.len(), 2, "{standstill}, {restart_first}");
    }
}

#[test]
fn quit_on_the_ground_writes_the_fixes_that_wait() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.stand(60);
    logger.apply(EndLandedIgcLog);

    assert_eq!(logger.files[0].times().last(), Some(&"120410"));
}

#[test]
fn quit_in_flight_keeps_the_file_for_the_next_start() {
    // In flight, and in the landing roll before the landing is provisional.
    for landing in [false, true] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        if landing {
            logger.land();
            logger.stand(5);
        }
        logger.apply(EndLandedIgcLog);
        assert!(!logger.files[0].is_complete);

        logger.restart(60_000);
        logger.fly(60, 30., 0.);
        assert_eq!(logger.files.len(), 1);
    }
}

#[test]
fn quit_without_an_open_file_has_no_effect() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.apply(EndLandedIgcLog);
    logger.take_off();

    assert_eq!(logger.files.len(), 1);
    assert_eq!(logger.files[0].comments(), ["LXUPTAKEOFF:120103"]);
}

#[test]
fn restart_gives_the_same_file_as_a_gap() {
    // Directly after the first takeoff, in flight, in the landing roll, before and after the landing is
    // confirmed, in the second takeoff roll, in flight, and before the end.
    for second in [75, 150, 185, 195, 250, 315, 370, 500] {
        for pause in [0, 60_000] {
            let expected = two_flights(second, |logger| {
                logger.write_held_fixes();
                logger.jump(pause);
            });
            let restarted = two_flights(second, |logger| {
                logger.write_held_fixes();
                logger.restart(pause);
            });
            assert_eq!(restarted, expected, "{second}, {pause}");
        }
    }
}

#[test]
fn restart_after_a_loss_of_gnss_gives_the_same_file_as_a_gap() {
    for second in [75, 150, 185, 195, 250, 315, 370, 500] {
        for lost in [10, 100] {
            let lose_gnss = |logger: &mut Logger| {
                logger.fly_with(lost, (0., 0.), pressure);
                logger.write_held_fixes();
            };
            let expected = two_flights(second, lose_gnss);
            let restarted = two_flights(second, |logger| {
                lose_gnss(logger);
                logger.restart(0);
            });
            assert_eq!(restarted, expected, "{second}, {lost}");
            let records = expected.join("").matches("???00???").count();
            assert_eq!(records as i64, lost, "{second}");
        }
    }
}

#[test]
fn restart_in_flight_leaves_a_gap_and_keeps_the_header() {
    let mut logger = Logger::new();
    logger.add_task_point("Start", 50., 6.);
    logger.add_task_point("Finish", 51., 6.);
    logger.stand(60);
    logger.take_off();
    logger.write_held_fixes();
    let declaration = logger.files[0].declaration().join("\n");
    // Without a device clock, the task has no time.
    let first_fix = logger.files[0].times()[0];
    assert!(declaration.starts_with(&format!("C010126{first_fix}")));
    logger.restart(3 * HOUR - 4_000);
    logger.add_task_point("Other start", 52., 6.);
    logger.add_task_point("Other finish", 53., 6.);
    logger.name_pilot("Otto");
    logger.fly_ls_8(10, "D-0008", Some("aB"));
    logger.fly(60, 30., 0.);
    logger.land();
    logger.stand(310);

    let [file] = &logger.files[..] else {
        panic!("the flight should give one file");
    };
    assert!(file.is_complete);
    assert_eq!(
        file.names(),
        ["HFPLTPILOT:", "HFGTYGLIDERTYPE:", "HFGIDGLIDERID:"]
    );
    assert_eq!(file.declaration().len(), 5);
    assert_eq!(file.declaration().join("\n"), declaration);
    assert_eq!(file.text.matches("BFIUN").count(), 1);
    let times = file.times();
    assert!(times.windows(2).any(|pair| pair == ["120200", "150159"]));
}

#[test]
fn restart_after_three_hours_starts_a_new_file() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.write_held_fixes();
    logger.restart(3 * HOUR - 2_000);
    logger.fly(60, 30., 0.);

    let files: Vec<_> = logger.files.iter().map(File::summary).collect();
    insta::assert_snapshot!(files.join("\n\n"));
}

#[test]
fn restart_after_the_landing_ends_the_file() {
    // The app runs without a fix for the given time before the next flight. The file then ends before
    // the first fix.
    for wait in [0, 5 * 60_000] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(60);
        logger.restart(HOUR);
        logger.wait(wait);
        logger.jump(wait as i64);
        assert_eq!(logger.files[0].is_complete, wait > 0);
        logger.fly(60, 30., 0.);

        let [first, second] = &logger.files[..] else {
            panic!("each flight should have a file");
        };
        assert_eq!(first.comments().last(), Some(&"LXUPEND:LANDING,120307"));
        // The app did not see the takeoff.
        assert_eq!(second.comments(), [""; 0]);
    }
}

#[test]
fn restart_after_the_end_does_not_affect_the_next_file() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.stand(310);
    logger.restart(10_000);
    logger.fly(60, 30., 0.);

    let [_, second] = &logger.files[..] else {
        panic!("each flight should have a file");
    };
    assert_eq!(second.comments(), [""; 0]);
    assert_eq!(second.fixes().len(), 58);
}

#[test]
fn three_hours_without_a_fix_after_a_restart_end_the_file() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.restart(HOUR);
    logger.wait(3 * HOUR as u64 - 1_000);
    assert!(!logger.files[0].is_complete);

    logger.wait(1_000);
    assert!(logger.files[0].is_complete);
    assert_eq!(logger.files[0].comments(), ["LXUPEND:LONG PAUSE"]);
}

#[test]
fn line_that_was_lost_before_the_restart_is_written_again() {
    for (standstill, line) in [(45, "LXUPTAKEOFF:"), (310, "LXUPEND:")] {
        let mut logger = Logger::new();
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(standstill);
        let file = &mut logger.files[0];
        let start = file.text.find(line).unwrap();
        let end = start + file.text[start..].find('\n').unwrap() + 1;
        let expected = file.text[..end].to_owned();
        file.text.truncate(start);
        file.is_complete = false;
        logger.restart(0);
        logger.wait(2_000);

        assert_eq!(logger.files[0].text, expected);
    }
}

#[test]
fn first_fix_after_a_restart_needs_a_confirmation() {
    for error in [-DAY, DAY, 10_000] {
        let mut logger = Logger::new();
        logger.fly(60, 30., 0.);
        logger.write_held_fixes();
        logger.restart(0);
        let wrong = GpsFix {
            utc: logger.fix.utc + error,
            ..logger.fix
        };
        logger.send(rmc_and_gga(&wrong));
        logger.fly(60, 30., 0.);

        assert_eq!(logger.files.len(), 1);
        assert_eq!(logger.files[0].fixes().len(), 118);
    }
}

#[test]
fn earlier_time_after_a_restart_keeps_the_file() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.write_held_fixes();
    logger.restart(-HOUR);
    logger.fly(60, 30., 0.);

    assert_eq!(logger.files.len(), 1);
    assert_eq!(logger.files[0].fixes().len(), 60);
}

#[test]
fn fixes_without_a_date_use_the_device_clock_after_a_restart() {
    for (pause, dates) in [
        (HOUR, &["2026-01-01"][..]),
        (DAY, &["2026-01-01", "2026-01-02"]),
    ] {
        let mut logger = Logger::new();
        logger.fly(60, 30., 0.);
        logger.restart(pause);
        let utc = crate::UtcInstant::from_unix_milliseconds(logger.fix.utc);
        logger.apply(UtcTick::new(utc));
        logger.fly_with(60, (30., 0.), GpsFix::gga);

        let names: Vec<_> = logger.files.iter().map(|file| &file.name[..10]).collect();
        assert_eq!(names, dates);
    }
}

/// Returns the lines for a loss of GNSS from 1 s after the last fix in `text`.
fn gnss_loss(text: &str, seconds: u32) -> String {
    let last = text.lines().rfind(|line| line.starts_with('B')).unwrap();
    let time: u32 = last[1..7].parse().unwrap();
    let time = time / 10_000 * 3_600 + time / 100 % 100 * 60 + time % 100;
    let lines = (1..=seconds).map(|second| {
        let time = time + second;
        let (hour, minute, second) = (time / 3_600, time / 60 % 60, time % 60);
        let position = &last[7..24];
        let milliseconds = &last[43..];
        format!("B{hour:02}{minute:02}{second:02}{position}V0050000000???00???{milliseconds}\r\n")
    });
    lines.collect()
}

#[test]
fn pause_before_a_restart_does_not_include_a_loss_of_gnss() {
    // The records of the loss go to 13:01:10. The fixes of the first case start before that.
    for (pause, records) in [
        (HOUR, &[60 + 3_610 + 50][..]),
        (3 * HOUR, &[60 + 3_610, 58]),
    ] {
        let mut logger = Logger::new();
        logger.fly(60, 30., 0.);
        logger.write_held_fixes();
        let loss = gnss_loss(&logger.files[0].text, 3_610);
        logger.files[0].text += &loss;
        logger.restart(pause);
        logger.fly(60, 30., 0.);

        let counts: Vec<_> = logger.files.iter().map(|it| it.fixes().len()).collect();
        assert_eq!(counts, records);
        let times = logger.files[0].times();
        assert!(times.is_sorted_by(|a, b| a < b));
    }
}

/// Returns the takeoff as `<day>T<time>` and the duration in seconds.
fn flight_times(text: impl Into<Vec<u8>>) -> Option<(String, u64)> {
    let times = IgcFlightTimes::read(text.into())?;
    let takeoff = times.takeoff.unix_milliseconds() / 1_000;
    let takeoff = time::OffsetDateTime::from_unix_timestamp(takeoff).unwrap();
    let takeoff = format!("{}T{}", takeoff.day(), takeoff.time());
    Some((takeoff, times.duration.as_secs()))
}

#[test]
fn flight_goes_from_the_takeoff_to_the_landing() {
    let mut logger = Logger::new();
    logger.stand(60);
    logger.take_off();
    logger.land();
    logger.stand(60);
    // The landing is confirmed, but the file has no end yet.
    logger.write_held_fixes();
    let expected = ("1T12:01:03.0".to_owned(), 187);
    assert_some_eq!(flight_times(&*logger.files[0].text), expected);

    logger.stand(250);
    assert!(logger.files[0].is_complete);
    let expected = ("1T12:01:03.0".to_owned(), 124);
    assert_some_eq!(flight_times(&*logger.files[0].text), expected);
}

#[test]
fn flight_without_a_takeoff_and_a_landing_goes_from_the_first_to_the_last_fix() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.apply(StopIgcLog);

    let expected = ("1T12:00:01.0".to_owned(), 59);
    assert_some_eq!(flight_times(&*logger.files[0].text), expected);
}

#[test]
fn flight_times_ignore_a_loss_of_gnss() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    logger.write_held_fixes();
    let text = &logger.files[0].text;
    let expected = flight_times(&**text);

    assert_eq!(flight_times(text.clone() + &gnss_loss(text, 100)), expected);
}

#[test]
fn second_takeoff_in_a_file_does_not_change_the_takeoff_time() {
    let [text] = &two_flights(0, |_| {})[..] else {
        panic!("a short stop should not start a new file");
    };
    assert_eq!(text.matches("TAKEOFF").count(), 2);
    let (takeoff, _) = assert_some!(flight_times(&**text));
    assert_eq!(takeoff, "1T12:01:03.0");
}

#[test]
fn flight_times_have_the_correct_date_around_midnight() {
    // The takeoff, the first fix, the confirmation, and the landing are on different days.
    for before_midnight in [30, 62, 70, 100, 300] {
        let mut logger = Logger::at_utc(NOON + 12 * HOUR - before_midnight * 1_000);
        logger.stand(60);
        logger.take_off();
        logger.land();
        logger.stand(310);

        let takeoff = if before_midnight < 63 { 2 } else { 1 };
        let (time, duration) = assert_some!(flight_times(&*logger.files[0].text));
        assert!(time.starts_with(&takeoff.to_string()), "{time}");
        assert_eq!(duration, 124);
    }
}

#[test]
fn takeoff_can_be_before_the_first_fix() {
    let mut logger = Logger::at_utc(NOON + 12 * HOUR - 300_000);
    logger.stand(60);
    // A long roll without a climb delays the confirmation of the takeoff.
    logger.fly(400, 16., 0.);
    logger.fly(60, 30., 2.);
    logger.apply(StopIgcLog);

    let file = &logger.files[0];
    assert!(file.name.starts_with("2026-01-02"));
    let (takeoff, _) = assert_some!(flight_times(&*file.text));
    assert!(takeoff.starts_with("1T23:56:0"), "{takeoff}");
}

#[test]
fn damaged_lines_do_not_change_the_flight_times() {
    let mut logger = Logger::new();
    logger.fly(300, 30., 0.);
    logger.apply(StopIgcLog);
    let text = &logger.files[0].text;
    let expected = flight_times(&**text);
    assert_some!(&expected);

    let damaged = [
        text.replace("B120230", "B190230"),
        text.replace("B120230", "B050230"),
        text.replace("B120230", "B12"),
        text.replace("LXUPEND:STOPPED\r\n", "\0\0\0"),
        text.replace("LXUPEND:STOPPED", "LXUPTAKEOFF:9\r\nLXUPEND:LANDING,256060"),
    ];
    for text in damaged {
        assert_eq!(flight_times(text), expected);
    }
}

#[test]
fn file_without_a_fix_or_a_date_has_no_flight_times() {
    let mut logger = Logger::new();
    logger.fly(60, 30., 0.);
    let text = &logger.files[0].text;
    let header = &text[..text.find("\r\nB").unwrap() + 2];

    for text in ["", header, &text.replace("HFDTE", "HFXXX")] {
        assert_eq!(flight_times(text), None);
    }
}

#[test]
fn flight_times_of_cut_or_changed_text_do_not_panic() {
    let mut logger = Logger::new();
    logger.fly(15, 30., 0.);
    logger.apply(StopIgcLog);
    let text = logger.files[0].text.clone() + "LXUPEND:LANDING,120010\r\n";
    let text = text.into_bytes();
    for index in 0..text.len() {
        let _ = IgcFlightTimes::read(text[..index].to_vec());
        for byte in [0, b'\n', b'9', 0xff] {
            let mut changed = text.clone();
            changed[index] = byte;
            let _ = IgcFlightTimes::read(changed);
        }
    }
}

#[test]
fn internal_gnss_gives_one_file_from_before_the_takeoff_to_after_the_landing() {
    let mut logger = Logger::on_phone();
    logger.fly_on_phone(|_, _| {});

    assert_eq!(logger.files.len(), 1);
    insta::assert_snapshot!(logger.files[0].summary());
}

#[test]
fn external_devices_do_not_change_the_file_of_the_internal_gnss() {
    let fly = |with_device: bool| {
        let mut logger = Logger::on_phone();
        logger.fly_on_phone(|logger, fix| {
            let second = (logger.fix.utc - NOON) / 1_000;
            if with_device && second < 150 {
                let other = GpsFix {
                    north: 50_000.,
                    altitude: 3_000.,
                    ..logger.fix
                };
                logger.send(fix_and_pressure(&other));
            }
            if with_device && second == 150 {
                let device_id = logger.devices[0];
                logger.apply(DeleteExternalDevice { device_id });
            }
            // Without a fix, the pressure altitude of the device must not give a record.
            if (100..110).contains(&second) {
                fix.is_mock = Some(true);
            }
        });
        let [file] = &logger.files[..] else {
            panic!("the flight should have one file");
        };
        assert_eq!(file.lost_times(), [""; 0]);
        file.text.clone()
    };

    assert_eq!(fly(true), fly(false));
}

#[test]
fn internal_gnss_does_not_change_a_log_of_the_navigation_sources() {
    let mut logger = Logger::new();
    logger.fly_on_phone(|_, _| {});

    assert!(logger.files.is_empty());
}

#[test]
fn mock_and_unknown_locations_are_not_fixes() {
    for is_mock in [Some(true), None] {
        let mut logger = Logger::on_phone();
        logger.fly_on_phone(|_, fix| fix.is_mock = is_mock);

        assert!(logger.files.is_empty(), "{is_mock:?}");
    }
}

/// `V` with 0 satellites would show a loss of GNSS.
#[test]
fn internal_fix_without_an_altitude_and_satellites_is_not_a_loss_of_gnss() {
    let mut logger = Logger::on_phone();
    logger.fly_on_phone(|logger, fix| {
        if logger.fix.utc == NOON + 100_000 {
            fix.fix.altitude_ellipsoid = None;
            fix.satellites = Some(UsedSatellites::default());
        }
    });

    let fixes = logger.files[0].fixes();
    let fix = assert_some!(fixes.iter().find(|line| line.starts_with("B120140")));
    assert_eq!((&fix[24..35], &fix[38..40]), ("V0000000000", "??"));
}

/// Android can deliver the fixes late, for example after a pause of the app.
#[test]
fn late_internal_fixes_that_arrive_together_are_all_in_the_file() {
    let mut logger = Logger::on_phone();
    let mut waiting = Vec::new();
    logger.fly_on_phone(|logger, fix| {
        let second = (logger.fix.utc - NOON) / 1_000;
        if (100..120).contains(&second) {
            waiting.push(*fix);
            // The core does not use this fix.
            fix.fix.fix_time = None;
        }
        if second == 120 {
            waiting.drain(..).for_each(|fix| logger.apply(fix));
        }
    });

    let [file] = &logger.files[..] else {
        panic!("the flight should have one file");
    };
    assert_no_gap(file);
}

#[test]
fn internal_gnss_continues_its_file_after_a_restart() {
    let mut logger = Logger::on_phone();
    logger.fly_on_phone(|logger, _| {
        if logger.fix.utc == NOON + 150_000 {
            let fix = logger.fix;
            logger.write_held_fixes();
            logger.fix = fix;
            logger.restart(0);
        }
    });

    assert_eq!(logger.files.len(), 1);
    assert!(logger.files[0].is_complete);
    let satellites = ["F120001052467", "F120230052467", "F120730052467"];
    assert_eq!(logger.files[0].satellites(), satellites);
}

#[test]
fn satellites_are_in_the_file_every_five_minutes_without_a_drift() {
    let mut logger = Logger::on_phone();
    logger.fly_on_phone(|logger, fix| {
        // The first fix is late in its second.
        if logger.fix.utc == NOON + 1_000 {
            let utc = UtcInstant::from_unix_milliseconds(NOON + 1_900);
            fix.fix.fix_time = Some(utc);
        }
    });

    let satellites = ["F120001052467", "F120501052467"];
    assert_eq!(logger.files[0].satellites(), satellites);
}

#[test]
fn satellites_wait_for_the_next_fix_with_an_id() {
    let without_id = UsedSatellites::from_iter([Satellite::Other, Satellite::Glonass(93)]);
    for satellites in [None, Some(without_id)] {
        let mut logger = Logger::on_phone();
        logger.fly_on_phone(|logger, fix| {
            if logger.fix.utc < NOON + 100_000 {
                fix.satellites = satellites;
            }
        });

        let satellites = ["F120140052467", "F120640052467"];
        assert_eq!(logger.files[0].satellites(), satellites);
    }
}

#[test]
fn satellites_wait_for_the_end_of_a_loss_of_gnss() {
    let mut logger = Logger::on_phone_with(BAROMETER);
    logger.fly_on_phone(|logger, fix| {
        let sample = pressure_sample(logger.at, logger.fix.altitude);
        logger.apply(InternalBarometer(vec![sample]));
        let second = (logger.fix.utc - NOON) / 1_000;
        // Only the second loss is at the time of a record.
        if (100..110).contains(&second) || (295..305).contains(&second) {
            fix.is_mock = Some(true);
        }
    });

    let file = &logger.files[0];
    assert_eq!(file.lost_times().len(), 20);
    assert_eq!(file.satellites(), ["F120001052467", "F120505052467"]);
}

const BAROMETER: Option<&str> = Some("STMicro,lps22hh");

/// The sensors measure at the same time, but the values arrive with different delays.
#[test]
fn records_have_the_pressure_altitude_from_the_time_of_their_measurement() {
    // The delays are in milliseconds. A Galaxy S23 had at most 673 ms for a fix and 1 s for a sample.
    for (fix_delay, sample_delay) in [(0, 0), (0, 1_200), (700, 0), (700, 1_200)] {
        let mut logger = Logger::on_phone_with(BAROMETER);
        for now in (2_000..60_000).step_by(100) {
            logger.wait(now - logger.at);
            // The glider climbs with 10 m/s.
            let measured_at = now - sample_delay;
            let sample = pressure_sample(measured_at, measured_at as f64 / 100.);
            logger.apply(InternalBarometer(vec![sample]));

            let measured_at = now - fix_delay;
            let is_lost = (40_000..50_000).contains(&measured_at);
            if measured_at % 1_000 == 0 && !is_lost {
                logger.fix.utc = NOON + measured_at as i64;
                logger.fix.north = measured_at as f64 / 50.;
                logger.apply(logger.fix.internal(measured_at));
            }
        }

        let file = &logger.files[0];
        assert_no_gap(file);
        assert_eq!(file.lost_times().len(), 10);
        for (time, altitude) in file.times().iter().zip(file.pressure_altitudes()) {
            let expected = format!("00{}0", &time[4..]);
            assert_eq!(altitude, expected, "{fix_delay} {sample_delay}");
        }
    }
}

#[test]
fn pressure_altitude_of_an_internal_fix_is_at_most_one_second_away() {
    // The times are in milliseconds after the measurement of the fix.
    for (offset, expected) in [
        (-1_001, "00000"),
        (-1_000, "00500"),
        (1_000, "00500"),
        (1_001, "00000"),
    ] {
        let mut logger = Logger::on_phone_with(BAROMETER);
        logger.fly_on_phone(|logger, _| {
            if logger.fix.utc == NOON + 100_000 {
                let measured_at = logger.at.saturating_add_signed(offset);
                let sample = pressure_sample(measured_at, 500.);
                logger.apply(InternalBarometer(vec![sample]));
            }
        });

        let file = &logger.files[0];
        let index = assert_some!(file.times().iter().position(|time| *time == "120140"));
        assert_eq!(file.pressure_altitudes()[index], expected, "{offset}");
    }
}

#[test]
fn barometer_shows_the_landing_while_the_gnss_altitude_drifts() {
    for (barometer, is_complete) in [(None, false), (BAROMETER, true)] {
        let mut logger = Logger::on_phone_with(barometer);
        logger.fly_on_phone(|logger, fix| {
            if barometer.is_some() {
                let sample = pressure_sample(logger.at, logger.fix.altitude);
                logger.apply(InternalBarometer(vec![sample]));
            }
            let drift = (logger.fix.utc - NOON) as f64 / 2_000.;
            let altitude = Length::from_meters(logger.fix.altitude + drift);
            fix.fix.altitude_ellipsoid = Some(EllipsoidAltitude::new(altitude));
        });

        assert_eq!(logger.files[0].is_complete, is_complete);
    }
}

#[test]
fn internal_barometer_does_not_change_a_log_of_the_navigation_sources() {
    let mut logger = Logger::new();
    for _ in 0..60 {
        logger.step(30., 0., rmc_and_gga);
        let sample = pressure_sample(logger.at, 500.);
        logger.apply(InternalBarometer(vec![sample]));
    }

    let altitudes = logger.files[0].pressure_altitudes();
    assert!(altitudes.iter().all(|altitude| *altitude == "00000"));
}

/// The records for a loss of GNSS also have a level.
#[test]
fn records_have_the_engine_noise_level_from_the_time_of_their_measurement() {
    let mut logger = Logger::on_phone_with(BAROMETER);
    logger.fly_on_phone(|logger, fix| {
        let sample = pressure_sample(logger.at, logger.fix.altitude);
        logger.apply(InternalBarometer(vec![sample]));
        let second = (logger.fix.utc - NOON) / 1_000;
        fix.is_mock = Some((100..110).contains(&second));
        logger.apply(microphone(logger.at - 400, 999));
        logger.apply(microphone(logger.at, (second % 60) as u16));
    });

    let file = &logger.files[0];
    assert_eq!(file.lost_times().len(), 10);
    for (time, level) in file.times().iter().zip(file.engine_noise_levels()) {
        assert_eq!(level, format!("0{}", &time[4..]));
    }
}

#[test]
fn engine_noise_level_is_at_most_one_second_away() {
    // The times are in milliseconds after the measurement of the fix.
    for (offset, expected) in [
        (-1_001, "???"),
        (-1_000, "620"),
        (1_000, "620"),
        (1_001, "???"),
    ] {
        let mut logger = Logger::on_phone();
        logger.fly_on_phone(|logger, _| {
            if logger.fix.utc == NOON + 100_000 {
                let measured_at = logger.at.saturating_add_signed(offset);
                logger.apply(microphone(measured_at, 620));
            }
        });

        let file = &logger.files[0];
        let index = assert_some!(file.times().iter().position(|time| *time == "120140"));
        assert_eq!(file.engine_noise_levels()[index], expected, "{offset}");
    }
}

#[test]
fn microphone_does_not_change_a_log_of_the_navigation_sources() {
    let mut logger = Logger::new();
    for _ in 0..60 {
        logger.step(30., 0., rmc_and_gga);
        logger.apply(microphone(logger.at, 620));
    }

    let levels = logger.files[0].engine_noise_levels();
    assert!(levels.iter().all(|level| *level == "???"));
}
