//! The name and the text of an IGC file.

use super::satellites::SatelliteIds;
use super::signature::IgcKeyId;
use crate::ownship::{Selected, SourceId};
use crate::{Aircraft, Locale, NavigationTarget, Pilot, Task, TaskPoint, UtcInstant};
use igcfile::{
    ARecord, AltitudeDatum, BRecord, CRecord, ERecord, ExtensionRecord, Extensions, FRecord,
    FlightDate, HRecord, HSource, HValue, LRecord, Line, Record, TaskDeclaration, Text, Tlc,
    Writer, split_latitude, split_longitude,
};
use std::sync::Arc;
use time::{Date, Month, OffsetDateTime, UtcDateTime};
use updraft_geo::LatLon;
use updraft_units::{EllipsoidAltitude, Length, PressureAltitude};

pub(super) const MANUFACTURER: Tlc = Tlc::new(*b"XUP");
const SATELLITES_IN_USE: Tlc = Tlc::new(*b"SIU");
pub(super) const BLIND_FLYING: Tlc = Tlc::new(*b"BFI");

/// The highest flight number that the header can contain.
const MAX_FLIGHT_NUMBER: u8 = 99;

/// The highest number of turnpoints that a declaration can contain.
const MAX_TURNPOINTS: usize = 99;

/// The highest number of characters of a name or another text in a line.
///
/// Some programs read a line of more than 999 bytes as two lines, and a signed file with such a line is
/// not valid. A character has at most 4 bytes.
const MAX_TEXT_LENGTH: usize = 100;

/// The latitudes in degrees that a `B` record can contain.
const LATITUDES: std::ops::RangeInclusive<f64> = -90. ..=90.;

/// The longitudes in degrees that a `B` record can contain.
const LONGITUDES: std::ops::RangeInclusive<f64> = -180. ..=180.;

/// The altitudes in meters that a `B` record can contain.
const ALTITUDES: std::ops::RangeInclusive<f64> = -9_999. ..=32_767.;

/// Converts a radius with a probability of 68 % to one with 95 %, for an error that is the same in
/// all directions.
const ACCURACY_FACTOR: f64 = 1.62;

/// The highest accuracy in meters that a `B` record can contain.
const MAX_ACCURACY: f64 = 999.;

/// The years that the two digits of a date can show.
const YEARS: std::ops::RangeInclusive<i32> = 1993..=2092;

/// Identifies one installation of Updraft in the names and headers of its IGC files.
///
/// It has 6 capital letters or digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgcSerialId(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the serial ID does not have 6 capital letters or digits")]
pub struct InvalidIgcSerialId;

impl IgcSerialId {
    /// Creates an ID from random bits. The core cannot create them itself.
    pub fn from_random(mut bits: u64) -> Self {
        const CHARACTERS: &[u8; 36] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let characters = (0..6).map(|_| {
            let index = bits % 36;
            bits /= 36;
            char::from(CHARACTERS[index as usize])
        });
        Self(characters.collect())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether a file name is the name of an IGC file with this serial ID.
    pub fn is_log_name(&self, name: &str) -> bool {
        self.date_and_flight_number(name).is_some()
    }

    /// Returns the date and the flight number in the name of an IGC file with this serial ID.
    fn date_and_flight_number<'a>(&self, name: &'a str) -> Option<(&'a str, u8)> {
        let (date, serial_id, number) = split_name(name)?;
        (serial_id == self.as_str()).then_some((date, number))
    }
}

/// Returns the start of the UTC date in the name of an IGC file of the app, or `None` for any other
/// name.
///
/// The file can have another serial ID, because the app replaces an unusable one.
pub fn igc_log_date(name: &str) -> Option<UtcInstant> {
    let (date, serial_id, _) = split_name(name)?;
    IgcSerialId::try_from(serial_id.to_owned()).ok()?;
    let mut parts = date.split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    let month = Month::try_from(month.parse::<u8>().ok()?).ok()?;
    let date = Date::from_calendar_date(year.parse().ok()?, month, day.parse().ok()?).ok()?;
    let midnight = date.midnight().assume_utc();
    Some(UtcInstant::from_offset_date_time(midnight))
}

/// Returns the date, the serial ID, and the flight number in the name of an IGC file.
fn split_name(name: &str) -> Option<(&str, &str, u8)> {
    let (stem, extension) = name.split_once('.')?;
    let (date, rest) = stem.split_at_checked("2026-12-22".len())?;
    let (serial_id, number) = rest.strip_prefix("-XUP-")?.split_once('-')?;
    let is_igc = extension.eq_ignore_ascii_case("igc");
    is_igc.then_some((date, serial_id, number.parse().ok()?))
}

impl TryFrom<String> for IgcSerialId {
    type Error = InvalidIgcSerialId;

    /// Creates an ID from a stored text.
    ///
    /// # Errors
    ///
    /// Returns an error when the text does not have exactly 6 capital letters or digits.
    fn try_from(id: String) -> Result<Self, InvalidIgcSerialId> {
        let is_valid = |byte: u8| byte.is_ascii_uppercase() || byte.is_ascii_digit();
        if id.len() != 6 || !id.bytes().all(is_valid) {
            return Err(InvalidIgcSerialId);
        }
        Ok(Self(id))
    }
}

/// The values of the app that the header of each IGC file contains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgcRecorder {
    pub serial_id: IgcSerialId,
    /// The version and the commit of the app.
    pub app_version: String,
    pub source: IgcSource,
}

