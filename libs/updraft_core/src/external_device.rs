use crate::connection::{ConnectionSpec, ExternalDeviceId};
use crate::connection_diagnostics::ConnectionDiagnostics;
use crate::connection_status::{ConnectionActivity, ConnectionStatus};
use crate::decoder::Decoder;
use crate::fix::{FixTime, UtcInstant, UtcTime};
use crate::ownship::{GpsCandidate, Selected, SourceId, Timed};
use crate::time::Timestamp;
use crate::traffic::TrafficTargetId;
use crate::traffic::reference::FlarmReference;
use crate::{RadioId, Topic};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use updraft_nmea::{Message, PflalContent};
use updraft_units::{MslAltitude, PressureAltitude, Speed};

/// The highest engine noise level that the IGC specification defines. A Cambridge device can
/// report up to 1023.
const MAX_ENGINE_NOISE_LEVEL: u16 = 999;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ExternalDeviceConfig {
    pub enabled: bool,
    #[serde(flatten)]
    pub spec: ConnectionSpec,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedExternalDevice {
    pub device_id: ExternalDeviceId,
    #[serde(flatten)]
    pub config: ExternalDeviceConfig,
    pub connection_status: ConnectionStatus,
    /// The address that the device transmits for the own aircraft.
    ///
    /// It is missing if the device did not report it, or if the address is random.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub flarm_radio_id: Option<RadioId>,
}

#[derive(Debug)]
pub struct ExternalDevice {
    pub device_id: ExternalDeviceId,
    pub config: ExternalDeviceConfig,
    pub decoder: Decoder,
    pub diagnostics: ConnectionDiagnostics,
    pub connection_activity: ConnectionActivity,
    /// The published status.
    connection_status: ConnectionStatus,
    pub gps: GpsCandidate,
    pub flarm_reference: FlarmReference,
    pub pressure_altitude: Option<Timed<PressureAltitude>>,
    pub true_airspeed: Option<Timed<Speed>>,
    pub engine_noise_level: Option<Timed<u16>>,
    /// The identity that the device transmits for the own aircraft, or `None` until the
    /// device reports it.
    pub own_traffic_id: Option<TrafficTargetId>,
}

impl ExternalDevice {
    fn new(device_id: ExternalDeviceId, config: ExternalDeviceConfig) -> Self {
        Self {
            device_id,
            config,
            decoder: Decoder::default(),
            diagnostics: ConnectionDiagnostics::default(),
            connection_activity: ConnectionActivity::default(),
            connection_status: ConnectionStatus::default(),
            gps: GpsCandidate::default(),
            flarm_reference: FlarmReference::default(),
            pressure_altitude: None,
            true_airspeed: None,
            engine_noise_level: None,
            own_traffic_id: None,
        }
    }

    /// Clears everything except the ID and the configuration of the device.
    pub fn reset_runtime(&mut self) {
        *self = Self::new(self.device_id, self.config.clone());
    }

    /// Stores the values of `message` that belong to the device.
    ///
    /// Returns whether the message has a valid GPS position, even if the position did not change.
    pub fn observe(&mut self, message: &Message, at: Timestamp) -> bool {
        self.flarm_reference.observe(message, at);
        match message {
            Message::Rmc(rmc) if rmc.is_valid() => {
                let mut track_time = None;
                if let Some(time) = rmc.utc_time {
                    if let Some(date) = rmc.date {
                        if let Some(fix_time) = UtcInstant::from_nmea_date_time(date, time) {
                            self.gps.fix_time.full = Some(Timed::new(fix_time, at));
                            self.gps.fix_time.time_only = None;
                            track_time = Some(FixTime::UtcInstant(fix_time));
                        }
                    } else {
                        let fix_time = UtcTime::from_nmea_time(time);
                        self.gps.fix_time.time_only = Some(Timed::new(fix_time, at));
                        track_time = Some(FixTime::UtcTimeOfDay(fix_time));
                    }
                }
                if let Some(position) = rmc.position {
                    self.gps.position = Some(Timed::new(position, at));
                }
                if let Some(course) = rmc.course_over_ground {
                    self.gps.observe_track(course, track_time, at);
                }
                if let Some(speed) = rmc.speed_over_ground {
                    self.gps.ground_speed = Some(Timed::new(speed, at));
                }
                return rmc.position.is_some();
            }
            Message::Gga(gga) if gga.is_valid() => {
                if let Some(time) = gga.utc_time {
                    let fix_time = UtcTime::from_nmea_time(time);
                    self.gps.fix_time.time_only = Some(Timed::new(fix_time, at));
                }
                if let Some(position) = gga.position {
                    self.gps.position = Some(Timed::new(position, at));
                }
                if let Some(altitude) = gga.altitude {
                    let altitude = MslAltitude::new(altitude);
                    self.gps.altitude = Some(Timed::new(altitude, at));
                }
                return gga.position.is_some();
            }
            Message::Pgrmz(pgrmz) => {
                if let Some(altitude) = pgrmz.altitude {
                    let altitude = PressureAltitude::new(altitude);
                    self.pressure_altitude = Some(Timed::new(altitude, at));
                }
            }
            Message::Lxwp0(lxwp0) => {
                let previous = self.true_airspeed;
                if let Some(true_airspeed) = lxwp0.true_airspeed
                    && previous.is_none_or(|previous| at > previous.ingested_at)
                {
                    self.true_airspeed = Some(Timed::new(true_airspeed, at));
                }
            }
            Message::Pcaid(pcaid) => {
                if let Some(level) = pcaid.engine_noise_level
                    && level <= MAX_ENGINE_NOISE_LEVEL
                {
                    self.engine_noise_level = Some(Timed::new(level, at));
                }
            }
            Message::Pflal(pflal) => {
                if let PflalContent::OwnId(own) = &pflal.content {
                    let id = TrafficTargetId::new(own.id_type.into(), own.id.address);
                    self.own_traffic_id = Some(id);
                }
            }
            _ => {}
        }
        false
    }
}

#[derive(Debug)]
pub struct ExternalDevices {
    next_device_id: u32,
    entries: Vec<ExternalDevice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("unknown external device: {device_id:?}")]
pub struct UnknownExternalDevice {
    pub device_id: ExternalDeviceId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid external device order")]
pub struct InvalidExternalDeviceOrder;

impl Default for ExternalDevices {
    fn default() -> Self {
        Self {
            next_device_id: 1,
            entries: Vec::new(),
        }
    }
}

impl ExternalDevices {
    pub fn from_device_configs(devices: Vec<ExternalDeviceConfig>) -> Self {
        let mut external_devices = Self::default();
        for config in devices {
            let device_id = external_devices.allocate_device_id();
            let device = ExternalDevice::new(device_id, config);
            external_devices.entries.push(device);
        }
        external_devices
    }

    pub fn iter(&self) -> impl Iterator<Item = &ExternalDevice> {
        self.entries.iter()
    }

    /// The enabled devices in the order of their priority.
    pub fn enabled(&self) -> impl Iterator<Item = &ExternalDevice> {
        self.iter().filter(|device| device.config.enabled)
    }

    /// Selects the value of the first enabled device that has a fresh one.
    pub fn select<T: Copy>(
        &self,
        value: impl Fn(&ExternalDevice) -> Option<Timed<T>>,
        at: Timestamp,
    ) -> Option<Selected<T>> {
        self.enabled().find_map(|device| {
            let timed = value(device)?.fresh(at)?;
            Some(Selected {
                source: SourceId::External(device.device_id),
                ingested_at: timed.ingested_at,
                value: timed.value,
            })
        })
    }

    pub fn get(&self, device_id: ExternalDeviceId) -> Option<&ExternalDevice> {
        self.entries
            .iter()
            .find(|device| device.device_id == device_id)
    }

    pub fn get_mut(&mut self, device_id: ExternalDeviceId) -> Option<&mut ExternalDevice> {
        self.entries
            .iter_mut()
            .find(|device| device.device_id == device_id)
    }

    pub fn add(&mut self, spec: ConnectionSpec) -> ExternalDeviceId {
        let device_id = self.allocate_device_id();
        let config = ExternalDeviceConfig {
            enabled: true,
            spec,
        };
        self.entries.push(ExternalDevice::new(device_id, config));
        device_id
    }

    pub fn remove(&mut self, device_id: ExternalDeviceId) -> Option<ExternalDevice> {
        let index = self
            .entries
            .iter()
            .position(|device| device.device_id == device_id)?;
        Some(self.entries.remove(index))
    }

    pub fn reorder(
        &mut self,
        order: &[ExternalDeviceId],
    ) -> Result<bool, InvalidExternalDeviceOrder> {
        if self
            .entries
            .iter()
            .map(|device| device.device_id)
            .eq(order.iter().copied())
        {
            return Ok(false);
        }

        let current = self
            .entries
            .iter()
            .map(|device| device.device_id)
            .collect::<BTreeSet<_>>();
        let requested = order.iter().copied().collect::<BTreeSet<_>>();
        if order.len() != self.entries.len()
            || requested.len() != order.len()
            || requested != current
        {
            return Err(InvalidExternalDeviceOrder);
        }

        let mut entries = std::mem::take(&mut self.entries);
        self.entries = order
            .iter()
            .map(|device_id| {
                let index = entries
                    .iter()
                    .position(|device| device.device_id == *device_id)
                    .expect("validated external device order");
                entries.remove(index)
            })
            .collect();
        Ok(true)
    }

    /// Updates the connection status of each device. Returns whether a status changed.
    pub fn update_connection_status(&mut self, at: Timestamp) -> bool {
        let mut changed = false;
        for device in &mut self.entries {
            let status = device.connection_activity.status(at);
            changed |= status != device.connection_status;
            device.connection_status = status;
        }
        changed
    }

    pub fn as_topic(&self) -> Topic {
        Topic::ExternalDevices(self.published_devices())
    }

    pub fn published_devices(&self) -> Vec<PublishedExternalDevice> {
        self.entries
            .iter()
            .map(|device| PublishedExternalDevice {
                device_id: device.device_id,
                config: device.config.clone(),
                connection_status: device.connection_status,
                flarm_radio_id: device.own_traffic_id.and_then(TrafficTargetId::radio_id),
            })
            .collect()
    }

    pub fn device_configs(&self) -> Vec<ExternalDeviceConfig> {
        self.entries
            .iter()
            .map(|device| device.config.clone())
            .collect()
    }

    fn allocate_device_id(&mut self) -> ExternalDeviceId {
        let device_id = ExternalDeviceId(self.next_device_id);
        self.next_device_id += 1;
        device_id
    }
}
