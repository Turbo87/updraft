//! Writes one IGC file for each flight, without pilot action.
//!
//! See [the IGC log](https://github.com/Turbo87/updraft/blob/main/docs/product/igc-log.md) for the
//! rules.

use crate::connection::ExternalDeviceId;
use crate::flight_state::FlightStateDetection;
use crate::ownship::{Selected, Timed};
use crate::time::Timestamp;
use crate::{
    EngineNoiseSample, FlightStateStatus, InternalGps, Locale, PressureSample, Sample, SourceId,
    StoredSample, Task, UtcInstant,
};
use file::{LogFix, comment, declaration, time_of_day, unix_seconds};
use held_fix::{HOLD_TIME, HeldFix, HeldFixes, MeasuredAltitude};
use std::collections::VecDeque;
use std::time::Duration;
use updraft_nmea::Message;
use updraft_units::{Length, MslAltitude, PressureAltitude, Speed};

mod file;
mod flight_times;
mod held_fix;
mod last_log;
mod satellites;
mod signature;

pub use file::{
    HeaderNames, IgcLogFile, IgcLogStart, IgcRecorder, IgcSerialId, IgcSource, InvalidIgcSerialId,
    igc_log_date,
};
pub use flight_times::IgcFlightTimes;
pub use last_log::{LastIgcLog, UnusableIgcLog};
pub use satellites::{Satellite, UsedSatellites};
pub use signature::{IgcKeyId, IgcSignatureState, InvalidIgcKeyId, UnsignedIgcLog};

// All integer times are in milliseconds, unless the comment says otherwise.

/// The time before the confirmation of the takeoff that a new file contains.
///
/// The IGC specification asks for 30 fixes in the minute before the movement starts. The rest covers
/// the ground roll and the delay of the confirmation.
const LEAD_IN: i64 = 2 * 60 * 1_000;
/// The time without movement after a landing that ends the file.
const STANDSTILL: i64 = 5 * 60 * 1_000;
/// The number of records in [`STANDSTILL`] with one record for each second, including both ends. A file that
/// another program changed can have more.
const MAX_MEMORY: usize = STANDSTILL as usize / 1_000 + 1;
/// The largest distance in meters from the newest fix in a standstill.
const STANDSTILL_RADIUS: f64 = 15.;
/// The time between two fixes that ends the file.
const LONG_PAUSE: i64 = 3 * 60 * 60 * 1_000;
/// A fix that is further ahead of the expected time needs a second fix that confirms it.
const MAX_LEAD: i64 = 30 * 1_000;
/// Without an open file, a fix that is further back starts the detection again.
const MAX_BACKWARD: i64 = 30 * 1_000;
/// The time in seconds from one `F` record to the next one, which the IGC specification requires.
const SATELLITES_INTERVAL: i64 = 5 * 60;
/// The time from a fix to the next one, and between two records while GNSS is lost.
const FIX_INTERVAL: Duration = Duration::from_secs(1);
/// GNSS counts as lost when the next fix is later than this.
const MAX_FIX_DELAY: Duration = Duration::from_millis(500);
/// The time that a pressure altitude and an engine noise level stay available after their arrival. It
/// is longer than the delay of an internal fix, and than the time that a record without a fix waits
/// for a late fix.
const SENSOR_VALUE_AGE: Duration = Duration::from_secs(5);
/// The longest time between the measurement of a record and the measurement of its engine noise level.
const MAX_ENGINE_NOISE_OFFSET: Duration = Duration::from_secs(1);

/// A change of the IGC files that the shell stores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IgcLogWrite {
    /// Create a new file. The next writes belong to it.
    Start(Box<IgcLogStart>),
    /// Append complete lines to the file.
    Append(String),
    /// The file is complete.
    End,
}