/// The source of the fixes in an IGC file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IgcSource {
    /// The sources that navigation selects.
    Navigation,
    /// The GNSS receiver of the phone.
    InternalGnss {
        /// The manufacturer and the model of the phone.
        phone: String,
        /// The name of the receiver, or an empty text when it is not known.
        receiver: String,
        /// The manufacturer and the name of the barometer, separated by a comma. `None` when the phone
        /// has no barometer.
        barometer: Option<String>,
    },
}

/// The pilot and the aircraft for the header of an IGC file. A missing value is empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeaderNames {
    pilot: String,
    aircraft_type: String,
    registration: String,
    /// `None` omits the line, because only this one is optional.
    competition_id: Option<String>,
}

impl HeaderNames {
    /// Returns the names of the pilot and the aircraft.
    ///
    /// Only the example aircraft has no registration. It is not a real aircraft, so its type is
    /// missing too. A competition ID comes from the pilot, so it stays.
    pub fn new(pilot: &Pilot, aircraft: Option<&Aircraft>) -> Self {
        let registration = aircraft.and_then(|aircraft| aircraft.registration.clone());
        let aircraft_type = aircraft.filter(|_| registration.is_some());
        let aircraft_type = aircraft_type.and_then(Aircraft::type_name);
        Self {
            pilot: pilot.name.clone().unwrap_or_default(),
            aircraft_type: aircraft_type.unwrap_or_default().to_owned(),
            registration: registration.unwrap_or_default(),
            competition_id: aircraft.and_then(|aircraft| aircraft.competition_id.clone()),
        }
    }
}

/// The start of a new IGC file, without its flight number.
///
/// The flight number depends on the other files at the moment when the shell creates this one,
/// because a second app instance can write files into the same folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgcLogStart {
    recorder: IgcRecorder,
    names: HeaderNames,
    takeoff: UtcInstant,
    /// The UTC date of the first fix.
    date: Date,
    /// The lines after the header.
    records: String,
}

/// The name and the first lines of an IGC file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgcLogFile {
    pub name: String,
    pub text: String,
}

impl IgcLogStart {
    /// Creates the start of a file that begins with `first`.
    pub(super) fn new(
        recorder: IgcRecorder,
        names: HeaderNames,
        takeoff: Option<UtcInstant>,
        first: &LogFix,
        records: String,
    ) -> Self {
        Self {
            recorder,
            names,
            takeoff: takeoff.unwrap_or(first.utc),
            date: date_time(first.utc).date(),
            records,
        }
    }

    /// Returns the takeoff, or the first fix when the app did not see the takeoff.
    pub fn takeoff(&self) -> UtcInstant {
        self.takeoff
    }

    /// Returns the file with the next flight number of the day.
    ///
    /// `existing` has the names of all files in the folder. `key` signs the file after its end. Returns
    /// `None` when the day already has the flight number 99.
    pub fn file<'a>(
        &self,
        existing: impl IntoIterator<Item = &'a str>,
        key: Option<&IgcKeyId>,
    ) -> Option<IgcLogFile> {
        let serial_id = &self.recorder.serial_id;
        let today = self.date.to_string();
        let logs = existing.into_iter();
        let logs = logs.filter_map(|name| serial_id.date_and_flight_number(name));
        let logs_of_today = logs.filter(|(date, _)| *date == today);
        let highest = logs_of_today.map(|(_, number)| number).max();
        let next = highest.unwrap_or(0).checked_add(1);
        let flight_number = next.filter(|number| *number <= MAX_FLIGHT_NUMBER)?;

        let flight_date = FlightDate {
            date: self.date.try_into().expect("a fix has a year from 1993"),
            flight_number: Some(flight_number),
        };
        let mut records = vec![Record::A(ARecord {
            manufacturer: MANUFACTURER,
            serial: text(serial_id.as_str()),
            flight_number: None,
            extra_data: None,
        })];
        let header = header(flight_date, &self.names, &self.recorder);
        records.extend(header.map(Record::H));
        records.push(Record::I(extension_layout()));
        let key_line = key.map(IgcKeyId::line).unwrap_or_default();
        Some(IgcLogFile {
            name: format!("{today}-XUP-{}-{flight_number:02}.igc", serial_id.as_str()),
            text: write(&records) + &key_line + &self.records,
        })
    }
}

