//! Combines the sentences of a device into fixes.

use super::file::LogFix;
use crate::UtcInstant;
use crate::connection::ExternalDeviceId;
use crate::fix::UtcTime;
use crate::ownship::{Selected, Timed};
use crate::time::Timestamp;
use std::collections::VecDeque;
use std::time::Duration;
use updraft_geo::LatLon;
use updraft_nmea::{Message, Time};
use updraft_units::{MslAltitude, PressureAltitude};

/// The time that a fix waits for its other sentence and for a nearer pressure altitude.
pub const HOLD_TIME: Duration = Duration::from_millis(1_500);
/// The longest time between the measurement of a fix and the measurement of its pressure altitude.
const MAX_PRESSURE_ALTITUDE_OFFSET: Duration = Duration::from_secs(1);

/// A pressure altitude with the time of its measurement.
///
/// External devices do not send this time, so it is the monotonic time of the arrival. The internal
/// sensors have a clock of their own. A log has the values of only one of the two clocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredAltitude {
    pub measured_at: Duration,
    pub altitude: Selected<PressureAltitude>,
}

/// The fixes that wait for their other sentence and their pressure altitude, in the order of their
/// arrival.
#[derive(Debug, Default)]
pub struct HeldFixes(VecDeque<HeldFix>);

/// A fix that waits, with the pressure altitude for it.
#[derive(Clone, Copy, Debug)]
pub struct HeldFix {
    pub arrived_at: Timestamp,
    /// The time of the measurement, on the clock of [`MeasuredAltitude::measured_at`].
    pub measured_at: Duration,
    /// The pressure altitude that was measured nearest to the fix.
    pressure_altitude: Option<MeasuredAltitude>,
    source: HeldSource,
}

#[derive(Clone, Copy, Debug)]
enum HeldSource {
    Sentences(Sentences),
    /// A fix of the internal GNSS, which has all values except the pressure altitude.
    InternalGnss(LogFix),
}

/// The sentences of one device with the same time.
#[derive(Clone, Copy, Debug)]
struct Sentences {
    device_id: ExternalDeviceId,
    time: Time,
    /// Whether all sentences have a GNSS fix.
    is_gnss_fix: bool,
    /// The UTC of the fix, or `None` when navigation does not use the fix.
    utc: Option<UtcInstant>,
    /// Whether an RMC sentence supplied the date of the UTC.
    is_dated: bool,
    position: Option<LatLon>,
    altitude: Option<MslAltitude>,
    satellites: Option<u8>,
}

impl HeldFixes {
    /// Adds a sentence. `utc` is the UTC of its fix when navigation uses the fix.
    pub fn observe(
        &mut self,
        device_id: ExternalDeviceId,
        message: &Message,
        utc: Option<UtcInstant>,
        at: Timestamp,
    ) {
        match message {
            Message::Rmc(rmc) => {
                if let Some(sentences) = self.sentences(device_id, rmc.utc_time, at) {
                    sentences.add(rmc.is_gnss_fix(), rmc.position, utc, rmc.date.is_some());
                }
            }
            Message::Gga(gga) => {
                if let Some(sentences) = self.sentences(device_id, gga.utc_time, at) {
                    sentences.add(gga.is_gnss_fix(), gga.position, utc, false);
                    sentences.altitude = gga.altitude.map(MslAltitude::new);
                    sentences.satellites = gga.satellites_used;
                }
            }
            _ => {}
        }
    }

    /// Adds a fix of the internal GNSS.
    pub fn observe_internal_gnss(&mut self, fix: LogFix, measured_at: Duration, at: Timestamp) {
        let Self(fixes) = self;
        fixes.push_back(HeldFix {
            arrived_at: at,
            measured_at,
            pressure_altitude: None,
            source: HeldSource::InternalGnss(fix),
        });
    }

    /// Offers a pressure altitude to all fixes. It can be the same value again.
    pub fn observe_pressure_altitude(&mut self, altitude: MeasuredAltitude) {
        let Self(fixes) = self;
        for fix in fixes {
            fix.offer_pressure_altitude(altitude);
        }
    }