/// Selects the fixes for the IGC files, and starts and ends the files.
///
/// It detects the takeoff and the landing from its own fixes, independent of the flight recording.
#[derive(Debug)]
pub struct IgcLogger {
    recorder: IgcRecorder,
    /// The names for the next new file.
    names: HeaderNames,
    /// The language of the texts in the next new file.
    locale: Locale,
    /// The task for the declaration of the next new file. It does not change while the glider is in the
    /// air.
    task: Task,
    held: HeldFixes,
    /// The pressure altitudes of the last [`SENSOR_VALUE_AGE`].
    pressure_altitudes: VecDeque<MeasuredAltitude>,
    /// The engine noise levels of the last [`SENSOR_VALUE_AGE`].
    engine_noise: VecDeque<Timed<EngineNoiseSample>>,
    /// The time when the next fix should arrive. While GNSS is lost, this is the time of the next
    /// record without a fix.
    next_fix_due: Timestamp,
    /// When the measurement of the fix at [`Self::next_fix_due`] should occur, on the clock of
    /// [`MeasuredAltitude::measured_at`].
    next_measurement: Duration,
    /// The last fix that obeyed the rules for the order of time.
    last: Option<Timed<LogFix>>,
    /// A fix that is too far ahead until the next fix confirms it.
    unconfirmed: Option<Timed<LogFix>>,
    /// The fixes of the last [`STANDSTILL`] and the records for a loss of GNSS between them, at most
    /// one for each second.
    memory: VecDeque<LogFix>,
    detection: FlightStateDetection,
    open_file: Option<OpenFile>,
    /// Whether the last fix is from a file of an earlier app start. The pause is then not known yet.
    is_restored: bool,
    /// Whether the pilot stopped the last file in flight. The next file then needs a landing.
    is_stopped: bool,
    /// The writes that the shell has not received yet.
    writes: Vec<IgcLogWrite>,
}

#[derive(Debug, Default)]
struct OpenFile {
    has_valid_fix: bool,
    /// The last takeoff in the file.
    takeoff: Option<UtcInstant>,
    /// The UTC second from which the next fix with a satellite ID gets an `F` record. It is 0 at the
    /// start of the file and after a restart, so the first fix with an ID gets one.
    satellites_due: i64,
}

/// The reason for the end of a file.
#[derive(Clone, Copy, Debug)]
enum End {
    Landing(UtcInstant),
    LongPause,
    Stopped,
}

impl IgcLogger {
    pub fn new(recorder: IgcRecorder) -> Self {
        Self {
            recorder,
            names: HeaderNames::default(),
            locale: Locale::En,
            task: Task::default(),
            held: HeldFixes::default(),
            pressure_altitudes: VecDeque::new(),
            engine_noise: VecDeque::new(),
            next_fix_due: Timestamp::default(),
            next_measurement: Duration::ZERO,
            last: None,
            unconfirmed: None,
            memory: VecDeque::new(),
            detection: FlightStateDetection::default(),
            open_file: None,
            is_restored: false,
            is_stopped: false,
            writes: Vec::new(),
        }
    }

    /// Continues with the last file of an earlier app start, or with its stop in flight. The pause ends
    /// with the first accepted fix.
    pub fn restore(&mut self, log: LastIgcLog, at: Timestamp) {
        let mut file = OpenFile {
            has_valid_fix: log.has_blind_flying_event,
            ..OpenFile::default()
        };
        for fix in log.fixes {
            // Only the last fix can lack the line for its takeoff.
            file.takeoff = self.takeoff();
            self.remember(fix);
            if !fix.is_gnss_lost() {
                self.last = Some(Timed::new(fix, at));
            }
        }
        if log.ends_with_takeoff {
            file.takeoff = self.takeoff();
        }
        self.is_restored = true;
        if log.is_open {
            self.open_file = Some(file);
            self.record_takeoff();
            return;
        }
        self.is_stopped = self.is_stop_in_flight();
        if !self.is_stopped {
            self.forget_flight();
        }
    }

