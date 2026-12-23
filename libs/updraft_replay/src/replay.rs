use bytes::Bytes;
use igcfile::{
    BRecord, EngineNoiseLevel, ExtensionValue, Extensions, GroundSpeed, HValue, Line, LineError,
    OutsideAirTemperature, Policy, Reader, Record, SatellitesInUse, Tlc, TotalEnergyVario,
    TrueAirspeed, TrueTrack, WindDirection, WindSpeed, WindVelocity,
};
use std::time::Duration;
use thiserror::Error;
use time::{Date as CalendarDate, Month, UtcDateTime};
use updraft_geo::LatLon;
use updraft_nmea::{
    Date, EncodeError, Gga, GgaFixQuality, Lxwp0, Lxwp1, Message, Pcaid, Pgrmz, PgrmzFixDimension,
    Plxvs, Rmc, RmcStatus, Step, Talker, Time, parse,
};
use updraft_units::{Angle, EllipsoidAltitude, Length, Speed};

const DAY_MILLIS: i64 = 24 * 60 * 60 * 1_000;

/// The longest time between a fix and the fixes that give its velocity.
///
/// A glider that circles turns a large part of a circle in a longer time. The
/// straight line between the fixes then gives a speed that is much too low.
const MAX_FIX_INTERVAL_MILLIS: i64 = 5_000;

/// The NMEA bytes that a [`Replay`] delivers at one replay position.
#[derive(Clone, Debug)]
pub struct ReplayEvent {
    at: Duration,
    payload: Bytes,
}

impl ReplayEvent {
    fn new(at: Duration, payload: Bytes) -> Self {
        Self { at, payload }
    }

    /// The replay position, which is the time since the start of the replay.
    pub fn at(&self) -> Duration {
        self.at
    }

    /// The bytes of all NMEA sentences at this position, in file order.
    ///
    /// Bytes of an NMEA file can contain line noise and incomplete sentences.
    pub fn payload(&self) -> &Bytes {
        &self.payload
    }

    /// Whether an RMC or GGA sentence in the payload has a valid GPS position.
    ///
    /// This parses the payload.
    pub fn has_fix(&self) -> bool {
        self.messages().any(|message| has_fix(&message))
    }

    /// Parses the valid sentences in the payload.
    pub(crate) fn messages(&self) -> impl Iterator<Item = Message> {
        let mut input = self.payload.as_ref();
        std::iter::from_fn(move || {
            loop {
                match parse(&mut input) {
                    Step::Frame(message) => return Some(message),
                    Step::Rejected(_) => {}
                    Step::Incomplete => return None,
                }
            }
        })
    }
}

/// Whether a message is an RMC or GGA sentence with a valid GPS position.
pub fn has_fix(message: &Message) -> bool {
    match message {
        Message::Rmc(rmc) => rmc.is_valid() && rmc.position.is_some(),
        Message::Gga(gga) => gga.is_valid() && gga.position.is_some(),
        _ => false,
    }
}

/// A recorded flight as a timed sequence of NMEA bytes.
///
/// Each position in a replay is the time since its first timestamp. The file
/// times set the positions, so playback at their pace has the speed of the
/// flight.
#[derive(Clone, Debug)]
pub struct Replay {
    start: UtcDateTime,
    events: Vec<ReplayEvent>,
    duration: Duration,
    warnings: Vec<String>,
}

/// The time of one RMC or GGA sentence in an NMEA file.
struct NmeaAnchor {
    /// The byte position of the sentence in the file.
    offset: usize,
    time: Time,
    /// The date, which only an RMC sentence with a valid fix supplies.
    ///
    /// A receiver without a fix can send a wrong date. A date in the future
    /// would hold the complete flight at one replay position.
    date: Option<CalendarDate>,
}

impl NmeaAnchor {
    fn from_message(message: &Message, offset: usize) -> Option<Self> {
        let (time, date) = match message {
            Message::Rmc(rmc) => {
                let date = rmc.date.filter(|_| rmc.is_valid());
                (rmc.utc_time?, date.and_then(calendar_date))
            }
            Message::Gga(gga) => (gga.utc_time?, None),
            _ => return None,
        };
        Some(Self { offset, time, date })
    }

    /// The milliseconds since the Unix epoch, if the sentence has a date.
    fn dated_millis(&self) -> Option<i64> {
        self.date.map(|date| unix_millis(date, self.time))
    }
}

fn calendar_date(date: Date) -> Option<CalendarDate> {
    let month = Month::try_from(date.month).ok()?;
    CalendarDate::from_calendar_date(i32::from(date.year), month, date.day).ok()
}

/// Returns the milliseconds since the Unix epoch.
fn unix_millis(date: CalendarDate, time: Time) -> i64 {
    date.midnight().as_utc().unix_timestamp() * 1_000
        + i64::from(time.milliseconds_since_midnight())
}

/// Returns the instant within 12 hours of `reference` that has the given time
/// of day, in milliseconds since the Unix epoch.
fn nearest_with_time_of_day(reference: i64, time: Time) -> i64 {
    let offset = i64::from(time.milliseconds_since_midnight()) - reference;
    reference + (offset + DAY_MILLIS / 2).rem_euclid(DAY_MILLIS) - DAY_MILLIS / 2
}

/// Builds one monotonic replay timeline from UTC timestamps.
///
/// [`ReplayTimeline::schedule()`] processes timestamps in input order:
///
/// 1. It clamps a backward jump to the last scheduled timestamp. This keeps
///    replay event times monotonic.
/// 2. It subtracts the first scheduled timestamp. This makes the first event
///    replay position zero.
#[derive(Default)]
struct ReplayTimeline {
    /// The last scheduled timestamp after regression clamping.
    scheduled_millis: Option<i64>,
    /// The first scheduled timestamp. Subtracting it produces replay positions.
    origin_millis: Option<i64>,
    /// Whether the timeline has clamped at least one backward jump.
    has_timestamp_regression: bool,
}

/// Contains the delivery position for one input timestamp.
struct TimelinePoint {
    /// The monotonic elapsed time that schedules delivery of the replay event.
    at: Duration,
    /// Whether this timestamp caused the first clamped backward jump.
    first_timestamp_regression: bool,
}

impl ReplayTimeline {
    /// Schedules a timestamp in milliseconds since the Unix epoch and advances
    /// the timeline state.
    fn schedule(&mut self, millis: i64) -> TimelinePoint {
        let had_timestamp_regression = self.has_timestamp_regression;
        let scheduled_millis = match self.scheduled_millis {
            Some(current) if millis < current => {
                self.has_timestamp_regression = true;
                current
            }
            _ => millis,
        };
        let origin_millis = *self.origin_millis.get_or_insert(scheduled_millis);
        self.scheduled_millis = Some(scheduled_millis);

        let elapsed_millis = u64::try_from(scheduled_millis - origin_millis)
            .expect("clamping keeps scheduled timestamps at or after the origin");
        TimelinePoint {
            at: Duration::from_millis(elapsed_millis),
            first_timestamp_regression: !had_timestamp_regression && self.has_timestamp_regression,
        }
    }

    /// The UTC time at replay position zero.
    ///
    /// Returns `None` before the first call of [`ReplayTimeline::schedule()`].
    fn start(&self) -> Option<UtcDateTime> {
        let nanos = i128::from(self.origin_millis?) * 1_000_000;
        UtcDateTime::from_unix_timestamp_nanos(nanos).ok()
    }

    /// Reports whether NMEA replay must emit its file-level regression warning.
    fn has_timestamp_regression(&self) -> bool {
        self.has_timestamp_regression
    }
}

/// One valid fix of an IGC file.
struct IgcFix {
    line_number: usize,
    /// The milliseconds since the Unix epoch.
    millis: i64,
    position: LatLon,
}

/// All valid fixes of an IGC file in file order, which give the velocities
/// that the file does not contain.
struct IgcFixes(Vec<IgcFix>);

impl IgcFixes {
    fn from_lines(lines: &[Result<Line, LineError>]) -> Self {
        let fixes = lines
            .iter()
            .flatten()
            .filter_map(|line| match &line.record {
                Record::B(fix) if fix.valid => Some(IgcFix {
                    line_number: line.number,
                    millis: IgcTimestamp::new(line.timestamp?)?.millis,
                    position: LatLon::from_degrees(fix.lat(), fix.lon()),
                }),
                _ => None,
            });
        Self(fixes.collect())
    }