/// Returns the header in the order of the IGC specification.
///
/// A mandatory line without a value stays, with an empty value.
fn header(
    flight_date: FlightDate,
    names: &HeaderNames,
    recorder: &IgcRecorder,
) -> impl Iterator<Item = HRecord> {
    let version = HValue::other(Tlc::new(*b"FSP"), text("3.0"));
    let firmware = HValue::FirmwareVersion(text(&recorder.app_version));
    let (phone, receiver, barometer) = match &recorder.source {
        IgcSource::Navigation => ("", "", Some("")),
        IgcSource::InternalGnss {
            phone,
            receiver,
            barometer,
        } => (phone.as_str(), receiver.as_str(), barometer.as_deref()),
    };
    // `NIL` means that no record has a pressure altitude.
    let pressure_datum = barometer.map_or("NIL", |_| "ISA");
    let pressure_datum = HValue::PressureAltitudeDatum(text(pressure_datum));
    let barometer = HValue::PressureSensor(text(barometer.unwrap_or_default()));
    let security = HValue::RecorderSecurity(text(" NOT SIGNED"));
    let lines = [
        ("SPECIFICATION VERSION", version),
        ("DATE", HValue::FlightDate(flight_date)),
        ("PILOT", HValue::Pilot(text(&names.pilot))),
        ("CREW2", HValue::SecondCrewMember(text(""))),
        ("GLIDERTYPE", HValue::GliderType(text(&names.aircraft_type))),
        ("GLIDERID", HValue::GliderId(text(&names.registration))),
        ("GPSDATUM", HValue::GeodeticDatum(text("WGS84"))),
        ("FIRMWAREVERSION", firmware),
        ("HARDWAREVERSION", HValue::HardwareVersion(text(phone))),
        ("FRTYPE", HValue::RecorderType(text("XUP,Updraft"))),
        ("RECEIVER", HValue::GnssReceiver(text(receiver))),
        ("PRESSALTSENSOR", barometer),
        ("SECURITY SUSPECT", security),
        ("ALTGPS", HValue::AltitudeDatum(AltitudeDatum::Ellipsoid)),
        ("ALTPRESSURE", pressure_datum),
    ];
    let competition_id = names.competition_id.as_deref();
    let competition_id = competition_id.map(|id| HValue::CompetitionId(text(id)));
    let lines = lines.into_iter();
    let lines = lines.chain(competition_id.map(|id| ("COMPETITIONID", id)));
    let source = HSource::FlightRecorder;
    lines.map(move |(name, value)| HRecord::new(source, Some(text(name)), value))
}

/// Returns the lines that declare a task, or no text when it has fewer than two points.
///
/// Without a time that the record can contain, the declaration has the time of the first fix. The names
/// of the free points are in the language of `locale`.
///
/// The names have no `START`, `TURN`, or `FINISH` before them. The IGC specification shows these
/// words, but flight recorders do not write them, and other programs would show them as a part of the
/// name.
pub(super) fn declaration(task: &Task, first_fix: UtcInstant, locale: Locale) -> String {
    let points = declared_points(&task.points, locale);
    let [start, turnpoints @ .., finish] = &points[..] else {
        return String::new();
    };
    let turnpoints = &turnpoints[..turnpoints.len().min(MAX_TURNPOINTS)];
    let declared_at = task.declared_at.and_then(record_date_time);
    let declared_at = declared_at.unwrap_or_else(|| date_time(first_fix));
    let declaration = TaskDeclaration {
        date: declared_at.date().try_into().expect("the year fits"),
        time: declared_at.time().into(),
        flight_date: None,
        task_number: 1,
        turnpoints: turnpoints.len() as i8,
        text: text(""),
    };
    // The app does not know these points, and the IGC specification permits zeros.
    let [takeoff, landing] = ["TAKEOFF", "LANDING"].map(|name| igcfile::TaskPoint {
        latitude: 0.,
        longitude: 0.,
        name: text(name),
    });
    let points = [&takeoff, start].into_iter().chain(turnpoints);
    let points = points.chain([finish, &landing]).cloned();
    let mut records = vec![Record::C(CRecord::Declaration(declaration))];
    records.extend(points.map(CRecord::Point).map(Record::C));
    write(&records)
}

/// Returns the points for the declaration.
///
/// A free point has no name, so it gets a text with a number that counts from 1 in the order of the
/// task. Free points at the same place have the same number, such as the start and the finish of a
/// closed task.
fn declared_points(points: &[TaskPoint], locale: Locale) -> Vec<igcfile::TaskPoint> {
    let free_point = match locale {
        Locale::En => "Free point",
        Locale::De => "Freier Punkt",
    };
    let mut free_places: Vec<&NavigationTarget> = Vec::new();
    let points = points.iter().filter_map(|TaskPoint { target, .. }| {
        let position = target.position()?;
        let name = if let NavigationTarget::Waypoint { name, .. } = target {
            text(name)
        } else {
            let known = free_places.iter().position(|place| place.matches(target));
            let index = known.unwrap_or(free_places.len());
            if known.is_none() {
                free_places.push(target);
            }
            text(&format!("{free_point} {}", index + 1))
        };
        Some(igcfile::TaskPoint {
            latitude: position.latitude_degrees,
            longitude: position.longitude_degrees,
            name,
        })
    });
    points.collect()
}

/// Cuts the text to [`MAX_TEXT_LENGTH`].
///
/// This also replaces the characters that end a line in some programs, because the rest of the text can
/// then be a false record.
fn text(text: &str) -> Text {
    let ends_line = |it: char| it.is_control() || matches!(it, '\u{2028}' | '\u{2029}');
    let characters = text.chars().take(MAX_TEXT_LENGTH);
    let characters = characters.map(|it| if ends_line(it) { ' ' } else { it });
    let text: String = characters.collect();
    Text::from_bytes(text).expect("the text has no control characters")
}

/// Returns the extensions that each `B` record contains, with their widths.
pub(super) fn extension_layout() -> Arc<ExtensionRecord> {
    let extensions = [
        (Tlc::FXA, 3),
        (SATELLITES_IN_USE, 2),
        (Tlc::ENL, 3),
        (Tlc::TDS, 3),
    ];
    let layout = ExtensionRecord::contiguous(extensions);
    Arc::new(layout.expect("the extensions fit into one line"))
}

