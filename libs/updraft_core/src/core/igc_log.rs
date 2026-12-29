//! The IGC files of normal mode.

use super::{Core, InternalGps};
use crate::IgcRecorder;
use crate::connection::ExternalDeviceId;
use crate::effect::Effect;
use crate::igc_log::{HeaderNames, IgcLogger, LastIgcLog};
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::ownship::{GpsSnapshot, Selected, Timed};
use crate::time::Timestamp;
use std::time::Duration;
use updraft_nmea::Message;
use updraft_units::Pressure;

impl Core {
    /// Passes a sentence of a device to an IGC logger of the navigation sources.
    ///
    /// `fix` is the selected fix when the sentence supplied its position.
    pub(super) fn observe_igc_message(
        &mut self,
        device_id: ExternalDeviceId,
        message: &Message,
        fix: Option<Selected<GpsSnapshot>>,
        at: Timestamp,
    ) {
        let utc = fix.and_then(|fix| self.fix_utc(fix));
        let pressure_altitude = self.pressure_altitude_candidate(at);
        let logger = self.igc_logger.as_mut();
        if let Some(logger) = logger.filter(|it| it.uses_navigation_sources()) {
            logger.observe(device_id, message, utc, at);
            if let Some(altitude) = pressure_altitude {
                logger.observe_pressure_altitude(altitude);
            }
        }
    }

    /// Passes a fix to an IGC logger of the internal GNSS.
    ///
    /// Navigation can select another source at the same time.
    pub(super) fn observe_igc_internal_gnss(&mut self, gps: &InternalGps, at: Timestamp) {
        let logger = self.igc_logger.as_mut();
        if let Some(logger) = logger.filter(|it| !it.uses_navigation_sources()) {
            logger.observe_internal_gnss(gps, at);
        }
    }

    pub(super) fn igc_log_effects(&mut self, at: Timestamp) -> Vec<Effect> {
        let Some(logger) = &mut self.igc_logger else {
            return Vec::new();
        };
        let names = HeaderNames::new(self.pilots.active(), self.aircraft.active_aircraft());
        let locale = self.settings.locale.unwrap_or(self.automatic_locale);
        let writes = logger.advance(at, names, self.task.route(), locale);
        writes.into_iter().map(Effect::IgcLog).collect()
    }
}

/// New samples of the barometer of the phone.
///
/// Only the IGC log of the internal GNSS uses them. Navigation does not.
#[derive(Clone, Debug, PartialEq)]
pub struct InternalBarometer(pub Vec<PressureSample>);

/// One measurement of the static pressure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressureSample {
    /// The time of the measurement, on the clock that the sensors of the phone share. On Android,
    /// this is the time since the boot of the phone.
    pub measured_at: Duration,
    pub pressure: Pressure,
}

impl Sealed for InternalBarometer {}

impl Input for InternalBarometer {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        let Self(samples) = self;
        let logger = core.igc_logger.as_mut();
        if let Some(logger) = logger.filter(|it| !it.uses_navigation_sources()) {
            logger.observe_internal_barometer(&samples, at);
        }
        Update::empty()
    }
}

/// New engine noise levels from the microphone of the phone.
///
/// The IGC log of the internal GNSS uses all of them. The samples of the flight recording use the
/// last one while no external device has a current level. The engine run detection reads these
/// samples.
#[derive(Clone, Debug, PartialEq)]
pub struct MicrophoneEngineNoise(pub Vec<EngineNoiseSample>);

/// The engine noise level at one time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineNoiseSample {
    /// The time of the measurement, on the clock of [`PressureSample::measured_at`].
    pub measured_at: Duration,
    /// The level from 0 to 999.
    pub level: u16,
}

impl Sealed for MicrophoneEngineNoise {}

impl Input for MicrophoneEngineNoise {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        let Self(samples) = self;
        let logger = core.igc_logger.as_mut();
        if let Some(logger) = logger.filter(|it| !it.uses_navigation_sources()) {
            logger.observe_engine_noise(&samples, at);
        }
        if let Some(sample) = samples.last() {
            core.microphone_engine_noise = Some(Timed::new(sample.level, at));
        }
        Update::empty()
    }
}

/// Starts to write IGC files with [`Effect::IgcLog`].
///
/// Only the core of normal mode gets this input, so the data of a replay never reaches a file.
#[derive(Clone, Debug)]
pub struct EnableIgcLog {
    pub recorder: IgcRecorder,
    /// The last file of an earlier app start. When it is open, the first
    /// [`IgcLogWrite::Append`](crate::IgcLogWrite) or [`IgcLogWrite::End`](crate::IgcLogWrite)
    /// belongs to it.
    pub last_log: Option<LastIgcLog>,
}

impl Sealed for EnableIgcLog {}

impl Input for EnableIgcLog {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        let mut logger = IgcLogger::new(self.recorder);
        if let Some(log) = self.last_log {
            logger.restore(log, at);
        }
        core.igc_logger = Some(logger);
        Update::empty()
    }
}

/// Ends the open IGC file, if there is one.
///
/// After a stop in flight, the next file needs a landing and a new takeoff, or a pause of 3 hours.
/// This also applies after a restart when [`EnableIgcLog`] gets the stopped file.
#[derive(Clone, Copy, Debug)]
pub struct StopIgcLog;

impl Sealed for StopIgcLog {}

impl Input for StopIgcLog {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        if let Some(logger) = &mut core.igc_logger {
            logger.stop(at);
        }
        Update::empty()
    }
}

/// Ends the open IGC file before the app exits, if the glider is on the ground.
///
/// In flight, this does not change the file, so [`EnableIgcLog`] can continue it after a restart.
#[derive(Clone, Copy, Debug)]
pub struct EndLandedIgcLog;

impl Sealed for EndLandedIgcLog {}

impl Input for EndLandedIgcLog {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        if let Some(logger) = &mut core.igc_logger {
            logger.end_after_landing(at);
        }
        Update::empty()
    }
}