    /// Derives the ground speed and the track at the fix on the given line.
    ///
    /// They come from the straight line between the fix before and the fix
    /// after. Its direction is close to the track in a steady turn, while the
    /// line from the fix before alone points to an earlier track. A fix that
    /// is more than [`MAX_FIX_INTERVAL_MILLIS`] away does not count, and the
    /// fix on the given line replaces it.
    ///
    /// Returns `None` without a usable fix before or after. The track is `None`
    /// when the position does not change.
    fn velocity_at(&self, line_number: usize) -> Option<(Speed, Option<Angle>)> {
        let Self(fixes) = self;
        let index = fixes
            .binary_search_by_key(&line_number, |fix| fix.line_number)
            .ok()?;
        let fix = &fixes[index];
        let usable = 0..=MAX_FIX_INTERVAL_MILLIS;
        let start = fixes[..index]
            .last()
            .filter(|previous| usable.contains(&(fix.millis - previous.millis)))
            .unwrap_or(fix);
        let end = fixes
            .get(index + 1)
            .filter(|next| usable.contains(&(next.millis - fix.millis)))
            .unwrap_or(fix);

        let millis = u64::try_from(end.millis - start.millis).ok()?;
        if millis == 0 {
            return None;
        }
        let (distance, bearing) = start.position.distance_bearing(end.position);
        let speed = distance / Duration::from_millis(millis);
        Some((speed, (distance.as_meters() > 0.).then_some(bearing)))
    }
}

struct IgcEventBuilder {
    /// The IGC timestamp in milliseconds since the Unix epoch. B and K
    /// records with the same timestamp share one builder.
    ///
    /// A clamped timestamp regression can give two builders the same replay
    /// position. `push_or_merge_igc_event()` then joins their payloads, but
    /// their data stays in separate sentences.
    source_millis: i64,
    at: Duration,
    payload: Vec<u8>,
    pressure_altitude: Option<Length>,
    lxwp0: Option<Lxwp0>,
    lxwp0_line: Option<usize>,
}

impl IgcEventBuilder {
    fn new(source_millis: i64, at: Duration) -> Self {
        Self {
            source_millis,
            at,
            payload: Vec::new(),
            pressure_altitude: None,
            lxwp0: None,
            lxwp0_line: None,
        }
    }

    fn add_fix(
        &mut self,
        fix: &BRecord,
        fixes: &IgcFixes,
        line_number: usize,
        warnings: &mut Vec<String>,
        time: Time,
        date: Date,
    ) {
        let extensions = &fix.extensions;
        let position = LatLon::from_degrees(fix.lat(), fix.lon());
        let (rmc_status, fix_quality, fix_dimension) = if fix.valid {
            (
                RmcStatus::Active,
                GgaFixQuality::Gps,
                PgrmzFixDimension::ThreeDimensional,
            )
        } else {
            (
                RmcStatus::Void,
                GgaFixQuality::Invalid,
                PgrmzFixDimension::NoFix,
            )
        };

        let speed_over_ground = if declares(extensions, GroundSpeed::CODE) {
            extension_value::<GroundSpeed>(extensions, line_number, warnings)
                .map(Speed::from_kilometers_per_hour)
        } else {
            fixes.velocity_at(line_number).map(|(speed, _)| speed)
        };
        let course_over_ground = if declares(extensions, TrueTrack::CODE) {
            extension_value::<TrueTrack>(extensions, line_number, warnings)
                .map(|track| Angle::from_degrees(f64::from(track)))
        } else {
            fixes.velocity_at(line_number).and_then(|(_, track)| track)
        };
        let rmc = Rmc {
            talker: Talker::Gps,
            utc_time: Some(time),
            status: rmc_status,
            position: Some(position),
            speed_over_ground,
            course_over_ground,
            date: Some(date),
            magnetic_variation: None,
            mode: None,
        };
        append_igc_sentence(
            &mut self.payload,
            Vec::<u8>::try_from(&rmc),
            "RMC",
            line_number,
            warnings,
        );

        let (altitude, geoid_separation) = if fix.gnss_altitude == 0. {
            (None, None)
        } else {
            let ellipsoid_altitude =
                EllipsoidAltitude::new(Length::from_meters(f64::from(fix.gnss_altitude)));
            (
                Some(updraft_egm96::ellipsoidal_to_msl(position, ellipsoid_altitude).into_inner()),
                Some(updraft_egm96::undulation(position)),
            )
        };
        let gga = Gga {
            talker: Talker::Gps,
            utc_time: Some(time),
            position: Some(position),
            fix_quality,
            satellites_used: extension_value::<SatellitesInUse>(extensions, line_number, warnings),
            hdop: None,
            altitude,
            geoid_separation,
            dgps_age: None,
            dgps_station: None,
        };
        append_igc_sentence(
            &mut self.payload,
            Vec::<u8>::try_from(&gga),
            "GGA",
            line_number,
            warnings,
        );

        self.pressure_altitude = (fix.pressure_altitude != 0.)
            .then(|| Length::from_meters(f64::from(fix.pressure_altitude)));
        if let Some(pressure_altitude) = self.pressure_altitude {
            append_igc_sentence(
                &mut self.payload,
                Vec::<u8>::try_from(&Pgrmz {
                    altitude: Some(pressure_altitude),
                    fix_dimension,
                }),
                "PGRMZ",
                line_number,
                warnings,
            );
        }

        let true_airspeed = extension_value::<TrueAirspeed>(extensions, line_number, warnings)
            .map(Speed::from_kilometers_per_hour);
        let vario = extension_value::<TotalEnergyVario>(extensions, line_number, warnings)
            .map(Speed::from_meters_per_second);
        if true_airspeed.is_some() || vario.is_some() || self.lxwp0.is_some() {
            let lxwp0 = self.lxwp0.get_or_insert_with(empty_lxwp0);
            lxwp0.true_airspeed = true_airspeed;
            lxwp0.pressure_altitude = self.pressure_altitude;
            lxwp0.vario_samples = vario.into_iter().collect();
            self.lxwp0_line = Some(line_number);
        }

        if let Some(outside_air_temperature) =
            extension_value::<OutsideAirTemperature>(extensions, line_number, warnings)
        {
            append_igc_sentence(
                &mut self.payload,
                Vec::<u8>::try_from(&Plxvs {
                    outside_air_temperature: Some(outside_air_temperature),
                    mode: None,
                    supply_voltage: None,
                    igc_pressure_altitude: self.pressure_altitude,
                    flap_position: None,
                }),
                "PLXVS",
                line_number,
                warnings,
            );
        }

        let level = extension_value::<EngineNoiseLevel>(extensions, line_number, warnings);
        if level.is_some() {
            let pcaid = Pcaid {
                last_point_logged: None,
                pressure_altitude: self.pressure_altitude,
                engine_noise_level: level,
                log_flags: None,
            };
            let sentence = Vec::<u8>::try_from(&pcaid);
            append_igc_sentence(&mut self.payload, sentence, "PCAID", line_number, warnings);
        }
    }

    fn add_wind(
        &mut self,
        wind_direction: Option<Angle>,
        wind_speed: Option<Speed>,
        line_number: usize,
    ) {
        let lxwp0 = self.lxwp0.get_or_insert_with(empty_lxwp0);
        lxwp0.pressure_altitude = self.pressure_altitude;
        lxwp0.wind_direction = wind_direction;
        lxwp0.wind_speed = wind_speed;
        self.lxwp0_line = Some(line_number);
    }

    fn finish(mut self, warnings: &mut Vec<String>) -> ReplayEvent {
        if let Some(lxwp0) = self.lxwp0 {
            append_igc_sentence(
                &mut self.payload,
                Vec::<u8>::try_from(&lxwp0),
                "LXWP0",
                self.lxwp0_line.expect("LXWP0 source line exists"),
                warnings,
            );
        }
        ReplayEvent::new(self.at, Bytes::from(self.payload))
    }
}

/// The error for a file or a position that a [`Replay`] cannot use.
#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum ReplayError {
    #[error("NMEA file has no valid RMC or GGA timestamp")]
    MissingTimestamp,
    #[error("IGC file has no usable B record")]
    MissingFix,
    #[error(transparent)]
    Encode(#[from] EncodeError),
    #[error("skip {skip:?} exceeds replay duration {duration:?}")]
    SkipExceedsDuration { skip: Duration, duration: Duration },
}