    /// Returns the sentences with this time, and starts a new fix if necessary. A sentence without a
    /// time belongs to no fix.
    fn sentences(
        &mut self,
        device_id: ExternalDeviceId,
        time: Option<Time>,
        at: Timestamp,
    ) -> Option<&mut Sentences> {
        let time = time?;
        let Self(fixes) = self;
        let is_same = |fix: &HeldFix| match fix.source {
            HeldSource::Sentences(it) => it.device_id == device_id && it.time == time,
            HeldSource::InternalGnss(_) => false,
        };
        let index = fixes.iter().position(is_same).unwrap_or_else(|| {
            fixes.push_back(HeldFix {
                arrived_at: at,
                measured_at: at.since_start(),
                pressure_altitude: None,
                source: HeldSource::Sentences(Sentences {
                    device_id,
                    time,
                    is_gnss_fix: true,
                    utc: None,
                    is_dated: false,
                    position: None,
                    altitude: None,
                    satellites: None,
                }),
            });
            fixes.len() - 1
        });
        match &mut fixes.get_mut(index)?.source {
            HeldSource::Sentences(sentences) => Some(sentences),
            HeldSource::InternalGnss(_) => None,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &HeldFix> {
        let Self(fixes) = self;
        fixes.iter()
    }

    /// Takes the oldest fix when it waited for `hold_time`.
    pub fn take_due(&mut self, at: Timestamp, hold_time: Duration) -> Option<HeldFix> {
        let Self(fixes) = self;
        fixes.pop_front_if(|fix| at.saturating_since(fix.arrived_at) >= hold_time)
    }
}

impl HeldFix {
    /// Uses the pressure altitude when its measurement is nearer to the fix than the present one.
    fn offer_pressure_altitude(&mut self, altitude: MeasuredAltitude) {
        let fix_at = self.measured_at;
        let offset = |it: MeasuredAltitude| it.measured_at.abs_diff(fix_at);
        let new = offset(altitude);
        let is_nearer = self.pressure_altitude.is_none_or(|it| new < offset(it));
        if is_nearer && new <= MAX_PRESSURE_ALTITUDE_OFFSET {
            self.pressure_altitude = Some(altitude);
        }
    }

    /// Returns the values for the file, or `None` when this is not a fix of the selected source.
    ///
    /// `expected` is the UTC that the open file expects now. A fix without a date takes its date from
    /// it, because the date of the device clock can be wrong.
    pub fn complete(&self, expected: Option<UtcInstant>) -> Option<Timed<LogFix>> {
        let pressure_altitude = self.pressure_altitude.map(|it| it.altitude);
        let fix = match self.source {
            HeldSource::Sentences(sentences) => sentences.fix(expected, pressure_altitude)?,
            HeldSource::InternalGnss(fix) => fix.with_pressure_altitude(pressure_altitude),
        };
        Some(Timed::new(fix, self.arrived_at))
    }
}

impl Sentences {
    fn add(
        &mut self,
        is_gnss_fix: bool,
        position: Option<LatLon>,
        utc: Option<UtcInstant>,
        is_dated: bool,
    ) {
        self.is_gnss_fix &= is_gnss_fix;
        self.position = self.position.or(position);
        if utc.is_some() && !self.is_dated {
            self.utc = utc;
            self.is_dated = is_dated;
        }
    }

    fn fix(
        &self,
        expected: Option<UtcInstant>,
        pressure_altitude: Option<Selected<PressureAltitude>>,
    ) -> Option<LogFix> {
        let position = self.position.filter(|_| self.is_gnss_fix)?;
        let mut utc = self.utc?;
        if let Some(expected) = expected.filter(|_| !self.is_dated) {
            utc = expected.nearest_with_time_of_day(UtcTime::from_nmea_time(self.time));
        }
        let altitude = self.altitude;
        let altitude = altitude.map(|it| updraft_egm96::msl_to_ellipsoidal(position, it));
        LogFix::new(utc, position, altitude, pressure_altitude, self.satellites)
    }
}
