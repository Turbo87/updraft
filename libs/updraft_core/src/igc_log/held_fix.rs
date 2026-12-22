//! Combines the sentences of a device into fixes.

use super::file::LogFix;
use crate::UtcInstant;
use crate::connection::ExternalDeviceId;
use crate::fix::UtcTime;
use crate::ownship::Timed;
use crate::time::Timestamp;
use std::collections::VecDeque;
use std::time::Duration;
use updraft_geo::LatLon;
use updraft_nmea::{Message, Time};
use updraft_units::MslAltitude;

/// The time that a fix waits for its other sentence.
const HOLD_TIME: Duration = Duration::from_millis(1_500);

/// The fixes that wait for their other sentence, in the order of their arrival.
#[derive(Debug, Default)]
pub struct HeldFixes(VecDeque<HeldFix>);

/// The sentences of one device with the same time.
#[derive(Clone, Copy, Debug)]
pub struct HeldFix {
    device_id: ExternalDeviceId,
    time: Time,
    pub arrived_at: Timestamp,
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
                if let Some(fix) = self.fix(device_id, rmc.utc_time, at) {
                    fix.add(rmc.is_gnss_fix(), rmc.position, utc, rmc.date.is_some());
                }
            }
            Message::Gga(gga) => {
                if let Some(fix) = self.fix(device_id, gga.utc_time, at) {
                    fix.add(gga.is_gnss_fix(), gga.position, utc, false);
                    fix.altitude = gga.altitude.map(MslAltitude::new);
                    fix.satellites = gga.satellites_used;
                }
            }
            _ => {}
        }
    }

    /// Returns the fix with this time, and starts a new one if necessary. A sentence without a time
    /// belongs to no fix.
    fn fix(
        &mut self,
        device_id: ExternalDeviceId,
        time: Option<Time>,
        at: Timestamp,
    ) -> Option<&mut HeldFix> {
        let time = time?;
        let Self(fixes) = self;
        let is_same = |fix: &HeldFix| fix.device_id == device_id && fix.time == time;
        let index = fixes.iter().position(is_same).unwrap_or_else(|| {
            fixes.push_back(HeldFix {
                device_id,
                time,
                arrived_at: at,
                is_gnss_fix: true,
                utc: None,
                is_dated: false,
                position: None,
                altitude: None,
                satellites: None,
            });
            fixes.len() - 1
        });
        fixes.get_mut(index)
    }

    /// Takes the oldest fix when its hold time is over.
    pub fn take_due(&mut self, at: Timestamp) -> Option<HeldFix> {
        let Self(fixes) = self;
        fixes.pop_front_if(|fix| at.saturating_since(fix.arrived_at) >= HOLD_TIME)
    }

    /// Takes the oldest fix, also before the end of its hold time.
    pub fn take(&mut self) -> Option<HeldFix> {
        let Self(fixes) = self;
        fixes.pop_front()
    }
}

impl HeldFix {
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

    /// Returns the values for the file, or `None` when this is not a fix of the selected source.
    ///
    /// `expected` is the UTC that the open file expects now. A fix without a date takes its date from
    /// it, because the date of the device clock can be wrong.
    pub fn complete(&self, expected: Option<UtcInstant>) -> Option<Timed<LogFix>> {
        let position = self.position.filter(|_| self.is_gnss_fix)?;
        let mut utc = self.utc?;
        if let Some(expected) = expected.filter(|_| !self.is_dated) {
            utc = expected.nearest_with_time_of_day(UtcTime::from_nmea_time(self.time));
        }
        let fix = LogFix::new(utc, position, self.altitude, self.satellites)?;
        Some(Timed::new(fix, self.arrived_at))
    }
}