impl Replay {
    /// Divides an NMEA file into events at its RMC and GGA times.
    ///
    /// The payloads of all events together are the unchanged bytes of the
    /// file. An event starts at a sentence with a later time. Sentences without
    /// a time stay in the event before them. Bytes before the first time belong
    /// to the first event.
    ///
    /// The dates come from the RMC sentences with a valid fix. A time without a
    /// date is at most 12 hours from the time before it. A file without a date
    /// starts on `load_date`, which is the UTC date when the caller loads the
    /// file.
    ///
    /// # Errors
    ///
    /// Returns [`ReplayError::MissingTimestamp`] when no RMC or GGA sentence
    /// has a time.
    pub fn from_nmea(bytes: Vec<u8>, load_date: CalendarDate) -> Result<Self, ReplayError> {
        let source = Bytes::from(bytes);
        let source_len = source.len();
        let mut input = source.as_ref();
        let mut anchors = Vec::new();

        loop {
            let input_offset = source_len - input.len();
            // The parser consumes leading line breaks. Record the frame start first.
            let frame_offset = input_offset
                + input
                    .iter()
                    .position(|byte| !matches!(byte, b'\r' | b'\n'))
                    .unwrap_or(input.len());

            match parse(&mut input) {
                Step::Frame(message) => {
                    anchors.extend(NmeaAnchor::from_message(&message, frame_offset));
                }
                Step::Rejected(_) => {}
                Step::Incomplete => break,
            }
        }

        let first_time = anchors.first().ok_or(ReplayError::MissingTimestamp)?.time;
        // The first date also dates the times before it.
        let mut millis = anchors
            .iter()
            .find_map(NmeaAnchor::dated_millis)
            .unwrap_or_else(|| unix_millis(load_date, first_time));

        let mut timeline = ReplayTimeline::default();
        let mut events = Vec::new();
        let mut duration = Duration::ZERO;
        let mut range_start = 0;

        for anchor in anchors {
            millis = anchor
                .dated_millis()
                .unwrap_or_else(|| nearest_with_time_of_day(millis, anchor.time));
            let at = timeline.schedule(millis).at;
            // Equal or clamped anchors remain in the current event.
            if at > duration {
                let payload = source.slice(range_start..anchor.offset);
                events.push(ReplayEvent::new(duration, payload));
                range_start = anchor.offset;
                duration = at;
            }
        }
        events.push(ReplayEvent::new(duration, source.slice(range_start..)));

        Ok(Self {
            start: timeline.start().ok_or(ReplayError::MissingTimestamp)?,
            events,
            duration,
            warnings: timeline
                .has_timestamp_regression()
                .then(|| "NMEA replay timestamps moved backward".to_owned())
                .into_iter()
                .collect(),
        })
    }

    /// Converts the records of an IGC file to NMEA sentences.
    ///
    /// The conversion derives the ground speed and the track from the positions
    /// when the file does not declare the `GSP` or `TRT` extension.
    ///
    /// The conversion skips records and fields that it cannot use. Most of them
    /// add an entry to [`Replay::warnings()`].
    ///
    /// # Errors
    ///
    /// - [`ReplayError::MissingFix`] when the file has no usable `B` record
    ///   after a `DTE` header.
    /// - [`ReplayError::Encode`] when the recorder identification does not fit
    ///   in an LXWP1 sentence.
    pub fn from_igc(input: impl Into<Bytes>) -> Result<Self, ReplayError> {
        let mut events = Vec::<ReplayEvent>::new();
        let mut event_builder = None;
        let mut timeline = ReplayTimeline::default();
        let mut identification = empty_lxwp1();
        let mut recorder_type = String::new();
        let mut firmware_version = String::new();
        let mut has_fix = false;
        let mut warnings = Vec::new();

        let lines: Vec<_> = Reader::new(input, Policy::lenient()).collect();
        let fixes = IgcFixes::from_lines(&lines);

        for line in lines {
            let line = match line {
                Ok(line) => line,
                Err(error) => {
                    if let Some(record_type) = error.record_type.filter(is_mapped_igc_record_type) {
                        warnings.push(format!(
                            "IGC line {}: invalid {} record",
                            error.line_number,
                            char::from(record_type)
                        ));
                    }
                    continue;
                }
            };
            let line_number = line.number;
            match (line.record, line.timestamp) {
                (Record::A(record), _) => {
                    identification.serial = nonempty_text(&record.serial.decode());
                    omit_invalid_igc_identification_field(
                        &mut identification,
                        "A",
                        line_number,
                        &mut warnings,
                    );
                }
                (Record::H(header), _) => match header.value {
                    HValue::Other { code: Tlc::DTE, .. } => {
                        warnings.push(format!("IGC line {line_number}: invalid DTE field"));
                    }
                    HValue::RecorderType(text) => {
                        recorder_type = text.decode().into_owned();
                        identification.product =
                            recorder_type.rsplit(',').next().and_then(nonempty_text);
                        omit_invalid_igc_identification_field(
                            &mut identification,
                            "FTY",
                            line_number,
                            &mut warnings,
                        );
                    }
                    HValue::FirmwareVersion(text) => {
                        firmware_version = text.decode().into_owned();
                        identification.software_version = nonempty_text(&firmware_version);
                        omit_invalid_igc_identification_field(
                            &mut identification,
                            "RFW",
                            line_number,
                            &mut warnings,
                        );
                    }
                    HValue::HardwareVersion(text) => {
                        identification.hardware_version = nonempty_text(&text.decode());
                        omit_invalid_igc_identification_field(
                            &mut identification,
                            "RHW",
                            line_number,
                            &mut warnings,
                        );
                    }
                    _ => {}
                },
                (Record::B(fix), Some(timestamp)) => {
                    let Some(timestamp) = IgcTimestamp::new(timestamp) else {
                        warnings.push(format!("IGC line {line_number}: invalid B record"));
                        continue;
                    };
                    has_fix = true;

                    let at = schedule_igc_timestamp(
                        &mut timeline,
                        timestamp.millis,
                        line_number,
                        &mut warnings,
                    );

                    current_igc_event_builder(
                        &mut events,
                        &mut event_builder,
                        timestamp.millis,
                        at,
                        &mut warnings,
                    )
                    .add_fix(
                        &fix,
                        &fixes,
                        line_number,
                        &mut warnings,
                        timestamp.time,
                        timestamp.date,
                    );
                }
                (Record::K(record), Some(timestamp)) => {
                    let extensions = &record.extensions;
                    let wind_direction =
                        extension_value::<WindDirection>(extensions, line_number, &mut warnings)
                            .map(|direction| Angle::from_degrees(f64::from(direction)));
                    let wind_speed =
                        extension_value::<WindSpeed>(extensions, line_number, &mut warnings)
                            .filter(|_| has_usable_wind_speed(&recorder_type, &firmware_version))
                            .or_else(|| {
                                extension_value::<WindVelocity>(
                                    extensions,
                                    line_number,
                                    &mut warnings,
                                )
                            })
                            .map(Speed::from_kilometers_per_hour);
                    if wind_direction.is_none() && wind_speed.is_none() {
                        continue;
                    }
                    let Some(timestamp) = IgcTimestamp::new(timestamp) else {
                        warnings.push(format!("IGC line {line_number}: invalid K record"));
                        continue;
                    };

                    let at = schedule_igc_timestamp(
                        &mut timeline,
                        timestamp.millis,
                        line_number,
                        &mut warnings,
                    );

                    current_igc_event_builder(
                        &mut events,
                        &mut event_builder,
                        timestamp.millis,
                        at,
                        &mut warnings,
                    )
                    .add_wind(wind_direction, wind_speed, line_number);
                }
                _ => {}
            }
        }

        if !has_fix {
            return Err(ReplayError::MissingFix);
        }
        if let Some(event) = event_builder {
            push_or_merge_igc_event(&mut events, event.finish(&mut warnings));
        }
        let duration = events
            .last()
            .map(ReplayEvent::at)
            .ok_or(ReplayError::MissingFix)?;
        insert_periodic_igc_identification(
            &mut events,
            Bytes::from(Vec::<u8>::try_from(&identification)?),
            duration,
        );

        Ok(Self {
            start: timeline.start().ok_or(ReplayError::MissingFix)?,
            events,
            duration,
            warnings,
        })
    }