    /// Adds a sentence of a device.
    ///
    /// `utc` is the UTC of the fix when navigation uses the position of this sentence.
    pub fn observe(
        &mut self,
        device_id: ExternalDeviceId,
        message: &Message,
        utc: Option<UtcInstant>,
        at: Timestamp,
    ) {
        self.held.observe(device_id, message, utc, at);
    }

    /// Adds a fix of the internal GNSS.
    ///
    /// This ignores a position that another app supplied, or that can come from another app. It also
    /// ignores a fix without the time of its measurement.
    pub fn observe_internal_gnss(&mut self, gps: &InternalGps, at: Timestamp) {
        let InternalGps { fix, .. } = gps;
        let times = fix.fix_time.zip(gps.measured_at);
        let Some((utc, measured_at)) = times.filter(|_| gps.is_mock == Some(false)) else {
            return;
        };
        let altitude = fix.altitude_ellipsoid;
        let count = gps.satellites.map(|it| it.count);
        if let Some(mut fix) = LogFix::new(utc, fix.position, altitude, None, count) {
            fix.satellite_ids = gps.satellites.unwrap_or_default().ids;
            if let Some(radius) = gps.accuracy {
                fix = fix.with_accuracy(radius);
            }
            self.held.observe_internal_gnss(fix, measured_at, at);
            // The nearest pressure altitude can arrive before the fix.
            for altitude in &self.pressure_altitudes {
                self.held.observe_pressure_altitude(*altitude);
            }
        }
    }

    /// Adds samples of the internal barometer.
    pub fn observe_internal_barometer(&mut self, samples: &[PressureSample], at: Timestamp) {
        for sample in samples {
            self.add_pressure_altitude(MeasuredAltitude {
                measured_at: sample.measured_at,
                altitude: Selected {
                    source: SourceId::InternalBarometer,
                    ingested_at: at,
                    value: PressureAltitude::from_pressure(sample.pressure),
                },
            });
        }
    }

    /// Adds engine noise levels from the internal microphone.
    pub fn observe_engine_noise(&mut self, samples: &[EngineNoiseSample], at: Timestamp) {
        let samples = samples.iter().map(|sample| Timed::new(*sample, at));
        self.engine_noise.extend(samples);
    }

    /// Whether the files have the fixes of the sources that navigation selects.
    pub fn uses_navigation_sources(&self) -> bool {
        self.recorder.source == IgcSource::Navigation
    }

    /// Offers the pressure altitude that navigation selects now to the fixes that wait.
    ///
    /// Call this after each sentence. A new fix can then use a value that arrived before it.
    pub fn observe_pressure_altitude(&mut self, altitude: Selected<PressureAltitude>) {
        self.add_pressure_altitude(MeasuredAltitude {
            measured_at: altitude.ingested_at.since_start(),
            altitude,
        });
    }

    /// Offers a pressure altitude to the fixes that wait, and keeps it for later records. It can be
    /// the last value again.
    fn add_pressure_altitude(&mut self, altitude: MeasuredAltitude) {
        self.held.observe_pressure_altitude(altitude);
        if self.pressure_altitudes.back() != Some(&altitude) {
            self.pressure_altitudes.push_back(altitude);
        }
    }

    /// Applies the rules that depend on time, and returns the new writes for the shell.
    ///
    /// A file that starts now gets `names` in its header. It declares the last `task` from before the
    /// takeoff, with the names of its free points in the language of `locale`. An open file does not
    /// change.
    pub fn advance(
        &mut self,
        at: Timestamp,
        names: HeaderNames,
        task: &Task,
        locale: Locale,
    ) -> Vec<IgcLogWrite> {
        self.names = names;
        self.locale = locale;
        // Each input calls this, so it does not copy the same route again.
        if self.task != *task && !self.is_airborne() {
            self.task = task.clone();
        }
        while self.release_next(at, HOLD_TIME) {}
        let end = |logger: &Self| logger.end_at(logger.expected_utc(at)?);
        if end(self).is_some() {
            self.release_all(at);
            // A held fix can show that the glider moves again.
            while let Some(end) = end(self) {
                self.end(end);
            }
        }
        let age = |it: &MeasuredAltitude| at.saturating_since(it.altitude.ingested_at);
        let is_old = |it: &mut MeasuredAltitude| age(it) > SENSOR_VALUE_AGE;
        while self.pressure_altitudes.pop_front_if(is_old).is_some() {}
        let is_old = |it: &mut Timed<_>| at.saturating_since(it.ingested_at) > SENSOR_VALUE_AGE;
        while self.engine_noise.pop_front_if(is_old).is_some() {}
        std::mem::take(&mut self.writes)
    }

