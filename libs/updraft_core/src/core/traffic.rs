//! The rules that combine a FLARM target report with the data of the own aircraft.

use super::Core;
use crate::climb::Velocity;
use crate::connection::ExternalDeviceId;
use crate::ownship::{SourceId, Timed};
use crate::time::Timestamp;
use crate::traffic::{
    ClimbSource, FlarmCorrection, TrafficChanges, TrafficMotion, target_from_pflaa,
    within_wind_range,
};
use updraft_nmea::Pflaa;

impl Core {
    /// Updates the traffic with a target report of the device `device_id`.
    ///
    /// The report has a position relative to the own aircraft. The position and the altitude of
    /// the own aircraft come from the same device if possible, and otherwise from the selected GPS
    /// source. A report is ignored if it has no target ID or no horizontal position, or if the
    /// position of the own aircraft is unknown.
    pub(super) fn observe_flarm_target(
        &mut self,
        device_id: ExternalDeviceId,
        pflaa: &Pflaa,
        at: Timestamp,
        traffic_changes: &mut TrafficChanges,
    ) {
        // Earlier messages of the same input can change the selected GPS source and the wind.
        self.reevaluate_flight_data(at);
        let Some(device) = self.external_devices.get(device_id) else {
            return;
        };
        let same_device = device.gps;
        let Some((position, position_source)) = same_device
            .position
            .map(|position| (position, SourceId::External(device_id)))
            .or_else(|| {
                let selected = self.gps.selected()?;
                Some((
                    Timed::new(selected.value.position, selected.ingested_at),
                    selected.source,
                ))
            })
        else {
            return;
        };
        let correction = FlarmCorrection::new(
            pflaa,
            device_id,
            &device.flarm_reference,
            self.settings.flarm_position_correction,
            at,
        );
        let position = correction.position.unwrap_or(position);
        let altitude_reference = correction
            .altitude
            .or(same_device.altitude)
            .map(|altitude| (altitude, SourceId::External(device_id)))
            .or_else(|| {
                let selected = self.gps.selected()?;
                Some((selected.value.altitude_msl?, selected.source))
            });
        let altitude = altitude_reference.map(|(altitude, _)| altitude.value);
        let Some(mut target) = target_from_pflaa(pflaa, position.value, altitude) else {
            return;
        };
        correction.align(&mut target);
        target.altitude_source = altitude_reference
            .filter(|(altitude, _)| altitude.fresh(at).is_some())
            .map(|(_, source)| ClimbSource::Direct(device_id, source));
        let velocity = pflaa
            .track
            .zip(pflaa.ground_speed)
            .map(|(track, speed)| Velocity::from_track(track, speed));
        let wind = self
            .sensor_fusion
            .current_wind()
            .filter(|_| self.settings.energy_compensation && within_wind_range(pflaa))
            .map(|wind| Velocity::from_track(wind.direction, -wind.speed));
        let motion = TrafficMotion {
            gps_time: correction.altitude_time,
            velocity,
            wind,
            position: position
                .fresh(at)
                .map(|_| (position_source, target.position)),
        };
        self.traffic.update_climb(&mut target, at, motion);
        self.traffic
            .observe(target, at, correction.position_reference, traffic_changes);
    }
}