    /// The UTC time at replay position zero.
    pub fn start(&self) -> UtcDateTime {
        self.start
    }

    /// All events, with positions that strictly increase from zero.
    pub fn events(&self) -> &[ReplayEvent] {
        &self.events
    }

    /// The position of the last event.
    pub fn duration(&self) -> Duration {
        self.duration
    }

    /// Messages about the parts of the file that the replay changed or skipped.
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Returns the events at or after the position `skip`.
    ///
    /// # Errors
    ///
    /// Returns [`ReplayError::SkipExceedsDuration`] when `skip` is after the
    /// last event.
    pub fn events_from(&self, skip: Duration) -> Result<&[ReplayEvent], ReplayError> {
        if skip > self.duration {
            return Err(ReplayError::SkipExceedsDuration {
                skip,
                duration: self.duration,
            });
        }

        let first = self.events.partition_point(|event| event.at < skip);
        Ok(&self.events[first..])
    }
}

/// The calendar date and time of one IGC record, which NMEA sentences need.
struct IgcTimestamp {
    /// The milliseconds since the Unix epoch, which order the records.
    millis: i64,
    date: Date,
    time: Time,
}

impl IgcTimestamp {
    /// Converts a timestamp of the IGC reader to a calendar date and time.
    ///
    /// The time keeps milliseconds and drops smaller fractions of a second.
    ///
    /// Returns `None` for a timestamp outside the range of the `time` crate.
    fn new(timestamp: igcfile::Timestamp) -> Option<Self> {
        let date_time = UtcDateTime::try_from(timestamp).ok()?;
        let millis = i64::try_from(date_time.unix_timestamp_nanos() / 1_000_000).ok()?;
        let date = Date::new(
            u16::try_from(date_time.year()).ok()?,
            u8::from(date_time.month()),
            date_time.day(),
        );
        let time = Time::from_hms_millis(
            date_time.hour(),
            date_time.minute(),
            date_time.second(),
            date_time.millisecond(),
        )?;
        Some(Self { millis, date, time })
    }
}

fn schedule_igc_timestamp(
    timeline: &mut ReplayTimeline,
    millis: i64,
    line_number: usize,
    warnings: &mut Vec<String>,
) -> Duration {
    let point = timeline.schedule(millis);
    if point.first_timestamp_regression {
        warnings.push(format!("IGC line {line_number}: timestamp moved backward"));
    }
    point.at
}

fn current_igc_event_builder<'a>(
    events: &mut Vec<ReplayEvent>,
    current: &'a mut Option<IgcEventBuilder>,
    source_millis: i64,
    at: Duration,
    warnings: &mut Vec<String>,
) -> &'a mut IgcEventBuilder {
    if let Some(event) = current.take_if(|event| event.source_millis != source_millis) {
        push_or_merge_igc_event(events, event.finish(warnings));
    }

    current.get_or_insert_with(|| IgcEventBuilder::new(source_millis, at))
}

fn push_or_merge_igc_event(events: &mut Vec<ReplayEvent>, event: ReplayEvent) {
    if let Some(previous) = events.last_mut()
        && previous.at == event.at
    {
        let mut combined = Vec::with_capacity(previous.payload.len() + event.payload.len());
        combined.extend_from_slice(&previous.payload);
        combined.extend_from_slice(&event.payload);
        previous.payload = Bytes::from(combined);
    } else {
        events.push(event);
    }
}

fn append_igc_sentence(
    payload: &mut Vec<u8>,
    sentence: Result<Vec<u8>, EncodeError>,
    sentence_name: &str,
    line_number: usize,
    warnings: &mut Vec<String>,
) {
    match sentence {
        Ok(sentence) => payload.extend(sentence),
        Err(_) => warnings.push(format!(
            "IGC line {line_number}: {sentence_name} sentence cannot be encoded"
        )),
    }
}

fn insert_periodic_igc_identification(
    events: &mut Vec<ReplayEvent>,
    identification: Bytes,
    duration: Duration,
) {
    for seconds in (0..=duration.as_secs()).step_by(60) {
        let at = Duration::from_secs(seconds);
        match events.binary_search_by_key(&at, ReplayEvent::at) {
            Ok(index) => {
                let event = &mut events[index];
                let mut payload = Vec::with_capacity(identification.len() + event.payload.len());
                payload.extend_from_slice(&identification);
                payload.extend_from_slice(&event.payload);
                event.payload = Bytes::from(payload);
            }
            Err(index) => events.insert(index, ReplayEvent::new(at, identification.clone())),
        }
    }
}

fn is_mapped_igc_record_type(record_type: &u8) -> bool {
    matches!(record_type, b'A' | b'H' | b'I' | b'J' | b'B' | b'K')
}

fn empty_lxwp0() -> Lxwp0 {
    Lxwp0 {
        logger_running: None,
        true_airspeed: None,
        pressure_altitude: None,
        vario_samples: Vec::new(),
        heading: None,
        wind_direction: None,
        wind_speed: None,
    }
}

fn empty_lxwp1() -> Lxwp1 {
    Lxwp1 {
        product: None,
        serial: None,
        software_version: None,
        hardware_version: None,
        license: None,
    }
}

fn nonempty_text(value: &str) -> Option<Box<str>> {
    (!value.is_empty()).then(|| value.into())
}

fn omit_invalid_igc_identification_field(
    identification: &mut Lxwp1,
    field: &'static str,
    line_number: usize,
    warnings: &mut Vec<String>,
) {
    if Vec::<u8>::try_from(&*identification).is_ok() {
        return;
    }

    match field {
        "A" => identification.serial = None,
        "FTY" => identification.product = None,
        "RFW" => identification.software_version = None,
        "RHW" => identification.hardware_version = None,
        _ => unreachable!("mapped IGC identification field"),
    }
    warnings.push(format!("IGC line {line_number}: invalid {field} field"));
}

/// Whether the `WSP` values of a flight recorder have the unit that their width
/// defines.
///
/// Naviter recorders write 3 digits, which means whole km/h. Up to the firmware
/// `3.11.0+3589`, the values are hundredths of a km/h with an upper limit of
/// `999` instead. Most winds are above this limit, so these values are not
/// usable. The first firmware versions have no build number.
fn has_usable_wind_speed(recorder_type: &str, firmware_version: &str) -> bool {
    const LAST_WRONG_BUILD: u32 = 3589;

    let build = firmware_version.rsplit_once('+');
    let build = build.and_then(|(_, build)| build.trim().parse::<u32>().ok());
    !recorder_type.starts_with("Naviter,") || build.is_some_and(|build| build > LAST_WRONG_BUILD)
}

/// Reads the typed value of one extension that the layout declares.
///
/// See [`declared_extension_value()`] for the warnings.
fn extension_value<T: ExtensionValue>(
    extensions: &Extensions,
    line_number: usize,
    warnings: &mut Vec<String>,
) -> Option<T::Value> {
    let value = extensions.get::<T>();
    declared_extension_value(extensions, T::CODE, value, line_number, warnings)
}

/// Reports whether the layout declares the extension `code`.
fn declares(extensions: &Extensions, code: Tlc) -> bool {
    let entries = extensions.layout().entries();
    entries.iter().any(|entry| entry.code == code)
}

/// Reports whether the record holds only `?` bytes for the extension `code`.
fn is_unavailable(extensions: &Extensions, code: Tlc) -> bool {
    let bytes = extensions.get_bytes(code);
    bytes.is_some_and(|bytes| bytes.iter().all(|&byte| byte == b'?'))
}