    /// Ends the open file with all fixes that arrived until `at`.
    pub fn stop(&mut self, at: Timestamp) {
        if self.open_file.is_none() {
            return;
        }
        self.release_all(at);
        // A fix after a long pause can already end the file.
        if self.open_file.is_some() {
            self.is_stopped = self.is_stop_in_flight();
            self.end(End::Stopped);
        }
    }

    /// Ends the open file with its landing before the app exits. In flight, the file stays open.
    ///
    /// The app can exit before it confirms the landing, so a provisional one is sufficient.
    pub fn end_after_landing(&mut self, at: Timestamp) {
        if self.open_file.is_none() || self.likely_landing().is_none() {
            return;
        }
        self.release_all(at);
        // A fix after a long pause can already end the file.
        if self.open_file.is_some()
            && let Some(landing) = self.likely_landing()
        {
            self.end(End::Landing(landing));
        }
    }

    /// Returns whether a stop after the last fix is a stop in flight.
    ///
    /// The app can exit before it confirms a landing. The next flight needs a file, so a provisional
    /// landing is sufficient after a restart.
    fn is_stop_in_flight(&self) -> bool {
        let landing = if self.is_restored {
            self.likely_landing()
        } else {
            self.landing()
        };
        landing.is_none()
    }

    /// Returns the UTC that a fix which arrives at `at` should have.
    fn expected_utc(&self, at: Timestamp) -> Option<UtcInstant> {
        let last = self.last?;
        Some(utc_at(last, at))
    }

    /// Releases all fixes that wait, and the records for the time without a fix up to `at`.
    fn release_all(&mut self, at: Timestamp) {
        while self.release_next(at, Duration::ZERO) {}
    }

    /// Releases the next fix or the record for the next second without a fix, when it waited for
    /// `hold_time`. Returns `false` when there is none.
    fn release_next(&mut self, at: Timestamp, hold_time: Duration) -> bool {
        if self.release_gnss_loss(at, hold_time) {
            return true;
        }
        let held = self.held.take_due(at, hold_time);
        held.inspect(|fix| self.release(fix)).is_some()
    }

    /// Continues the records while no fix arrives. Returns whether the next fix is now due one second
    /// later.
    fn release_gnss_loss(&mut self, at: Timestamp, hold_time: Duration) -> bool {
        let due = self.next_fix_due;
        let is_waiting = at.saturating_since(due) < hold_time.max(MAX_FIX_DELAY);
        // The memory is empty before the first fix and after a long pause.
        if is_waiting || self.is_restored || self.memory.is_empty() {
            return false;
        }
        let Some(last) = self.last else {
            return false;
        };
        let utc = utc_at(last, due);
        let is_replaced = |held: &HeldFix| {
            self.complete(held).is_some_and(|fix| {
                let is_in_time = fix.ingested_at.saturating_since(due) <= MAX_FIX_DELAY;
                is_in_time || fix.value.utc_second() <= unix_seconds(utc)
            })
        };
        if self.held.iter().any(is_replaced) {
            return false;
        }
        self.next_fix_due = due.saturating_add(FIX_INTERVAL);
        let measured_at = self.next_measurement;
        self.next_measurement = measured_at.saturating_add(FIX_INTERVAL);

        let pressure_altitude = self.pressure_altitude_at(measured_at);
        let record = pressure_altitude.and_then(|it| last.value.gnss_lost(utc, it));
        let is_due = |it: &LogFix| self.is_next(it) && self.end_at(utc).is_none();
        if let Some(mut record) = record.filter(is_due) {
            record.engine_noise_level = self.engine_noise_level_at(measured_at);
            self.record(record);
        }
        true
    }