/// A fix with the values that its `B` record contains.
///
/// While GNSS is lost, the file also has records that are not fixes. They repeat the last known
/// position, and [`Self::is_gnss_lost()`] is true for them.
///
/// The position and the altitudes are rounded like in the record, so the takeoff and landing
/// detection uses the same data as a reader of the file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogFix {
    pub utc: UtcInstant,
    pub position: LatLon,
    /// The height above the WGS84 ellipsoid in meters, or `None` for a fix without a usable
    /// altitude.
    pub gnss_altitude: Option<i16>,
    /// The pressure altitude in meters, or `None` for a fix without a usable one.
    pub pressure_altitude: Option<i16>,
    /// The source of the pressure altitude. It is `None` for a fix from a file, because a file does
    /// not contain the source.
    pub pressure_altitude_source: Option<SourceId>,
    /// The radius in meters around the position that contains the true position with a probability of
    /// 95 %.
    pub accuracy: Option<u16>,
    /// The engine noise level from 0 to 999.
    pub engine_noise_level: Option<u16>,
    /// The number of satellites in use. Without a GNSS altitude, 0 shows that GNSS is lost.
    pub satellites: Option<u8>,
    /// The satellites for an `F` record. It is empty for a fix of an external device and for a fix from
    /// a file.
    pub satellite_ids: SatelliteIds,
}

impl LogFix {
    /// Returns `None` when the header cannot contain the date, or when the position is not on Earth.
    ///
    /// An altitude that does not fit into the record counts as
    /// missing. Without an altitude, a count of 0 satellites also counts as missing, because the
    /// record is otherwise the same as during a loss of GNSS.
    pub fn new(
        utc: UtcInstant,
        position: LatLon,
        altitude: Option<EllipsoidAltitude>,
        pressure_altitude: Option<Selected<PressureAltitude>>,
        satellites: Option<u8>,
    ) -> Option<Self> {
        record_date_time(utc)?;
        let (latitude, longitude) = (position.latitude(), position.longitude());
        let (latitude, longitude) = (latitude.as_degrees(), longitude.as_degrees());
        if !LATITUDES.contains(&latitude) || !LONGITUDES.contains(&longitude) {
            return None;
        }
        let gnss_altitude = altitude.and_then(|it| record_altitude(it.into_inner()));
        let (latitude, []) = split_latitude(latitude);
        let (longitude, []) = split_longitude(longitude);
        let fix = Self {
            utc,
            position: LatLon::from_degrees(latitude, longitude),
            gnss_altitude,
            pressure_altitude: None,
            pressure_altitude_source: None,
            accuracy: None,
            engine_noise_level: None,
            satellites: satellites.filter(|it| gnss_altitude.is_some() || *it > 0),
            satellite_ids: SatelliteIds::default(),
        };
        Some(fix.with_pressure_altitude(pressure_altitude))
    }

    /// Replaces the pressure altitude. A value that does not fit into the record counts as missing.
    pub fn with_pressure_altitude(self, altitude: Option<Selected<PressureAltitude>>) -> Self {
        Self {
            pressure_altitude: altitude.and_then(|it| record_altitude(it.value.into_inner())),
            pressure_altitude_source: altitude.map(|it| it.source),
            ..self
        }
    }

    /// Adds the radius around the position that contains the true position with a probability of 68 %.
    ///
    /// A radius that is not above 0 or not finite counts as missing.
    pub fn with_accuracy(self, radius: Length) -> Self {
        let radius = radius.as_meters();
        let is_known = radius.is_finite() && radius > 0.;
        let accuracy = (radius * ACCURACY_FACTOR).ceil().min(MAX_ACCURACY);
        Self {
            accuracy: is_known.then_some(accuracy as u16),
            ..self
        }
    }

    /// Returns the record for a later time while GNSS is lost, with the position of this fix.
    ///
    /// Returns `None` when the pressure altitude does not fit into the record.
    pub fn gnss_lost(
        &self,
        utc: UtcInstant,
        pressure_altitude: Selected<PressureAltitude>,
    ) -> Option<Self> {
        let pressure = record_altitude(pressure_altitude.value.into_inner())?;
        Some(Self {
            utc,
            position: self.position,
            gnss_altitude: None,
            pressure_altitude: Some(pressure),
            pressure_altitude_source: Some(pressure_altitude.source),
            accuracy: None,
            engine_noise_level: None,
            satellites: Some(0),
            satellite_ids: SatelliteIds::default(),
        })
    }

    /// Returns the fix of a `B` record with the extensions of [`Self::line()`], or `None` for any
    /// other line.
    ///
    /// A real pressure altitude of 0 m counts as missing, because the record does not show the
    /// difference.
    pub fn from_line(line: &Line) -> Option<Self> {
        let Record::B(record) = &line.record else {
            return None;
        };
        if *record.extensions.layout() != extension_layout() {
            return None;
        }
        let extension = |code| str::from_utf8(record.extensions.get_bytes(code)?).ok();
        let accuracy = extension(Tlc::FXA)?.parse().ok();
        let satellites = extension(SATELLITES_IN_USE)?.parse().ok();
        let engine_noise_level = extension(Tlc::ENL)?.parse().ok();
        let altitude = |meters: f32| record_altitude(Length::from_meters(meters.into()));
        Some(Self {
            utc: line_utc(line)?,
            position: LatLon::from_degrees(record.latitude, record.longitude),
            gnss_altitude: altitude(record.gnss_altitude).filter(|_| record.valid),
            pressure_altitude: altitude(record.pressure_altitude).filter(|it| *it != 0),
            pressure_altitude_source: None,
            accuracy,
            engine_noise_level,
            satellites,
            satellite_ids: SatelliteIds::default(),
        })
    }