/// Returns the value of the extension `code`, and warns when the layout
/// declares `code` but the record holds an invalid value for it.
///
/// The value is invalid when the length of the record differs from the layout
/// or when the bytes do not decode. A value of only `?` bytes gives no warning,
/// because the IGC specification uses it for data that is not available.
fn declared_extension_value<T>(
    extensions: &Extensions,
    code: Tlc,
    value: Option<T>,
    line_number: usize,
    warnings: &mut Vec<String>,
) -> Option<T> {
    if value.is_none() && declares(extensions, code) && !is_unavailable(extensions, code) {
        warnings.push(format!(
            "IGC line {line_number}: invalid {code} extension",
            code = code.as_str()
        ));
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
    use std::assert_matches;

    /// The load date for tests that do not use it.
    const ANY_DATE: CalendarDate = UtcDateTime::UNIX_EPOCH.date();
    const BASIC: &[u8] = include_bytes!("../../../testdata/nmea/basic.nmea");
    const BASIC_IGC: &str = include_str!("../../../testdata/igc/basic.igc");
    const WAVE_IGC: &str = include_str!("../../../testdata/weglide_1015312.igc");
    const REPRESENTATIVE_IGC: &str = include_str!("../../../testdata/weglide_1141558.igc");

    #[test]
    fn loads_the_representative_igc_recording() {
        let replay = assert_ok!(Replay::from_igc(REPRESENTATIVE_IGC));
        let events = replay.events();
        let event_times = event_times(&replay);
        let mut ordered_times = event_times.clone();
        ordered_times.sort_unstable();
        ordered_times.dedup();

        assert_eq!(event_times, ordered_times);
        assert_some_eq!(event_times.first().copied(), Duration::ZERO);
        assert_some_eq!(event_times.last().copied(), replay.duration());
        assert_eq!(replay.duration(), Duration::from_secs(18_817));
        assert!(replay.warnings().is_empty());

        for index in [0, events.len() / 2, events.len() - 1] {
            assert_payload_parses(&events[index]);
        }
        insta::assert_snapshot!(payload_text(&events[0]));
    }

    #[test]
    fn converts_igc_fixes_to_nmea_events() {
        let replay = assert_ok!(Replay::from_igc(BASIC_IGC));

        assert_eq!(
            event_times(&replay),
            [Duration::ZERO, Duration::from_secs(1)]
        );
        assert_eq!(replay.duration(), Duration::from_secs(1));

        let first_payload = assert_ok!(str::from_utf8(replay.events()[0].payload()));
        insta::assert_snapshot!(first_payload);
    }

    #[test]
    fn only_events_with_a_valid_position_have_a_fix() {
        let nmea = b"$GPRMC,120000.00,V,,,,,,,010126,,,N\r\n\
            $GPGGA,120001.00,5049.38,N,00611.16,E,1,08,1.0,200.0,M,,M,,\r\n\
            $GPGGA,120002.00,5049.38,N,00611.16,E,0,00,,,M,,M,,\r\n\
            $GPRMC,120003.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n\
            $GPRMC,120004.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,N\r\n";
        let replay = assert_ok!(Replay::from_nmea(nmea.to_vec(), ANY_DATE));
        let fixes: Vec<_> = replay.events().iter().map(ReplayEvent::has_fix).collect();
        assert_eq!(fixes, [false, true, false, true, false]);
    }

    #[test]
    fn reads_igc_input_with_windows_1252_text() {
        let replay = assert_ok!(Replay::from_igc(
            &b"HFDTE040726\n\
               HFPLTPILOTINCHARGE:M\xfcller\n\
               B1347495200000N00700000EA0304801000\n"[..]
        ));

        first_rmc(&replay.events()[0]);
        assert!(replay.warnings().is_empty());
    }

    #[test]
    fn maps_igc_siu_extension_to_gga() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nI023638FXA3940SIU\nB1347495200000N00700000EA030480100012309\n"
        ));

        assert_some_eq!(first_gga(&replay.events()[0]).satellites_used, 9);
    }

    #[test]
    fn maps_igc_gsp_and_trt_extensions_to_rmc() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nI023640GSP4143TRT\nB1347495200000N00700000EA030480100018520271\n"
        ));
        let rmc = first_rmc(&replay.events()[0]);

        let speed = assert_some!(rmc.speed_over_ground);
        assert_abs_diff_eq!(speed.as_knots(), 100.0, epsilon = 1e-12);
        assert_some_eq!(
            rmc.course_over_ground.map(|track| track.as_degrees()),
            271.0
        );
    }

    #[test]
    fn derives_igc_velocity_from_the_fixes_on_both_sides() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             B1200000000000N00000000EA0000000100\n\
             B1200010000030N00000000EA0000000100\n\
             B1200020000030N00000030EA0000000100\n"
        ));

        insta::assert_snapshot!(velocities(replay.events()), @r"
        55.3 m/s 0.0°
        39.2 m/s 45.2°
        55.7 m/s 90.0°
        ");
    }

    #[test]
    fn derives_igc_velocity_only_from_fixes_within_five_seconds() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             B1200000000000N00000000EA0000000100\n\
             B1200050000150N00000000EA0000000100\n\
             B1200110000150N00000180EA0000000100\n"
        ));

        insta::assert_snapshot!(velocities(replay.events()), @r"
        55.3 m/s 0.0°
        55.3 m/s 0.0°
        - -
        ");
    }

    #[test]
    fn derives_igc_velocity_only_from_valid_fixes() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             B1200000000000N00000000EA0000000100\n\
             B1200010000500N00000000EV0000000100\n\
             B1200020000060N00000000EA0000000100\n"
        ));

        insta::assert_snapshot!(velocities(replay.events()), @r"
        55.3 m/s 0.0°
        - -
        55.3 m/s 0.0°
        ");
    }

    #[test]
    fn derives_no_igc_velocity_across_a_time_regression() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             B1200010000000N00000000EA0000000100\n\
             B1200000000030N00000000EA0000000100\n\
             B1200000000060N00000000EA0000000100\n"
        ));

        insta::assert_snapshot!(velocities(replay.events()), @r"
        - -
        - -
        - -
        ");
    }

    #[test]
    fn derives_no_igc_track_without_movement() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             B1200000000000N00000000EA0000000100\n\
             B1200010000000N00000000EA0000000100\n"
        ));

        insta::assert_snapshot!(velocities(replay.events()), @r"
        0.0 m/s -
        0.0 m/s -
        ");
    }

    #[test]
    fn derives_only_velocity_values_that_the_igc_file_does_not_declare() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I013638GSP\n\
             B1200000000000N00000000EA0000000100036\n\
             B1200010000030N00000000EA0000000100abc\n"
        ));

        insta::assert_snapshot!(velocities(replay.events()), @r"
        10.0 m/s 0.0°
        - 0.0°
        ");
    }

    #[test]
    fn derives_the_velocity_of_a_recorded_igc_flight() {
        let without_velocity = WAVE_IGC.replacen("GSP", "XGS", 1).replacen("TRT", "XTR", 1);
        let replay = assert_ok!(Replay::from_igc(without_velocity));

        insta::assert_snapshot!(velocities(replay.events().iter().step_by(500)));
    }

    #[test]
    fn maps_a_three_digit_igc_gsp_extension_in_whole_kilometers_per_hour() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nI013638GSP\nB1347495200000N00700000EA0304801000185\n"
        ));

        let speed = assert_some!(first_rmc(&replay.events()[0]).speed_over_ground);
        assert_abs_diff_eq!(speed.as_kilometers_per_hour(), 185.0, epsilon = 1e-12);
    }

    #[test]
    fn maps_a_four_digit_igc_vat_extension_in_tenths() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nI013639VAT\nB1347495200000N00700000EA0304801000-012\n"
        ));

        assert_eq!(
            first_lxwp0(&replay.events()[0]).vario_samples,
            [Speed::from_meters_per_second(-1.2)]
        );
    }

    #[test]
    fn maps_igc_tas_and_vat_extensions_to_lxwp0() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nI023640TAS4145VAT\nB1347495200000N00700000EA03048010003600000123\n"
        ));
        let lxwp0 = first_lxwp0(&replay.events()[0]);

        assert_some_eq!(
            lxwp0
                .true_airspeed
                .map(|speed| speed.as_kilometers_per_hour()),
            360.0
        );
        assert_some_eq!(lxwp0.pressure_altitude, Length::from_meters(3048.0));
        assert_eq!(lxwp0.vario_samples, [Speed::from_meters_per_second(1.23)]);
    }

    #[test]
    fn maps_igc_oat_extension_to_plxvs() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nI013639OAT\nB1347495200000N00700000EA0304801000-123\n"
        ));
        let plxvs = first_plxvs(&replay.events()[0]);

        assert_some_eq!(plxvs.outside_air_temperature, -12.3);
        assert_some_eq!(plxvs.igc_pressure_altitude, Length::from_meters(3048.0));
    }

    #[test]
    fn maps_igc_enl_extension_to_pcaid() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I013638ENL\n\
             B1347495200000N00700000EA0304801000345\n\
             B1347505200000N00700000EA0304801000000\n\
             B1347515200000N00700000EA0304801000???\n"
        ));

        let levels = replay.events().iter().map(engine_noise_level);
        assert_eq!(levels.collect::<Vec<_>>(), [Some(345), Some(0), None]);
        assert!(replay.warnings().is_empty());
    }

    #[test]
    fn warns_about_a_partly_unavailable_value_and_a_wrong_record_length() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I013638ENL\n\
             B1347495200000N00700000EA03048010001?3\n\
             B1347505200000N00700000EA0304801000??\n\
             B1347515200000N00700000EA0304801000????\n"
        ));

        let levels = replay.events().iter().map(engine_noise_level);
        assert_eq!(levels.collect::<Vec<_>>(), [None, None, None]);
        assert_eq!(
            replay.warnings(),
            [
                "IGC line 3: invalid ENL extension",
                "IGC line 4: invalid ENL extension",
                "IGC line 5: invalid ENL extension",
            ]
        );
    }

    #[test]
    fn omits_unavailable_i_defined_extensions_without_a_warning() {
        let unavailable = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I073637SIU3842GSP4345TRT4650TAS5155VAT5659OAT6062ENL\n\
             B1347495200000N00700000EA0304801000???????????????????????????\n"
        ));
        let undeclared = assert_ok!(Replay::from_igc(
            "HFDTE040726\nB1347495200000N00700000EA0304801000\n"
        ));

        let payload = payload_text(&unavailable.events()[0]);
        assert_eq!(payload, payload_text(&undeclared.events()[0]));
        assert!(unavailable.warnings().is_empty());
    }

    #[test]
    fn leaves_zero_pressure_altitude_empty_in_extension_sentences() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nI023640TAS4144OAT\nB1347495200000N00700000EA000000100036000-123\n"
        ));
        let event = &replay.events()[0];

        assert_none!(first_lxwp0(event).pressure_altitude);
        assert_none!(first_plxvs(event).igc_pressure_altitude);
    }

    #[test]
    fn ignores_igc_extension_bytes_without_an_i_definition() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nB1347495200000N00700000EA030480100009185202713600000123-123\n"
        ));
        let event = &replay.events()[0];

        let rmc = first_rmc(event);
        assert_none!(rmc.speed_over_ground);
        assert_none!(rmc.course_over_ground);
        assert_none!(first_gga(event).satellites_used);
        assert_eq!(payload_text(event).lines().count(), 4);
    }

    #[test]
    fn emits_all_i_defined_flight_extensions_in_sentence_order() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I073637SIU3842GSP4345TRT4650TAS5155VAT5659OAT6062ENL\n\
             B1347495200000N00700000EA030480100009185202713600000123-123345\n"
        ));

        insta::assert_snapshot!(payload_text(&replay.events()[0]));
    }

    #[test]
    fn maps_igc_recorder_identification_to_lxwp1() {
        let replay = assert_ok!(Replay::from_igc(
            "ALXV123\n\
             HFDTE040726\n\
             HFFTYFRTYPE:LXNAV,LX9070PF\n\
             HFRFWFIRMWAREVERSION:9.54\n\
             HFRHWHARDWAREVERSION:38\n\
             B1347495200000N00700000EA0304801000\n"
        ));

        insta::assert_debug_snapshot!(first_lxwp1(&replay.events()[0]));
    }

    #[test]
    fn emits_lxwp1_with_empty_recorder_identification() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nB1347495200000N00700000EA0304801000\n"
        ));

        insta::assert_debug_snapshot!(first_lxwp1(&replay.events()[0]));
    }

    #[test]
    fn repeats_lxwp1_every_minute_through_the_replay_duration() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             B1347495200000N00700000EA0304801000\n\
             B1349495200000N00700000EA0304801000\n"
        ));

        assert_eq!(
            event_times(&replay),
            [
                Duration::ZERO,
                Duration::from_secs(60),
                Duration::from_secs(120),
            ]
        );
        for event in replay.events() {
            first_lxwp1(event);
        }
    }

    #[test]
    fn maps_j_defined_wind_extensions_from_an_unmatched_k_record() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             J020810WDI1115WSP\n\
             K13474927118520\n\
             B1347505200000N00700000EA0304801000\n"
        ));

        assert_eq!(
            event_times(&replay),
            [Duration::ZERO, Duration::from_secs(1)]
        );
        let wind = first_lxwp0(&replay.events()[0]);
        assert_some_eq!(
            wind.wind_direction.map(|direction| direction.as_degrees()),
            271.0
        );
        assert_some_eq!(
            wind.wind_speed.map(|speed| speed.as_kilometers_per_hour()),
            185.2
        );
    }

    #[test]
    fn maps_a_three_digit_igc_wsp_extension() {
        let recorders = [
            ("Example,Recorder", "1.0"),
            ("Naviter,Oudie N IGC", "3.11.0+3595"),
            ("Naviter,Oudie N IGC", "3.11.0+3589"),
            ("Naviter,Oudie N", "2.4.0"),
        ];
        let winds = recorders.map(|(recorder, firmware)| {
            let replay = assert_ok!(Replay::from_igc(format!(
                "HFDTE040726\n\
                 HFFTYFRTYPE:{recorder}\n\
                 HFRFWFIRMWAREVERSION:{firmware}\n\
                 J020810WDI1113WSP\n\
                 K134749271014\n\
                 B1347505200000N00700000EA0304801000\n"
            )));
            assert!(replay.warnings().is_empty());

            let wind = first_lxwp0(&replay.events()[0]);
            let direction = assert_some!(wind.wind_direction).as_degrees();
            let speed = wind.wind_speed.map_or("-".to_owned(), |speed| {
                format!("{:.2} km/h", speed.as_kilometers_per_hour())
            });
            format!("{recorder} {firmware}: {direction:.0}° {speed}")
        });

        insta::assert_snapshot!(winds.join("\n"), @r"
        Example,Recorder 1.0: 271° 14.00 km/h
        Naviter,Oudie N IGC 3.11.0+3595: 271° 14.00 km/h
        Naviter,Oudie N IGC 3.11.0+3589: 271° -
        Naviter,Oudie N 2.4.0: 271° -
        ");
    }

    #[test]
    fn maps_wve_to_lxwp0_wind_speed() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             J010812WVE\n\
             K13474918520\n\
             B1347505200000N00700000EA0304801000\n"
        ));

        let wind = first_lxwp0(&replay.events()[0]);
        assert_some_eq!(
            wind.wind_speed.map(|speed| speed.as_kilometers_per_hour()),
            185.2
        );
    }

    #[test]
    fn uses_wve_without_a_warning_when_wsp_is_unavailable() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             J030810WDI1115WSP1620WVE\n\
             K134749????????18520\n\
             B1347505200000N00700000EA0304801000\n"
        ));

        let wind = first_lxwp0(&replay.events()[0]);
        assert_none!(wind.wind_direction);
        let speed = assert_some!(wind.wind_speed);
        assert_eq!(speed.as_kilometers_per_hour(), 185.2);
        assert!(replay.warnings().is_empty());
    }

    #[test]
    fn ignores_a_k_record_with_only_unavailable_wind_extensions() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             J030810WDI1115WSP1620WVE\n\
             K134749?????????????\n\
             B1347505200000N00700000EA0304801000\n"
        ));

        assert_eq!(event_times(&replay), [Duration::ZERO]);
        assert!(replay.warnings().is_empty());
    }

    #[test]
    fn merges_equal_time_b_and_k_values_into_one_lxwp0_sentence() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I013640TAS\n\
             J020810WDI1115WSP\n\
             B1347495200000N00700000EA030480100036000\n\
             K13474927118520\n"
        ));
        let event = &replay.events()[0];

        assert_eq!(
            payload_text(event)
                .lines()
                .filter(|sentence| sentence.starts_with("$LXWP0"))
                .count(),
            1
        );
        let flight_data = first_lxwp0(event);
        assert_some_eq!(
            flight_data
                .true_airspeed
                .map(|speed| speed.as_kilometers_per_hour()),
            360.0
        );
        assert_some_eq!(
            flight_data
                .pressure_altitude
                .map(|altitude| altitude.as_meters()),
            3048.0
        );
        assert_some_eq!(
            flight_data
                .wind_direction
                .map(|direction| direction.as_degrees()),
            271.0
        );
        assert_some_eq!(
            flight_data
                .wind_speed
                .map(|speed| speed.as_kilometers_per_hour()),
            185.2
        );
    }

    #[test]
    fn does_not_carry_igc_wind_into_a_later_fix() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I013640TAS\n\
             J020810WDI1115WSP\n\
             B1347495200000N00700000EA030480100036000\n\
             K13474927118520\n\
             B1347505200000N00700000EA030480100036000\n"
        ));

        let first = first_lxwp0(&replay.events()[0]);
        assert_some!(first.wind_direction);
        assert_some!(first.wind_speed);
        let second = first_lxwp0(&replay.events()[1]);
        assert_none!(second.wind_direction);
        assert_none!(second.wind_speed);
    }

    #[test]
    fn does_not_merge_wind_from_a_different_clamped_timestamp() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I013640TAS\n\
             J020810WDI1115WSP\n\
             B1347505200000N00700000EA030480100036000\n\
             K13474927118520\n"
        ));

        assert_eq!(replay.events().len(), 1);
        assert_eq!(replay.warnings(), ["IGC line 5: timestamp moved backward"]);
        let flight_data = lxwp0_messages(&replay.events()[0]);
        assert_eq!(flight_data.len(), 2);
        assert_none!(flight_data[0].wind_direction);
        assert_none!(flight_data[0].wind_speed);
        assert_some!(flight_data[1].wind_direction);
        assert_some!(flight_data[1].wind_speed);
    }

    #[test]
    fn omits_zero_igc_altitudes() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726,1\nB1347495200000N00700000EA0000000000\n"
        ));

        insta::assert_snapshot!(payload_text(&replay.events()[0]));
    }

    #[test]
    fn rejects_igc_fixes_before_the_date_header() {
        let error = Replay::from_igc(
            "B1347495200000N00700000EA0304801000\n\
             HFDTE040726\n",
        );

        assert_matches!(error, Err(ReplayError::MissingFix));
    }

    #[test]
    fn maps_igc_navigation_warnings_to_invalid_fixes() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\nB1347495200000N00700000EV0304801000\n"
        ));

        insta::assert_snapshot!(payload_text(&replay.events()[0]));
    }

    #[test]
    fn advances_the_igc_date_after_midnight() {
        for (start_date, expected_date) in [
            ("280224", Date::new(2024, 2, 29)),
            ("290224", Date::new(2024, 3, 1)),
            ("311223", Date::new(2024, 1, 1)),
        ] {
            let input = format!(
                "HFDTE{start_date}\n\
                 B2359595200000N00700000EA0304801000\n\
                 B0000005200000N00700000EA0304801000\n"
            );
            let replay = assert_ok!(Replay::from_igc(input));

            assert_eq!(
                event_times(&replay),
                [Duration::ZERO, Duration::from_secs(1)]
            );
            assert_some_eq!(first_rmc(&replay.events()[1]).date, expected_date);
        }
    }

    #[test]
    fn dates_wind_records_after_midnight() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE311223\n\
             J010810WDI\n\
             B2359595200000N00700000EA0304801000\n\
             K000000271\n\
             B0000015200000N00700000EA0304801000\n"
        ));
        assert_eq!(event_times(&replay), [0, 1, 2].map(Duration::from_secs));
        assert_some_eq!(first_rmc(&replay.events()[2]).date, Date::new(2024, 1, 1));
        assert!(replay.warnings().is_empty());
    }

    #[test]
    fn ignored_wind_records_do_not_advance_the_igc_date() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE311223\n\
             B2359595200000N00700000EA0304801000\n\
             K000000271\n\
             B2359585200000N00700000EA0304801000\n"
        ));
        assert_eq!(event_times(&replay), [Duration::ZERO]);
        let dates: Vec<_> = rmc_messages(&replay.events()[0])
            .into_iter()
            .map(|rmc| rmc.date)
            .collect();
        assert_eq!(dates, [Some(Date::new(2023, 12, 31)); 2]);
        assert_eq!(replay.warnings(), ["IGC line 4: timestamp moved backward"]);
    }

    #[test]
    fn clamps_a_small_igc_timestamp_regression() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             B1347505200000N00700000EA0304801000\n\
             B1347495200000N00700000EA0304801000\n\
             B1347515200000N00700000EA0304801000\n"
        ));

        assert_eq!(
            event_times(&replay),
            [Duration::ZERO, Duration::from_secs(1)]
        );
        assert_eq!(replay.warnings(), ["IGC line 3: timestamp moved backward"]);
    }

    #[test]
    fn rejects_igc_without_a_usable_b_record() {
        let error = Replay::from_igc("HFDTE040726\nB2400005200000N00700000EA0304801000\n");

        assert_matches!(error, Err(ReplayError::MissingFix));
    }

    #[test]
    fn warns_and_continues_after_a_malformed_mapped_record() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             Binvalid\n\
             B1347495200000N00700000EA0304801000\n"
        ));

        assert_eq!(replay.warnings(), ["IGC line 2: invalid B record"]);
        first_rmc(&replay.events()[0]);
    }

    #[test]
    fn ignores_unsupported_igc_records_without_warnings() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             Zunsupported\n\
             B1347495200000N00700000EA0304801000\n"
        ));

        assert!(replay.warnings().is_empty());
    }

    #[test]
    fn warns_and_omits_a_malformed_mapped_extension() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             I013640GSP\n\
             B1347495200000N00700000EA0304801000abcde\n"
        ));

        assert_eq!(replay.warnings(), ["IGC line 3: invalid GSP extension"]);
        assert_none!(first_rmc(&replay.events()[0]).speed_over_ground);
    }

    #[test]
    fn warns_about_a_malformed_date_and_uses_the_next_date() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTEinvalid\n\
             HFDTE040726\n\
             B1347495200000N00700000EA0304801000\n"
        ));

        assert_eq!(replay.warnings(), ["IGC line 1: invalid DTE field"]);
        assert_some_eq!(first_rmc(&replay.events()[0]).date, Date::new(2026, 7, 4));
    }

    #[test]
    fn warns_and_omits_only_the_invalid_recorder_field() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             HFFTYFRTYPE:LXNAV,LX9070PF\n\
             HFRFWFIRMWAREVERSION:9*54\n\
             B1347495200000N00700000EA0304801000\n"
        ));

        assert_eq!(replay.warnings(), ["IGC line 3: invalid RFW field"]);
        let identification = first_lxwp1(&replay.events()[0]);
        assert_some_eq!(identification.product, "LX9070PF".into());
        assert_none!(identification.software_version);
    }

    #[test]
    fn a_malformed_k_record_does_not_remove_its_matching_b_record() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE040726\n\
             J020810WDI1115WSP\n\
             B1347495200000N00700000EA0304801000\n\
             Kinvalid\n"
        ));

        assert_eq!(replay.warnings(), ["IGC line 4: invalid K record"]);
        first_rmc(&replay.events()[0]);
        assert!(lxwp0_messages(&replay.events()[0]).is_empty());
    }

    #[test]
    fn skips_only_a_generated_sentence_that_cannot_be_encoded() {
        let replay = assert_ok!(Replay::from_igc(
            "HFDTE311298\n\
             B2359595200000N00700000EA0304801000\n"
        ));

        assert_eq!(
            replay.warnings(),
            ["IGC line 2: RMC sentence cannot be encoded"]
        );
        assert!(rmc_messages(&replay.events()[0]).is_empty());
        first_gga(&replay.events()[0]);
    }

    #[test]
    fn builds_a_byte_preserving_schedule_and_applies_skip() {
        let replay = assert_ok!(Replay::from_nmea(BASIC.to_vec(), ANY_DATE));

        assert_eq!(
            event_times(&replay),
            [
                Duration::ZERO,
                Duration::from_secs(1),
                Duration::from_secs(2),
                Duration::from_secs(3),
            ]
        );
        assert_eq!(replay.duration(), Duration::from_secs(3));
        assert!(replay.warnings().is_empty());

        let reconstructed = replay
            .events()
            .iter()
            .flat_map(|event| event.payload())
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(reconstructed.as_slice(), BASIC);

        let skipped = assert_ok!(replay.events_from(Duration::from_secs(2)));
        assert_some_eq!(skipped.first().map(ReplayEvent::at), Duration::from_secs(2));
    }

    #[test]
    fn advances_the_nmea_timeline_after_midnight() {
        let input = b"$GPRMC,235959.000,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n\
                      $GPRMC,000000.000,A,5049.40,N,00611.20,E,46.0,271.0,020126,,,A\r\n";
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), ANY_DATE));

        assert_eq!(
            event_times(&replay),
            [Duration::ZERO, Duration::from_secs(1)]
        );
        assert!(replay.warnings().is_empty());
    }

    #[test]
    fn schedules_nmea_dates() {
        let input = b"$GPRMC,120000,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n\
                      $GPRMC,110000,A,5049.40,N,00611.20,E,46.0,271.0,030126,,,A\r\n";
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), ANY_DATE));

        assert_eq!(replay.start().to_string(), "2026-01-01 12:00:00.0 +00");
        assert_eq!(
            event_times(&replay),
            [0, 47 * 60 * 60].map(Duration::from_secs)
        );
        assert!(replay.warnings().is_empty());
    }

    #[test]
    fn clamps_an_nmea_timestamp_regression_across_midnight() {
        let input = b"$GPRMC,000000,A,5049.38,N,00611.16,E,45.0,270.0,020126,,,A\r\n\
                      $GPGGA,235959,5049.38,N,00611.16,E,1,08,1.0,200.0,M,47.0,M,,\r\n\
                      $GPRMC,000001,A,5049.40,N,00611.20,E,46.0,271.0,020126,,,A\r\n";
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), ANY_DATE));

        assert_eq!(event_times(&replay), [0, 1].map(Duration::from_secs));
        assert_eq!(replay.warnings(), ["NMEA replay timestamps moved backward"]);
    }

    #[test]
    fn dates_nmea_times_before_the_first_date() {
        let input = b"$GPGGA,235958,5049.38,N,00611.16,E,1,08,1.0,200.0,M,47.0,M,,\r\n\
                      $GPRMC,000000,A,5049.40,N,00611.20,E,46.0,271.0,010126,,,A\r\n";
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), ANY_DATE));

        assert_eq!(replay.start().to_string(), "2025-12-31 23:59:58.0 +00");
        assert_eq!(event_times(&replay), [0, 2].map(Duration::from_secs));
    }

    #[test]
    fn starts_an_nmea_file_without_a_date_on_the_load_date() {
        let input = b"$GPGGA,235959.5,5049.38,N,00611.16,E,1,08,1.0,200.0,M,47.0,M,,\r\n\
                      $GPGGA,000000.5,5049.38,N,00611.16,E,1,08,1.0,200.0,M,47.0,M,,\r\n";
        let load_date = assert_ok!(CalendarDate::from_ordinal_date(2026, 365));
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), load_date));

        assert_eq!(replay.start().to_string(), "2026-12-31 23:59:59.5 +00");
        assert_eq!(event_times(&replay), [0, 1].map(Duration::from_secs));
    }

    #[test]
    fn ignores_the_date_of_an_nmea_sentence_without_a_fix() {
        let input = b"$GPRMC,120000,V,,,,,,,060180,,,N\r\n\
                      $GPRMC,120001,A,5049.40,N,00611.20,E,46.0,271.0,010126,,,A\r\n";
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), ANY_DATE));

        assert_eq!(replay.start().to_string(), "2026-01-01 12:00:00.0 +00");
        assert_eq!(event_times(&replay), [0, 1].map(Duration::from_secs));
    }

    #[test]
    fn ignores_the_date_of_an_active_nmea_sentence_with_a_not_valid_mode() {
        let input = b"$GPRMC,120000,A,,,,,,,060180,,,N\r\n\
                      $GPRMC,120001,A,5049.40,N,00611.20,E,46.0,271.0,010126,,,A\r\n";
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), ANY_DATE));

        assert_eq!(replay.start().to_string(), "2026-01-01 12:00:00.0 +00");
        assert_eq!(event_times(&replay), [0, 1].map(Duration::from_secs));
    }

    #[test]
    fn keeps_bytes_before_the_first_nmea_time_in_the_first_event() {
        let input = b"$PGRMZ,1000,f,3\r\n\
                      $GPRMC,120000,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n";
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), ANY_DATE));

        assert_eq!(event_times(&replay), [Duration::ZERO]);
        assert_eq!(payload_text(&replay.events()[0]).as_bytes(), input);
    }

    #[test]
    fn clamps_a_small_nmea_timestamp_regression() {
        let input = b"$GPRMC,120001.000,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n\
                      $GPRMC,120000.000,A,5049.40,N,00611.20,E,46.0,271.0,010126,,,A\r\n\
                      $GPRMC,120002.000,A,5049.42,N,00611.24,E,47.0,272.0,010126,,,A\r\n";
        let replay = assert_ok!(Replay::from_nmea(input.to_vec(), ANY_DATE));

        assert_eq!(
            event_times(&replay),
            [Duration::ZERO, Duration::from_secs(1)]
        );
        assert_eq!(replay.warnings(), ["NMEA replay timestamps moved backward"]);
    }

    #[test]
    fn rejects_a_file_without_a_timestamp() {
        let error = Replay::from_nmea(b"$PGRMZ,1000,f,3\r\n".to_vec(), ANY_DATE);
        assert_matches!(error, Err(ReplayError::MissingTimestamp));
    }

    fn event_times(replay: &Replay) -> Vec<Duration> {
        replay.events().iter().map(ReplayEvent::at).collect()
    }

    fn payload_text(event: &ReplayEvent) -> &str {
        assert_ok!(str::from_utf8(event.payload()))
    }

    fn messages(mut input: &[u8]) -> impl Iterator<Item = Message> {
        std::iter::from_fn(move || match parse(&mut input) {
            Step::Frame(message) => Some(message),
            Step::Incomplete => None,
            step => panic!("expected NMEA frame, got {step:?}"),
        })
    }

    fn assert_payload_parses(event: &ReplayEvent) {
        messages(event.payload()).for_each(drop);
    }

    fn first_rmc(event: &ReplayEvent) -> Rmc {
        rmc_messages(event)
            .into_iter()
            .next()
            .expect("expected RMC frame")
    }

    fn rmc_messages(event: &ReplayEvent) -> Vec<Rmc> {
        messages(event.payload())
            .filter_map(|message| match message {
                Message::Rmc(value) => Some(value),
                _ => None,
            })
            .collect()
    }

    /// The ground speed and the track of each RMC sentence, one per line.
    ///
    /// The values are rounded, because the last digits of derived values differ
    /// between platforms.
    fn velocities<'a>(events: impl IntoIterator<Item = &'a ReplayEvent>) -> String {
        let rmcs = events.into_iter().flat_map(rmc_messages);
        let lines = rmcs.map(|rmc| {
            let speed = rmc.speed_over_ground.map_or("-".to_owned(), |speed| {
                format!("{:.1} m/s", speed.as_meters_per_second())
            });
            let track = rmc.course_over_ground.map_or("-".to_owned(), |track| {
                format!("{:.1}°", track.as_degrees())
            });
            format!("{speed} {track}")
        });
        lines.collect::<Vec<_>>().join("\n")
    }

    fn first_gga(event: &ReplayEvent) -> Gga {
        messages(event.payload())
            .find_map(|message| match message {
                Message::Gga(value) => Some(value),
                _ => None,
            })
            .expect("expected GGA frame")
    }

    fn first_lxwp0(event: &ReplayEvent) -> Lxwp0 {
        lxwp0_messages(event)
            .into_iter()
            .next()
            .expect("expected LXWP0 frame")
    }

    fn first_lxwp1(event: &ReplayEvent) -> Lxwp1 {
        let mut input = event.payload().as_ref();
        match parse(&mut input) {
            Step::Frame(Message::Lxwp1(lxwp1)) => lxwp1,
            step => panic!("expected LXWP1 frame, got {step:?}"),
        }
    }

    fn lxwp0_messages(event: &ReplayEvent) -> Vec<Lxwp0> {
        messages(event.payload())
            .filter_map(|message| match message {
                Message::Lxwp0(value) => Some(value),
                _ => None,
            })
            .collect()
    }

    fn engine_noise_level(event: &ReplayEvent) -> Option<u16> {
        messages(event.payload()).find_map(|message| match message {
            Message::Pcaid(value) => value.engine_noise_level,
            _ => None,
        })
    }

    fn first_plxvs(event: &ReplayEvent) -> Plxvs {
        messages(event.payload())
            .find_map(|message| match message {
                Message::Plxvs(value) => Some(value),
                _ => None,
            })
            .expect("expected PLXVS frame")
    }
}