    /// Returns the pressure altitude that was measured nearest to `time`.
    ///
    /// It must be nearer to `time` than to the records 1 s before and after it, so two records for a
    /// loss of GNSS never have the same value.
    fn pressure_altitude_at(&self, time: Duration) -> Option<Selected<PressureAltitude>> {
        let half = FIX_INTERVAL / 2;
        let is_near = |it: &&MeasuredAltitude| {
            let measured_at = it.measured_at;
            time < measured_at.saturating_add(half) && measured_at <= time.saturating_add(half)
        };
        let altitudes = self.pressure_altitudes.iter().filter(is_near);
        let nearest = altitudes.min_by_key(|it| it.measured_at.abs_diff(time));
        nearest.map(|it| it.altitude)
    }

    /// Returns the engine noise level that was measured nearest to `time`.
    fn engine_noise_level_at(&self, time: Duration) -> Option<u16> {
        let offset = |it: &EngineNoiseSample| it.measured_at.abs_diff(time);
        let samples = self.engine_noise.iter().map(|it| it.value);
        let nearest = samples.min_by_key(offset);
        let nearest = nearest.filter(|it| offset(it) <= MAX_ENGINE_NOISE_OFFSET);
        nearest.map(|it| it.level)
    }

    /// Returns the values of a held fix, or `None` when it is not a fix of the selected source.
    fn complete(&self, held: &HeldFix) -> Option<Timed<LogFix>> {
        let is_known = self.open_file.is_some() && !self.is_restored;
        let expected = self.expected_utc(held.arrived_at);
        held.complete(expected.filter(|_| is_known))
    }

    fn release(&mut self, held: &HeldFix) {
        let Some(mut fix) = self.complete(held) else {
            return;
        };
        fix.value.engine_noise_level = self.engine_noise_level_at(held.measured_at);
        // GNSS works, also when the time of this fix is wrong.
        self.next_fix_due = held.arrived_at.saturating_add(FIX_INTERVAL);
        self.next_measurement = held.measured_at.saturating_add(FIX_INTERVAL);
        let expected = self.expected_utc(held.arrived_at);
        let expected = expected.filter(|_| !self.is_restored);
        let utc = fix.value.utc;
        if let Some(unconfirmed) = self.unconfirmed.take() {
            let difference = milliseconds(utc_at(unconfirmed, fix.ingested_at), utc);
            if utc > unconfirmed.value.utc && difference.abs() <= MAX_LEAD {
                self.accept(unconfirmed);
                self.accept(fix);
                return;
            }
        }
        if expected.is_none_or(|expected| milliseconds(expected, utc) > MAX_LEAD) {
            self.unconfirmed = Some(fix);
        } else {
            self.accept(fix);
        }
    }

    /// Uses a fix unless it is earlier than the last one.
    fn accept(&mut self, fix: Timed<LogFix>) {
        if let Some(last) = self.last
            && fix.value.utc <= last.value.utc
        {
            let step = milliseconds(fix.value.utc, last.value.utc);
            if self.open_file.is_some() || step <= MAX_BACKWARD {
                return;
            }
            self.forget_flight();
        }
        // The device can sleep without a tick, so the end can be due before this fix.
        while let Some(end) = self.end_at(fix.value.utc) {
            self.end(end);
        }
        self.last = Some(fix);
        self.is_restored = false;

        let fix = fix.value;
        if self.open_file.is_none() {
            // The time before the loss of GNSS can be wrong. No file has these records yet, so they
            // must not hide the fix.
            let second = fix.utc_second();
            let is_wrong = |it: &mut LogFix| it.is_gnss_lost() && it.utc_second() >= second;
            while self.memory.pop_back_if(is_wrong).is_some() {}
        }
        if self.is_next(&fix) {
            self.record(fix);
        }
    }

