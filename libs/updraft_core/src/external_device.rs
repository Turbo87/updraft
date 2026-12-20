use crate::connection::{ConnectionSpec, ExternalDeviceId};
use crate::connection_diagnostics::ConnectionDiagnostics;
use crate::decoder::Decoder;
use crate::ownship::{GpsCandidate, Selected, SourceId, Timed};
use crate::time::Timestamp;
use crate::traffic::TrafficTargetId;
use crate::traffic::reference::FlarmReference;
use crate::{RadioId, Topic};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use updraft_units::{PressureAltitude, Speed};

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

    pub fn as_topic(&self) -> Topic {
        Topic::ExternalDevices(self.published_devices())
    }

    pub fn published_devices(&self) -> Vec<PublishedExternalDevice> {
        self.entries
            .iter()
            .map(|device| PublishedExternalDevice {
                device_id: device.device_id,
                config: device.config.clone(),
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