    /// Whether the record has the validity `A`, which needs an altitude.
    pub fn is_valid(&self) -> bool {
        self.gnss_altitude.is_some()
    }

    /// Whether this is not a fix, but the record for a second while GNSS is lost.
    pub fn is_gnss_lost(&self) -> bool {
        !self.is_valid() && self.satellites == Some(0)
    }

    /// Returns the seconds since the Unix epoch. The file has one record for each of them.
    pub fn utc_second(&self) -> i64 {
        unix_seconds(self.utc)
    }

    /// Returns the `B` record.
    pub fn line(&self) -> String {
        let accuracy = self.accuracy.map(|it| format!("{it:03}"));
        let accuracy = accuracy.as_deref().unwrap_or("???");
        let satellites = self.satellites.map(|it| format!("{:02}", it.min(99)));
        let satellites = satellites.as_deref().unwrap_or("??");
        let engine_noise = self.engine_noise_level.map(|it| it.min(999));
        let engine_noise = engine_noise.map(|it| format!("{it:03}"));
        let engine_noise = engine_noise.as_deref().unwrap_or("???");
        let milliseconds = self.utc.unix_milliseconds().rem_euclid(1_000);
        let extensions = format!("{accuracy}{satellites}{engine_noise}{milliseconds:03}");
        let extensions = Extensions::new(extension_layout(), extensions);
        self::line(Record::B(BRecord {
            time: whole_second(self.utc),
            latitude: self.position.latitude().as_degrees(),
            longitude: self.position.longitude().as_degrees(),
            valid: self.is_valid(),
            pressure_altitude: self.pressure_altitude.unwrap_or(0).into(),
            gnss_altitude: self.gnss_altitude.unwrap_or(0).into(),
            extensions: extensions.expect("the values have the width of the layout"),
        }))
    }

    /// Returns the `F` record with the satellite IDs.
    pub fn satellites_line(&self) -> String {
        let ids = self.satellite_ids.iter().map(|id| format!("{id:02}"));
        line(Record::F(FRecord {
            time: whole_second(self.utc),
            satellites: ids.collect::<String>().into(),
        }))
    }

    /// Returns the event for the first valid fix. The app does not know the state of the blind
    /// flying instruments.
    pub fn blind_flying_line(&self) -> String {
        line(Record::E(ERecord {
            time: whole_second(self.utc),
            code: BLIND_FLYING,
            text: text("UN"),
        }))
    }
}

/// Returns the UTC of a record with a time, or `None` when the date is not known.
pub(super) fn line_utc(line: &Line) -> Option<UtcInstant> {
    let utc = UtcDateTime::try_from(line.timestamp?).ok()?;
    Some(UtcInstant::from_offset_date_time(utc.into()))
}

/// Returns the altitude in full meters, or `None` when it does not fit into a `B` record.
fn record_altitude(altitude: Length) -> Option<i16> {
    let meters = altitude.as_meters().round();
    ALTITUDES.contains(&meters).then_some(meters as i16)
}

/// Returns a comment of the logger.
pub fn comment(comment: &str) -> String {
    line(Record::L(LRecord {
        source: Some(MANUFACTURER),
        text: text(comment),
    }))
}

/// Formats a UTC as `HHMMSS`.
pub fn time_of_day(utc: UtcInstant) -> String {
    let (hour, minute, second) = date_time(utc).to_hms();
    format!("{hour:02}{minute:02}{second:02}")
}

/// Returns the line of one record after the header.
///
/// [`Writer`] accepts a `B` record only after its `I` record and gives no access to its output, so
/// each line needs a new writer.
fn line(record: Record) -> String {
    let layout = Record::I(extension_layout());
    let layout_length = write(std::slice::from_ref(&layout)).len();
    write(&[layout, record]).split_off(layout_length)
}

fn write(records: &[Record]) -> String {
    let mut writer = Writer::new(Vec::new());
    for record in records {
        let result = writer.write(record);
        result.expect("the values fit into the record");
    }
    String::from_utf8(writer.into_inner()).expect("the records are UTF-8")
}

fn whole_second(utc: UtcInstant) -> igcfile::Time {
    date_time(utc).time().into()
}

/// Returns the date and the time of a fix without the fraction of the second.
fn date_time(utc: UtcInstant) -> OffsetDateTime {
    record_date_time(utc).expect("a fix has a year from 1993 to 2092")
}

/// Returns the date and the time without the fraction of the second, or `None` when a record cannot
/// contain the date.
fn record_date_time(utc: UtcInstant) -> Option<OffsetDateTime> {
    let date_time = OffsetDateTime::from_unix_timestamp(unix_seconds(utc)).ok()?;
    YEARS.contains(&date_time.year()).then_some(date_time)
}