    /// Whether a record is for a later second than all records before it.
    fn is_next(&self, record: &LogFix) -> bool {
        let previous = self.memory.back();
        previous.is_none_or(|previous| previous.utc_second() < record.utc_second())
    }

    fn record(&mut self, fix: LogFix) {
        // The next takeoff clears the landing, and a new file has no fixes from before the landing.
        if let Some(landing) = self.landing().filter(|_| self.open_file.is_none()) {
            let is_old = |it: &mut LogFix| it.utc < landing;
            while self.memory.pop_front_if(is_old).is_some() {}
        }
        self.remember(fix);
        if let Some(file) = &mut self.open_file {
            let lines = file.lines(&fix);
            self.writes.push(IgcLogWrite::Append(lines));
        } else {
            match self.confirmed_airborne() {
                Some(true) if !self.is_stopped => self.start(fix.utc),
                Some(false) => self.is_stopped = false,
                _ => {}
            }
        }
        self.record_takeoff();
    }

    /// Adds a record to the memory. A fix also goes into the detection, but not the repeated position
    /// of a loss of GNSS, because the glider can still fly.
    fn remember(&mut self, fix: LogFix) {
        let previous = self.memory.iter().rfind(|it| !it.is_gnss_lost());
        let vertical_speed = previous.and_then(|it| vertical_speed(it, &fix));
        self.memory.push_back(fix);
        let is_old = |it: &mut LogFix| milliseconds(it.utc, fix.utc) > STANDSTILL;
        while self.memory.pop_front_if(is_old).is_some() {}
        if self.memory.len() > MAX_MEMORY {
            self.memory.pop_front();
        }
        if !fix.is_gnss_lost() {
            self.detection.observe(&sample(&fix, vertical_speed));
        }
    }

    /// Returns whether the glider is in the air, or `None` while this is unknown or provisional.
    fn confirmed_airborne(&self) -> Option<bool> {
        let airborne = self.detection.state().airborne?;
        (airborne.status == FlightStateStatus::Confirmed).then_some(airborne.value)
    }

    /// Returns whether the glider is in the air, also when this is provisional.
    fn is_airborne(&self) -> bool {
        let airborne = self.detection.state().airborne;
        airborne.is_some_and(|it| it.value)
    }

    /// Starts a file with the task, the records of the last [`LEAD_IN`], and the takeoff.
    ///
    /// The records before the first valid fix are not useful. Without a valid one, the file starts
    /// with the first fix.
    fn start(&mut self, now: UtcInstant) {
        let is_old = |fix: &LogFix| milliseconds(fix.utc, now) > LEAD_IN;
        let oldest = self.memory.partition_point(is_old);
        let first_valid = self.memory.range(oldest..).position(LogFix::is_valid);
        let is_fix = |it: &LogFix| !it.is_gnss_lost();
        let first = first_valid.or_else(|| self.memory.range(oldest..).position(is_fix));
        let first = oldest + first.unwrap_or(0);
        let mut file = OpenFile {
            takeoff: self.takeoff(),
            ..OpenFile::default()
        };
        let mut records = declaration(&self.task, self.memory[first].utc, self.locale);
        records.extend(self.memory.range(first..).map(|fix| file.lines(fix)));
        records.extend(file.takeoff.map(takeoff_line));
        let (recorder, names) = (self.recorder.clone(), self.names.clone());
        let first = &self.memory[first];
        let start = IgcLogStart::new(recorder, names, file.takeoff, first, records);
        self.writes.push(IgcLogWrite::Start(Box::new(start)));
        self.open_file = Some(file);
    }

    /// Returns the last confirmed takeoff.
    fn takeoff(&self) -> Option<UtcInstant> {
        let takeoff = self.detection.state().takeoff;
        takeoff.map(UtcInstant::from_unix_milliseconds)
    }

    /// Returns the confirmed landing after the last takeoff.
    fn landing(&self) -> Option<UtcInstant> {
        let landing = self.detection.state().landing;
        landing.map(UtcInstant::from_unix_milliseconds)
    }

    /// Returns the confirmed landing, or the provisional one while the glider stands still.
    fn likely_landing(&self) -> Option<UtcInstant> {
        let ground = self.detection.state().airborne.filter(|it| !it.value);
        let since = ground.map(|it| UtcInstant::from_unix_milliseconds(it.since));
        self.landing().or(since)
    }

    /// Adds a new confirmed takeoff to the open file.
    fn record_takeoff(&mut self) {
        let takeoff = self.takeoff();
        if let Some(file) = &mut self.open_file
            && let Some(utc) = takeoff
            && file.takeoff != takeoff
        {
            file.takeoff = takeoff;
            self.writes.push(IgcLogWrite::Append(takeoff_line(utc)));
        }
    }

    /// Returns the reason when the file or the memory ends at `now` without another fix.
    fn end_at(&self, now: UtcInstant) -> Option<End> {
        let newest = self.memory.back()?;
        if let Some(landing) = self.landing().filter(|_| self.open_file.is_some()) {
            let distance = |fix: &LogFix| fix.position.haversine_distance(newest.position);
            // Time without a fix counts as time without movement.
            let is_far = |fix: &&LogFix| {
                !fix.is_gnss_lost() && distance(fix).as_meters() > STANDSTILL_RADIUS
            };
            let moved = self.memory.iter().rev().find(is_far);
            let still_since = moved.map_or(landing, |moved| landing.max(moved.utc));
            if milliseconds(still_since, now) >= STANDSTILL {
                return Some(End::Landing(landing));
            }
        }
        let last = self.last?.value.utc;
        (milliseconds(last, now) >= LONG_PAUSE).then_some(End::LongPause)
    }

    fn end(&mut self, end: End) {
        if self.open_file.take().is_some() {
            let reason = match end {
                End::Landing(utc) => format!("LANDING,{}", time_of_day(utc)),
                End::LongPause => "LONG PAUSE".to_owned(),
                End::Stopped => "STOPPED".to_owned(),
            };
            let line = comment(&format!("END:{reason}"));
            self.writes.push(IgcLogWrite::Append(line));
            self.writes.push(IgcLogWrite::End);
        }
        if matches!(end, End::LongPause) {
            self.is_stopped = false;
        }
        // After a restart, the glider can already fly again. The old landing would then give a false
        // takeoff. A stop in flight has no landing, and it needs the last fix to measure the pause.
        if matches!(end, End::LongPause) || self.is_restored && !self.is_stopped {
            self.forget_flight();
        }
    }

    /// Clears the memory and starts the detection again.
    fn forget_flight(&mut self) {
        self.memory.clear();
        self.detection = FlightStateDetection::default();
    }
}

impl OpenFile {
    /// Returns the lines for the next fix.
    fn lines(&mut self, fix: &LogFix) -> String {
        let mut lines = String::new();
        let second = fix.utc_second();
        if second >= self.satellites_due && !fix.satellite_ids.is_empty() {
            self.satellites_due = second + SATELLITES_INTERVAL;
            lines += &fix.satellites_line();
        }
        if fix.is_valid() && !self.has_valid_fix {
            self.has_valid_fix = true;
            lines += &fix.blind_flying_line();
        }
        lines + &fix.line()
    }
}

fn takeoff_line(utc: UtcInstant) -> String {
    comment(&format!("TAKEOFF:{}", time_of_day(utc)))
}