pub(super) fn unix_seconds(utc: UtcInstant) -> i64 {
    utc.unix_milliseconds().div_euclid(1_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err_eq, assert_none, assert_ok, assert_some, assert_some_eq};

    /// 2026-01-01T12:00:00.250Z
    const UTC: UtcInstant = UtcInstant::from_unix_milliseconds(1_767_268_800_250);

    fn fix(latitude: f64, longitude: f64, altitude: f64) -> LogFix {
        let position = LatLon::from_degrees(latitude, longitude);
        let altitude = EllipsoidAltitude::new(Length::from_meters(altitude));
        assert_some!(LogFix::new(UTC, position, Some(altitude), None, Some(8)))
    }

    fn start(app_version: &str) -> IgcLogStart {
        let recorder = IgcRecorder {
            serial_id: assert_ok!(IgcSerialId::try_from("K7M2QX".to_owned())),
            app_version: app_version.to_owned(),
            source: IgcSource::Navigation,
        };
        let names = HeaderNames::default();
        IgcLogStart::new(recorder, names, None, &fix(50., 6., 200.), String::new())
    }

    #[test]
    fn flight_number_follows_the_highest_one_of_the_day() {
        let name = |existing: &[&str]| {
            let file = start("1.2.3").file(existing.iter().copied(), None);
            file.map(|file| file.name)
        };
        let expected = |number: u8| format!("2026-01-01-XUP-K7M2QX-{number:02}.igc");

        assert_some_eq!(name(&[]), expected(1));
        let existing = [
            "2026-01-01-XUP-K7M2QX-03.igc",
            "2026-01-01-XUP-K7M2QX-04.IGC",
            "2026-01-01-XUP-K7M2QX-01.igc",
            "2026-01-01-XUP-K7M2QX-07.txt",
            "2026-01-01-XUP-K7M2QX-copy.igc",
            "2026-01-01-XUP-ABCDEF-08.igc",
            "2026-01-02-XUP-K7M2QX-09.igc",
            "serial-id",
        ];
        assert_some_eq!(name(&existing), expected(5));
        assert_some_eq!(name(&["2026-01-01-XUP-K7M2QX-98.igc"]), expected(99));
        assert_none!(name(&["2026-01-01-XUP-K7M2QX-99.igc"]));
    }

    #[test]
    fn log_name_has_the_serial_id_and_a_flight_number() {
        let id = assert_ok!(IgcSerialId::try_from("K7M2QX".to_owned()));
        for (name, expected) in [
            ("2026-01-01-XUP-K7M2QX-03.igc", true),
            ("2026-01-01-XUP-K7M2QX-04.IGC", true),
            ("2026-01-01-XUP-K7M2QX-01 copy.igc", false),
            ("copy of 2026-01-01-XUP-K7M2QX-01.igc", false),
            ("2026-01-01-XUP-K7M2QX-01.txt", false),
            ("2026-01-01-XUP-ABCDEF-01.igc", false),
            ("serial-id", false),
            ("ü", false),
        ] {
            assert_eq!(id.is_log_name(name), expected, "{name}");
        }
    }

    #[test]
    fn date_comes_from_the_name_of_a_file_with_any_serial_id() {
        let date = UtcInstant::from_unix_milliseconds(1_767_225_600_000);
        for (name, expected) in [
            ("2026-01-01-XUP-K7M2QX-01.igc", Some(date)),
            ("2026-01-01-XUP-ABCDEF-99.IGC", Some(date)),
            ("2026-02-30-XUP-K7M2QX-01.igc", None),
            ("2026/01/01-XUP-K7M2QX-01.igc", None),
            ("2026-01-01-XUP-ABC/EF-01.igc", None),
            ("2026-01-01-XUP-ABC\\EF-01.igc", None),
            ("2026-01-01-XUP-k7m2qx-01.igc", None),
            ("2026-01-01-XUP-K7M2QX-01 copy.igc", None),
            ("2026-01-01-XCS-K7M2QX-01.igc", None),
            ("serial-id", None),
        ] {
            assert_eq!(igc_log_date(name), expected, "{name}");
        }
    }

    /// Returns a task with `count` points on the equator, which have the names 0, 1, and so on.
    fn task(count: u32) -> Task {
        let point = |id: u32| {
            let target = NavigationTarget::Waypoint {
                name: id.to_string(),
                latitude_degrees: 0.,
                longitude_degrees: f64::from(id),
                elevation_meters: Some(0.),
            };
            TaskPoint::new(id, target)
        };
        Task {
            points: (0..count).map(point).collect(),
            next_id: count,
            declared_at: Some(UTC),
            ..Default::default()
        }
    }

    #[test]
    fn declaration_needs_two_points() {
        assert_eq!(declaration(&task(0), UTC, Locale::En), "");
        assert_eq!(declaration(&task(1), UTC, Locale::En), "");
        insta::assert_snapshot!(declaration(&task(2), UTC, Locale::En), @"
        C010126120000000000000100
        C0000000N00000000ETAKEOFF
        C0000000N00000000E0
        C0000000N00100000E1
        C0000000N00000000ELANDING
        ");
    }

    #[test]
    fn declaration_has_the_first_99_turnpoints_and_the_finish() {
        for points in [101, 102, 150] {
            let text = declaration(&task(points), UTC, Locale::En);
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(lines.len(), 1 + 101 + 2);
            assert!(lines[0].ends_with("000000000199"));
            let names = [lines[2], lines[101], lines[102]].map(|line| &line[18..]);
            assert_eq!(names, ["0", "99", &(points - 1).to_string()]);
        }
    }

    #[test]
    fn declaration_without_a_usable_time_has_the_time_of_the_first_fix() {
        let day = |year, ordinal| {
            let date = assert_ok!(Date::from_ordinal_date(year, ordinal));
            UtcInstant::from_offset_date_time(date.midnight().assume_utc())
        };
        let first_fix = "C010126120000";
        for (declared_at, expected) in [
            (None, first_fix),
            (Some(UtcInstant::UNIX_EPOCH), first_fix),
            (Some(day(1992, 366)), first_fix),
            (Some(day(1993, 1)), "C010193000000"),
            (Some(day(2092, 366)), "C311292000000"),
            (Some(day(2093, 1)), first_fix),
            (
                Some(UtcInstant::from_unix_milliseconds(i64::MAX)),
                first_fix,
            ),
        ] {
            let text = declaration(
                &Task {
                    declared_at,
                    ..task(2)
                },
                UTC,
                Locale::En,
            );
            assert_eq!(&text[..13], expected, "{declared_at:?}");
        }
    }

    #[test]
    fn name_of_a_task_point_cannot_add_a_line() {
        let mut task = task(2);
        let NavigationTarget::Waypoint { name, .. } = &mut task.points[0].target else {
            panic!("the point should be a waypoint");
        };
        *name = "1\r\nB2\u{2028}3".to_owned();

        let text = declaration(&task, UTC, Locale::En);
        assert_some_eq!(text.lines().nth(2), "C0000000N00000000E1  B2 3");
        assert_eq!(text.lines().count(), 5);
    }

    #[test]
    fn free_points_have_a_number_for_each_place() {
        let mut task = task(5);
        for (index, latitude_degrees) in [(0, 50.), (1, 51.), (2, -52.5), (4, 50.)] {
            task.points[index].target = NavigationTarget::MapPosition {
                latitude_degrees,
                longitude_degrees: 6.,
            };
        }

        insta::assert_snapshot!(declaration(&task, UTC, Locale::En), @"
        C010126120000000000000103
        C0000000N00000000ETAKEOFF
        C5000000N00600000EFree point 1
        C5100000N00600000EFree point 2
        C5230000S00600000EFree point 3
        C0000000N00300000E3
        C5000000N00600000EFree point 1
        C0000000N00000000ELANDING
        ");
        let german = declaration(&task, UTC, Locale::De);
        assert_some_eq!(german.lines().nth(3), "C5100000N00600000EFreier Punkt 2");
    }

    #[test]
    fn header_shows_the_internal_sensors() {
        let text = |barometer: Option<&str>| {
            let mut start = start("1.2.3");
            start.recorder.source = IgcSource::InternalGnss {
                phone: "samsung SM-S911B".to_owned(),
                receiver: "Qualcomm GNSS GEN9".to_owned(),
                barometer: barometer.map(str::to_owned),
            };
            assert_some!(start.file([], None))
                .text
                .replace("\r\n", "\n")
        };

        insta::assert_snapshot!(text(None), @"
        AXUPK7M2QX
        HFFSPSPECIFICATION VERSION:3.0
        HFDTEDATE:010126,01
        HFPLTPILOT:
        HFCM2CREW2:
        HFGTYGLIDERTYPE:
        HFGIDGLIDERID:
        HFDTMGPSDATUM:WGS84
        HFRFWFIRMWAREVERSION:1.2.3
        HFRHWHARDWAREVERSION:samsung SM-S911B
        HFFTYFRTYPE:XUP,Updraft
        HFGPSRECEIVER:Qualcomm GNSS GEN9
        HFPRSPRESSALTSENSOR:
        HFFRSSECURITY SUSPECT: NOT SIGNED
        HFALGALTGPS:ELL
        HFALPALTPRESSURE:NIL
        I043638FXA3940SIU4143ENL4446TDS
        ");

        let text = text(Some("STMicro,lps22hh"));
        let codes = ["HFPRS", "HFALP"];
        let lines = text.lines();
        let lines = lines.filter(|line| codes.iter().any(|code| line.starts_with(code)));
        let expected = [
            "HFPRSPRESSALTSENSOR:STMicro,lps22hh",
            "HFALPALTPRESSURE:ISA",
        ];
        assert_eq!(lines.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn key_id_follows_the_layout_of_the_fixes() {
        let start = start("1.2.3");
        let key = IgcKeyId::from_random(0xab);
        let without_key = assert_some!(start.file([], None)).text;
        let with_key = assert_some!(start.file([], Some(&key))).text;
        let line = "LXUPKEY:00000000000000ab\r\n";
        assert_eq!(with_key, without_key + line);
        assert!(with_key.contains(&format!("4446TDS\r\n{line}")));
    }

    #[test]
    fn text_cannot_add_a_line() {
        let text = "1\r\n2\u{85}3\u{2028}4\u{2029}5";
        let names = HeaderNames {
            pilot: text.to_owned(),
            aircraft_type: text.to_owned(),
            registration: text.to_owned(),
            competition_id: Some(text.to_owned()),
        };
        let mut start = IgcLogStart {
            names,
            ..start(text)
        };
        start.recorder.source = IgcSource::InternalGnss {
            phone: text.to_owned(),
            receiver: text.to_owned(),
            barometer: Some(text.to_owned()),
        };
        let file = assert_some!(start.file([], None));

        let lines = file.text.split("\r\n");
        let lines: Vec<_> = lines.filter(|line| line.contains('5')).collect();
        insta::assert_snapshot!(lines.join("\n"), @"
        HFPLTPILOT:1  2 3 4 5
        HFGTYGLIDERTYPE:1  2 3 4 5
        HFGIDGLIDERID:1  2 3 4 5
        HFRFWFIRMWAREVERSION:1  2 3 4 5
        HFRHWHARDWAREVERSION:1  2 3 4 5
        HFGPSRECEIVER:1  2 3 4 5
        HFPRSPRESSALTSENSOR:1  2 3 4 5
        HFCIDCOMPETITIONID:1  2 3 4 5
        ");
    }

    #[test]
    fn long_text_is_cut_after_100_characters() {
        let text = |length| "ü".repeat(length);
        let names = HeaderNames {
            pilot: text(100),
            aircraft_type: text(101),
            registration: text(1_000),
            competition_id: Some(text(1_000)),
        };
        let start = IgcLogStart {
            names,
            ..start("1.2.3")
        };
        let file = assert_some!(start.file([], None));
        for line in [
            "PLTPILOT",
            "GTYGLIDERTYPE",
            "GIDGLIDERID",
            "CIDCOMPETITIONID",
        ] {
            let line = format!("\r\nHF{line}:{}\r\n", text(100));
            assert!(file.text.contains(&line), "{line}");
        }

        let mut task = task(2);
        let NavigationTarget::Waypoint { name, .. } = &mut task.points[0].target else {
            panic!("the point should be a waypoint");
        };
        *name = text(101);
        let point = format!("C0000000N00000000E{}", text(100));
        assert_some_eq!(declaration(&task, UTC, Locale::En).lines().nth(2), point);
    }

    #[test]
    fn record_has_the_rounded_values() {
        let records = [
            fix(50.999_999_9, 6.5, 200.),
            fix(-33.123_456, -179.999_999_99, 0.),
            fix(31.5, 35.5, -430.),
        ];
        let lines: String = records.iter().map(LogFix::line).collect();
        insta::assert_snapshot!(lines, @"
        B1200005100000N00630000EA0000000200???08???250
        B1200003307407S18000000WA0000000000???08???250
        B1200003130000N03530000EA00000-0430???08???250
        ");
    }

    #[test]
    fn altitude_that_does_not_fit_is_missing() {
        for altitude in [-20_000., 40_000.] {
            let fix = fix(50., 6., altitude);
            assert_none!(fix.gnss_altitude);
            assert!(fix.line().contains("EV0000000000"));
        }
    }

    #[test]
    fn satellites_have_two_digits() {
        let line = |satellites| {
            LogFix {
                satellites,
                ..fix(50., 6., 0.)
            }
            .line()
        };
        assert_eq!(&line(Some(7))[35..43], "???07???");
        assert_eq!(&line(Some(120))[35..43], "???99???");
        assert_eq!(&line(None)[35..43], "????????");
    }

    #[test]
    fn accuracy_has_a_probability_of_95_percent_and_three_digits() {
        for (radius, expected) in [
            (3.8, "007"),
            (5., "009"),
            (100., "162"),
            (616., "998"),
            (617., "999"),
            (5_000., "999"),
            (0., "???"),
            (-1., "???"),
            (f64::NAN, "???"),
            (f64::INFINITY, "???"),
        ] {
            let fix = fix(50., 6., 0.).with_accuracy(Length::from_meters(radius));
            assert_eq!(&fix.line()[35..38], expected, "{radius}");
        }
    }

    #[test]
    fn zero_satellites_stay_only_in_a_fix_with_an_altitude() {
        for (altitude, satellites, expected) in [
            (Some(200.), 0, Some(0)),
            (Some(40_000.), 0, None),
            (None, 0, None),
            (None, 3, Some(3)),
        ] {
            let position = LatLon::from_degrees(50., 6.);
            let altitude = altitude.map(|it| EllipsoidAltitude::new(Length::from_meters(it)));
            let fix = LogFix::new(UTC, position, altitude, None, Some(satellites));
            assert_eq!(assert_some!(fix).satellites, expected);
        }
    }

    #[test]
    fn fix_outside_the_years_of_the_header_is_not_usable() {
        for (year, is_usable) in [(1992, false), (1993, true), (2092, true), (2093, false)] {
            let date = assert_ok!(Date::from_ordinal_date(year, 1));
            let utc = UtcInstant::from_offset_date_time(date.midnight().assume_utc());
            let fix = LogFix::new(utc, LatLon::from_degrees(50., 6.), None, None, None);
            assert_eq!(fix.is_some(), is_usable, "{year}");
        }
    }

    #[test]
    fn position_that_is_not_on_earth_is_not_usable() {
        for (latitude, longitude, is_usable) in [
            (90., 180., true),
            (-90., -180., true),
            (90.1, 6., false),
            (-90.1, 6., false),
            (50., 180.1, false),
            (50., -180.1, false),
            (f64::NAN, 6., false),
        ] {
            let position = LatLon::from_degrees(latitude, longitude);
            let fix = LogFix::new(UTC, position, None, None, None);
            assert_eq!(fix.is_some(), is_usable, "{latitude}, {longitude}");
            // The record must accept each usable position.
            fix.inspect(|fix| assert!(!fix.line().is_empty()));
        }
    }

    #[test]
    fn serial_id_has_six_capital_letters_or_digits() {
        for id in ["", "K7M2Q", "K7M2QXA", "k7m2qx", "K7M2Q\n", "K7M2Ü"] {
            assert_err_eq!(IgcSerialId::try_from(id.to_owned()), InvalidIgcSerialId);
        }
        assert_eq!(IgcSerialId::from_random(0).as_str(), "AAAAAA");
        let id = IgcSerialId::from_random(u64::MAX);
        assert_ok!(IgcSerialId::try_from(id.as_str().to_owned()));
    }
}