/// Returns the values for the detection.
///
/// It gets the height above the ellipsoid, because it only compares the altitudes with each other.
fn sample(fix: &LogFix, vertical_speed: Option<Speed>) -> StoredSample {
    let altitude = fix.gnss_altitude.map(f64::from).map(Length::from_meters);
    let sample = Sample {
        utc: fix.utc,
        position: fix.position,
        altitude_msl: altitude.map(MslAltitude::new),
        vario: None,
        vertical_speed,
        netto: None,
        relative_vario: None,
        estimated_netto: None,
        estimated_relative_vario: None,
        engine_noise_level: None,
        wind: None,
    };
    StoredSample {
        sample,
        terrain_elevation_meters: None,
    }
}

/// Returns the mean change of the pressure altitude between two records.
///
/// Returns `None` when one of them has no pressure altitude, or when the values come from different
/// sources. The offset between two devices is no climb. The fixes of a continued file count as one
/// source, because the file does not show a change.
fn vertical_speed(previous: &LogFix, fix: &LogFix) -> Option<Speed> {
    let (old, new) = previous.pressure_altitude.zip(fix.pressure_altitude)?;
    if previous.pressure_altitude_source != fix.pressure_altitude_source {
        return None;
    }
    let climb = f64::from(new) - f64::from(old);
    let seconds = milliseconds(previous.utc, fix.utc) as f64 / 1_000.;
    Some(Speed::from_meters_per_second(climb / seconds))
}

/// Returns the UTC at `at` for a fix that arrived earlier.
fn utc_at(fix: Timed<LogFix>, at: Timestamp) -> UtcInstant {
    let elapsed = at.saturating_since(fix.ingested_at);
    fix.value.utc.saturating_add(elapsed)
}

/// Returns the time from `from` to `to`, which is negative when `to` is earlier.
fn milliseconds(from: UtcInstant, to: UtcInstant) -> i64 {
    to.unix_milliseconds() - from.unix_milliseconds()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ownship::SourceId;
    use claims::{assert_none, assert_some, assert_some_eq};
    use updraft_geo::LatLon;

    #[test]
    fn vertical_speed_needs_two_pressure_altitudes_of_one_source() {
        let position = LatLon::from_degrees(50., 6.);
        let fix = |milliseconds: i64, altitude: Option<f64>| {
            let utc = UtcInstant::from_unix_milliseconds(1_767_268_800_000 + milliseconds);
            let altitude = altitude.map(|meters| Selected {
                source: SourceId::External(ExternalDeviceId(1)),
                ingested_at: Timestamp::default(),
                value: PressureAltitude::new(Length::from_meters(meters)),
            });
            assert_some!(LogFix::new(utc, position, None, altitude, None))
        };
        let high = fix(0, Some(500.));
        let low = fix(2_500, Some(490.));
        let missing = fix(0, None);

        let sink = Speed::from_meters_per_second(-4.);
        assert_some_eq!(vertical_speed(&high, &low), sink);
        assert_none!(vertical_speed(&missing, &low));
        assert_none!(vertical_speed(&high, &fix(2_500, None)));

        // The source of a continued file is not known.
        let restored = |fix| LogFix {
            pressure_altitude_source: None,
            ..fix
        };
        assert_none!(vertical_speed(&restored(high), &low));
        assert_some_eq!(vertical_speed(&restored(high), &restored(low)), sink);
    }

    #[test]
    fn memory_of_a_changed_file_has_at_most_one_record_for_each_second() {
        let utc = UtcInstant::from_unix_milliseconds(1_767_268_800_000);
        let position = LatLon::from_degrees(50., 6.);
        let fix = assert_some!(LogFix::new(utc, position, None, None, None));
        let last_log = LastIgcLog {
            fixes: vec![fix; 1_000],
            has_blind_flying_event: false,
            ends_with_takeoff: false,
            is_open: true,
        };
        let recorder = IgcRecorder {
            serial_id: IgcSerialId::from_random(0),
            app_version: String::new(),
            source: IgcSource::Navigation,
        };
        let mut logger = IgcLogger::new(recorder);

        logger.restore(last_log, Timestamp::default());

        assert_eq!(logger.memory.len(), 301);
    }
}
