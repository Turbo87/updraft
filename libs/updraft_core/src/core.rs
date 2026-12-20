mod aircraft;
mod external_devices;
mod glide_performance;
mod installed_data;
mod navigation;
mod recording;
mod settings;
mod task;
#[cfg(test)]
#[path = "core_tests/mod.rs"]
mod tests;

pub use aircraft::*;
pub use external_devices::*;
pub use glide_performance::*;
pub use installed_data::*;
pub use navigation::*;
pub use recording::*;
pub use settings::*;
pub use task::*;

use crate::climb::Velocity;
use crate::connection::{ConnectionState, ExternalDeviceId};
use crate::course_cache::CourseCache;
use crate::effect::Effect;
use crate::external_device::ExternalDevices;
use crate::fix::{Fix, FixTime, UtcInstant, UtcTime};
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::ownship::{
    DomainState, GpsCandidate, GpsSnapshot, SourceId, Timed, select_gps_candidate,
    select_pressure_altitude_candidate, select_true_airspeed_candidate,
};
use crate::sensor_fusion::{FusionInputs, SensorFusion};
use crate::settings::{Settings, SettingsSnapshot};
use crate::time::Timestamp;
use crate::topic::{
    DerivedInstruments, Instruments, SolarPositionInstruments, SpeedInstrument, Topic,
};
use crate::traffic::{
    FlarmCorrection, TrafficChanges, TrafficMotion, TrafficState, TrafficTargetId, TrafficUpdate,
    target_from_pflaa,
};
use crate::{AircraftConfigurationId, AircraftId, AircraftProfiles, AirspaceState};
use crate::{GlidePerformance, Qnh, ValuesOfTheDay};
use crate::{Load, PilotId, Pilots, TakeoffMass};
use std::sync::Arc;
use updraft_egm96::ellipsoidal_to_msl;
use updraft_flarmnet::FlarmnetDatabase;
use updraft_nmea::{GgaFixQuality, Message, PflalContent, PositioningMode, RmcStatus};
use updraft_polar::GlidePolar;
use updraft_units::{Length, MslAltitude, PressureAltitude, Speed};

/// The highest engine noise level that the IGC specification defines. A Cambridge device can
/// report up to 1023.
const MAX_ENGINE_NOISE_LEVEL: u16 = 999;

/// The deterministic application core.
///
/// The same ordered inputs and timestamps always produce the same
/// effects, which is what makes whole-flight scenario tests a plain loop
/// with no runtime, sleeps or wall clock.
#[derive(Debug)]
pub struct Core {
    navigation_target: Option<crate::NavigationTarget>,
    navigation_elevation: Option<f64>,
    navigation_report: Option<(crate::PublishedTrafficTarget, Timestamp)>,
    navigation_at: Timestamp,
    navigation_course: CourseCache,
    pinned_targets: crate::pinned_targets::PinnedTargets,
    recent_targets: Vec<crate::NavigationTarget>,
    task: crate::task::TaskState,
    task_fix: Option<crate::ownship::Selected<GpsSnapshot>>,
    task_save_failed: bool,
    recorder: crate::recording::FlightRecorder,
    flight_boundary_question: Option<crate::FlightBoundaryQuestion>,
    position_jump_check: crate::position_jump::PositionJumpCheck,
    trail: Option<crate::Trail>,
    contest: Option<crate::Contest>,
    /// `None` without a flight recording.
    flight_state: Option<crate::flight_state::FlightStateDetection>,
    settings: Settings,
    aircraft: AircraftProfiles,
    pilots: Pilots,
    glide_performance: GlidePerformance,
    /// The polar with the current mass and bugs. [`Self::apply_glide_performance()`]
    /// updates it.
    glide_polar: Option<GlidePolar>,
    load: Load,
    /// The time up to which the running dump has reduced the water, or `None`
    /// without a dump.
    water_dumped_until: Option<Timestamp>,
    qnh: Qnh,
    persisted_values_of_the_day: Option<ValuesOfTheDay>,
    external_devices: ExternalDevices,
    airspace: AirspaceState,
    waypoints: Arc<crate::WaypointCatalog>,
    waypoint_generation: u64,
    internal_gps: GpsCandidate,
    gps: DomainState<GpsSnapshot>,
    pressure_altitude: DomainState<PressureAltitude>,
    true_airspeed: DomainState<Speed>,
    sensor_fusion: SensorFusion,
    traffic: TrafficState,
    flarmnet: Arc<FlarmnetDatabase>,
    terrain_elevation: Option<(crate::LatLon, f64)>,
    device_utc: Option<Timed<UtcInstant>>,
    /// The solar position and the UTC of its calculation, in full minutes since the Unix epoch.
    solar_position: Option<(i64, updraft_sun::SolarPosition)>,
    /// The values after the last input, or `None` before the first input.
    published: Option<PublishedValues>,
}

/// The values that [`Core::apply()`] publishes when an input changes them.
#[derive(Debug)]
struct PublishedValues {
    navigation: Option<crate::Navigation>,
    pinned_targets: Vec<crate::PinnedTarget>,
    task: crate::PublishedTask,
}

impl Core {
    /// Creates the core of a new installation, with the example aircraft, one pilot,
    /// and no airspace.
    ///
    /// The aircraft and the pilot have nil IDs, because the core does not create IDs.
    pub fn new(snapshot: SettingsSnapshot) -> Self {
        let nil = uuid::Uuid::nil();
        let aircraft = AircraftProfiles::example(AircraftId(nil), AircraftConfigurationId(nil));
        let pilots = Pilots::new_installation(PilotId(nil));
        let airspace = AirspaceState::none_at_startup();
        Self::with_stored_state(snapshot, aircraft, pilots, airspace)
    }

    /// Creates the core with the state that the shell loaded.
    pub fn with_stored_state(
        snapshot: SettingsSnapshot,
        aircraft: AircraftProfiles,
        pilots: Pilots,
        airspace: AirspaceState,
    ) -> Self {
        let SettingsSnapshot {
            settings,
            external_devices,
        } = snapshot;
        let glide_performance = GlidePerformance::default();
        let load = Load::default();
        let takeoff_mass =
            TakeoffMass::new(&aircraft, pilots.active(), &load, &glide_performance.water);
        let takeoff_mass = takeoff_mass.map(|mass| mass.total());
        let glide_polar = glide_performance.glide_polar(&aircraft, takeoff_mass);
        Self {
            pinned_targets: Default::default(),
            recent_targets: Vec::new(),
            task: Default::default(),
            task_fix: None,
            task_save_failed: false,
            recorder: Default::default(),
            flight_boundary_question: None,
            position_jump_check: Default::default(),
            trail: None,
            contest: None,
            flight_state: None,
            navigation_target: None,
            navigation_elevation: None,
            navigation_report: None,
            navigation_at: Timestamp::default(),
            navigation_course: CourseCache::default(),
            settings,
            aircraft,
            pilots,
            glide_performance,
            glide_polar,
            load,
            water_dumped_until: None,
            qnh: Qnh::default(),
            persisted_values_of_the_day: None,
            external_devices: ExternalDevices::from_device_configs(external_devices),
            airspace,
            waypoints: Arc::default(),
            waypoint_generation: 0,
            internal_gps: GpsCandidate::default(),
            gps: DomainState::Unavailable,
            pressure_altitude: DomainState::Unavailable,
            true_airspeed: DomainState::Unavailable,
            sensor_fusion: SensorFusion::default(),
            traffic: TrafficState::default(),
            flarmnet: Arc::default(),
            terrain_elevation: None,
            device_utc: None,
            solar_position: None,
            published: None,
        }
    }

    /// Applies one input and returns the work it requires.
    ///
    /// `at` is supplied by the shell rather than read, which is what keeps
    /// the core deterministic.
    pub fn apply<I: Input>(&mut self, input: I, at: Timestamp) -> Update<I::Response> {
        // Only this function changes a core that has received an input, so the values of the last
        // input are still correct.
        let before = self.published.take();
        let before = before.unwrap_or_else(|| PublishedValues {
            navigation: self.navigation(),
            pinned_targets: self.pinned_targets(),
            task: self.task.snapshot(),
        });
        let before_recents = self.recent_targets.clone();
        let before_question = self.flight_boundary_question;
        let mut update = input.apply_to(self, at);
        update.effects.extend(self.hide_own_traffic(at));
        self.navigation_at = self.navigation_at.max(at);
        self.update_task();
        if let Some(crate::NavigationTarget::Traffic { id }) = self.navigation_target
            && let Some(report) = self.traffic.navigation_observation(id, &self.flarmnet, at)
        {
            self.navigation_report = Some(report);
        }
        if let Some(target @ crate::NavigationTarget::Traffic { .. }) = &self.navigation_target {
            if self.navigation_report.is_none() {
                self.navigation_report = self.pinned_targets.report(target);
            }
            if let Some(report) = &self.navigation_report {
                self.pinned_targets.remember_report(target, report);
            }
        }
        let navigation = self.navigation();
        if before.navigation != navigation {
            let topic = Topic::Navigation(navigation.clone());
            update.effects.push(Effect::Emit(topic));
        }
        self.pinned_targets
            .update_reports(&self.traffic, &self.flarmnet, at);
        if before_recents != self.recent_targets {
            update.effects.push(Effect::Emit(Topic::RecentTargets(
                self.recent_targets.clone(),
            )));
        }
        let task = self.task.snapshot();
        if before.task != task {
            update.effects.push(Effect::Emit(Topic::Task(task.clone())));
        }
        let pinned_targets = self.pinned_targets();
        if before.pinned_targets != pinned_targets {
            let topic = Topic::PinnedTargets(pinned_targets.clone());
            update.effects.push(Effect::Emit(topic));
        }
        if before_question != self.flight_boundary_question {
            let topic = Topic::FlightBoundaryQuestion(self.flight_boundary_question);
            update.effects.push(Effect::Emit(topic));
        }
        update.effects.extend(self.recording_effects(at));
        update.effects.extend(self.persist_values_of_the_day());
        self.published = Some(PublishedValues {
            navigation,
            pinned_targets,
            task,
        });
        update
    }

    /// Hides the targets with a radio ID of the active aircraft, or with the identity that a
    /// connected FLARM device transmits.
    fn hide_own_traffic(&mut self, at: Timestamp) -> Option<Effect> {
        let radio_ids = self.aircraft.active_radio_ids().iter();
        let device_ids = self.external_devices.iter();
        let own_ids = radio_ids
            .map(|id| TrafficTargetId::from(*id))
            .chain(device_ids.filter_map(|device| device.own_traffic_id))
            .collect();
        let changes = self.traffic.set_own_ids(own_ids);
        let delta = self.traffic.published_delta(changes, &self.flarmnet, at)?;
        Some(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))))
    }

    fn recording_effects(&mut self, at: Timestamp) -> Vec<Effect> {
        let fixes = self.recorder.take_pending();
        if fixes.is_empty() {
            return Vec::new();
        }
        let derived = self.sensor_fusion.instruments();
        let speed = |select: fn(&DerivedInstruments) -> Option<SpeedInstrument>| {
            let instrument = derived
                .as_ref()
                .and_then(select)
                .filter(|value| !value.stale)?;
            Some(Speed::from_meters_per_second(instrument.meters_per_second))
        };
        let vario = speed(|derived| derived.vario);
        let vertical_speed = speed(|derived| derived.vertical_speed);
        let netto = speed(|derived| derived.netto);
        let relative_vario = speed(|derived| derived.relative_vario);
        let estimated_netto = speed(|derived| derived.estimated_netto);
        let estimated_relative_vario = speed(|derived| derived.estimated_relative_vario);
        let altitude_msl = derived
            .and_then(|derived| derived.altitude)
            .filter(|altitude| !altitude.stale)
            .map(|altitude| MslAltitude::new(Length::from_meters(altitude.altitude_msl_meters)));
        let wind = self
            .sensor_fusion
            .current_wind()
            .map(|wind| Velocity::from_track(wind.direction, -wind.speed));
        let engine_noise_level = self.engine_noise_level(at);
        let mut effects = Vec::new();
        for fix in fixes {
            let sample = crate::Sample {
                utc: fix.utc,
                position: fix.position,
                altitude_msl,
                vario,
                vertical_speed,
                netto,
                relative_vario,
                estimated_netto,
                estimated_relative_vario,
                engine_noise_level,
                wind,
            };
            effects.push(match fix.starts_recording {
                true => Effect::StartRecording(sample),
                false => Effect::RecordSample(sample),
            });
            if fix.starts_recording {
                self.contest = Some(crate::Contest::calculating(fix.recording_start));
                effects.push(Effect::emit(Topic::Contest(self.contest.clone())));
            }
        }
        effects
    }

    fn pinned_targets(&self) -> Vec<crate::PinnedTarget> {
        // Each input calls this, and the glide snapshot is expensive.
        if self.pinned_targets.is_empty() {
            return Vec::new();
        }
        let mut pins = self.pinned_targets.published(
            &self.glide_snapshot(),
            self.navigation_target.as_ref(),
            self.navigation_at,
        );
        for pin in &mut pins {
            pin.navigation.resolve_traffic_name(&self.flarmnet);
            if pin.navigation.target == crate::NavigationTarget::Task {
                pin.navigation = self.task_navigation();
            }
        }
        pins
    }

    /// Returns the index of a device in the device list, counted from 0.
    ///
    /// The order sets the source priority. Returns `None` for an unknown
    /// device.
    pub fn external_device_position(&self, device_id: ExternalDeviceId) -> Option<usize> {
        self.external_devices
            .iter()
            .position(|device| device.device_id == device_id)
    }

    /// The current value of every topic, for a client that has just
    /// subscribed and holds no state yet.
    pub fn topics(&self) -> Vec<Topic> {
        let at = self.navigation_at;
        let traffic = self.traffic.published_targets(&self.flarmnet, at);
        vec![
            self.instruments().as_topic(),
            self.settings.as_topic(),
            Topic::Aircraft(self.aircraft.published()),
            Topic::Pilots(self.pilots.clone()),
            self.external_devices.as_topic(),
            Topic::Airspace(self.airspace.status()),
            Topic::Waypoints(self.waypoints.status(self.waypoint_generation)),
            Topic::Traffic(TrafficUpdate::Snapshot(traffic)),
            Topic::Trail(self.trail),
            Topic::TrailEngineRuns(self.trail_engine_runs()),
            Topic::Contest(self.contest.clone()),
            Topic::FlightState(self.flight_state()),
            Topic::Navigation(self.navigation()),
            Topic::PinnedTargets(self.pinned_targets()),
            Topic::RecentTargets(self.recent_targets.clone()),
            Topic::Task(self.task.snapshot()),
            Topic::TaskSaveFailed(self.task_save_failed),
            Topic::FlightBoundaryQuestion(self.flight_boundary_question),
            Topic::Qnh(self.qnh),
            self.load_topic(),
            self.glide_performance_topic(),
        ]
    }

    fn decode(&mut self, device_id: ExternalDeviceId, data: &[u8], at: Timestamp) -> Vec<Effect> {
        let messages = {
            let Some(device) = self.external_devices.get_mut(device_id) else {
                return Vec::new();
            };
            if !device.config.enabled {
                return Vec::new();
            }

            device
                .diagnostics
                .bytes(device_id, &device.config.spec, data.len());
            device.decoder.push(data, at);

            let mut messages = Vec::new();
            while let Some((message, ingested_at)) = device.decoder.next_message() {
                messages.push((message, ingested_at));
            }
            messages
        };

        let before = self.instruments();
        let own_traffic_id = |core: &Self| core.external_devices.get(device_id)?.own_traffic_id;
        let own_traffic_id_before = own_traffic_id(self);
        let mut traffic_changes = TrafficChanges::default();
        for (message, ingested_at) in messages {
            self.handle_message(device_id, message, ingested_at, &mut traffic_changes);
        }
        self.reevaluate_flight_data(at);

        let mut effects = Vec::new();
        let after = self.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        if let Some(delta) = self
            .traffic
            .published_delta(traffic_changes, &self.flarmnet, at)
        {
            effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
        }
        if own_traffic_id(self) != own_traffic_id_before {
            effects.push(Effect::emit(self.external_devices.as_topic()));
        }

        effects
    }

    fn settings_snapshot(&self) -> SettingsSnapshot {
        SettingsSnapshot {
            settings: self.settings,
            external_devices: self.external_devices.device_configs(),
        }
    }

    fn apply_fix(&mut self, fix: Fix, at: Timestamp) -> Vec<Effect> {
        let before = self.instruments();

        self.internal_gps.position = Some(Timed::new(fix.position, at));
        if let Some(altitude) = fix.altitude_ellipsoid {
            let altitude = ellipsoidal_to_msl(fix.position, altitude);
            self.internal_gps.altitude = Some(Timed::new(altitude, at));
        }
        if let Some(track) = fix.track {
            let fix_time = fix.fix_time.map(FixTime::UtcInstant);
            self.internal_gps.observe_track(track, fix_time, at);
        }
        if let Some(speed) = fix.ground_speed {
            self.internal_gps.ground_speed = Some(Timed::new(speed, at));
        }
        if let Some(fix_time) = fix.fix_time {
            self.internal_gps.fix_time.full = Some(Timed::new(fix_time, at));
        }

        self.reevaluate_flight_data(at);
        // The recorder can reset the fusion, so it sees the fix before the
        // instruments are compared.
        self.update_task();
        let after = self.instruments();
        if after == before {
            return Vec::new();
        }

        vec![Effect::emit(after.as_topic())]
    }

    fn handle_message(
        &mut self,
        device_id: ExternalDeviceId,
        message: Message,
        at: Timestamp,
        traffic_changes: &mut TrafficChanges,
    ) {
        if let Some(device) = self.external_devices.get_mut(device_id) {
            device.flarm_reference.observe(&message, at);
        }
        let mut position_updated = false;
        match message {
            Message::Rmc(rmc)
                if rmc.status == RmcStatus::Active
                    && rmc.mode != Some(PositioningMode::NotValid) =>
            {
                let Some(device) = self.external_devices.get_mut(device_id) else {
                    return;
                };
                let mut track_time = None;
                if let Some(time) = rmc.utc_time {
                    if let Some(date) = rmc.date {
                        if let Some(fix_time) = UtcInstant::from_nmea_date_time(date, time) {
                            device.gps.fix_time.full = Some(Timed::new(fix_time, at));
                            device.gps.fix_time.time_only = None;
                            track_time = Some(FixTime::UtcInstant(fix_time));
                        }
                    } else {
                        let fix_time = UtcTime::from_nmea_time(time);
                        device.gps.fix_time.time_only = Some(Timed::new(fix_time, at));
                        track_time = Some(FixTime::UtcTimeOfDay(fix_time));
                    }
                }
                if let Some(position) = rmc.position {
                    device.gps.position = Some(Timed::new(position, at));
                    position_updated = true;
                }
                if let Some(course) = rmc.course_over_ground {
                    device.gps.observe_track(course, track_time, at);
                }
                if let Some(speed) = rmc.speed_over_ground {
                    device.gps.ground_speed = Some(Timed::new(speed, at));
                }
            }
            Message::Gga(gga) if gga.fix_quality != GgaFixQuality::Invalid => {
                let Some(device) = self.external_devices.get_mut(device_id) else {
                    return;
                };
                if let Some(time) = gga.utc_time {
                    let fix_time = UtcTime::from_nmea_time(time);
                    device.gps.fix_time.time_only = Some(Timed::new(fix_time, at));
                }
                if let Some(position) = gga.position {
                    device.gps.position = Some(Timed::new(position, at));
                    position_updated = true;
                }
                if let Some(altitude) = gga.altitude {
                    let altitude = MslAltitude::new(altitude);
                    device.gps.altitude = Some(Timed::new(altitude, at));
                }
            }
            Message::Pgrmz(pgrmz) => {
                let Some(altitude) = pgrmz.altitude else {
                    return;
                };
                let Some(device) = self.external_devices.get_mut(device_id) else {
                    return;
                };
                device.pressure_altitude = Some(Timed::new(PressureAltitude::new(altitude), at));
            }
            Message::Lxwp0(lxwp0) => {
                let Some(true_airspeed) = lxwp0.true_airspeed else {
                    return;
                };
                let Some(device) = self.external_devices.get_mut(device_id) else {
                    return;
                };
                if device
                    .true_airspeed
                    .is_some_and(|previous| at <= previous.ingested_at)
                {
                    return;
                }
                device.true_airspeed = Some(Timed::new(true_airspeed, at));
            }
            Message::Pcaid(pcaid) => {
                let level = pcaid.engine_noise_level;
                let Some(level) = level.filter(|level| *level <= MAX_ENGINE_NOISE_LEVEL) else {
                    return;
                };
                let Some(device) = self.external_devices.get_mut(device_id) else {
                    return;
                };
                device.engine_noise_level = Some(Timed::new(level, at));
            }
            Message::Pflaa(pflaa) => {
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
                    &pflaa,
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
                let Some(mut target) = target_from_pflaa(&pflaa, position.value, altitude) else {
                    return;
                };
                correction.align(&mut target);
                let altitude_source = altitude_reference
                    .filter(|(altitude, _)| altitude.fresh(at).is_some())
                    .map(|(_, source)| (device_id, source));
                let velocity = pflaa
                    .track
                    .zip(pflaa.ground_speed)
                    .map(|(track, speed)| Velocity::from_track(track, speed));
                let wind = self
                    .sensor_fusion
                    .current_wind()
                    .filter(|_| {
                        self.settings.energy_compensation
                            && crate::traffic::within_wind_range(&pflaa)
                    })
                    .map(|wind| Velocity::from_track(wind.direction, -wind.speed));
                let motion = TrafficMotion {
                    gps_time: correction.altitude_time,
                    velocity,
                    wind,
                    position: position
                        .fresh(at)
                        .map(|_| (position_source, target.position)),
                };
                self.traffic
                    .update_climb(&mut target, altitude_source, at, motion);
                self.traffic
                    .observe(target, at, correction.position_reference, traffic_changes);
            }
            Message::Pflal(pflal) => {
                if let PflalContent::OwnId(own) = pflal.content
                    && let Some(device) = self.external_devices.get_mut(device_id)
                {
                    let id = TrafficTargetId::new(own.id_type.into(), own.id.address);
                    device.own_traffic_id = Some(id);
                }
            }
            Message::Pflam(pflam) => {
                let id = TrafficTargetId::new(pflam.id_type.into(), pflam.id.address);
                self.traffic
                    .observe_broadcast_identity(id, pflam.identity, traffic_changes);
            }
            _ => {}
        }
        if position_updated && let Some(fix) = self.gps_candidate(at) {
            self.observe_task_fix(fix);
        }
    }

    fn reevaluate_flight_data(&mut self, at: Timestamp) {
        let previous_gps = self.gps;
        self.select_gps(at);
        self.select_pressure_altitude(at);
        self.select_true_airspeed(at);
        self.update_sensor_fusion();
        if self.gps != previous_gps {
            self.update_solar_position(at);
        }
    }

    fn reselect_after_source_reset(&mut self, source: SourceId, at: Timestamp) {
        self.select_gps_after_source_reset(source, at);
        self.select_pressure_altitude_after_source_reset(source, at);
        self.select_true_airspeed_after_source_reset(source, at);
        self.update_sensor_fusion();
    }

    /// Calculates the solar position again when the UTC minute changes.
    ///
    /// The sun moves only about 0.25° per minute, and a tick arrives every 100 ms.
    fn update_solar_position(&mut self, at: Timestamp) {
        let Some(selected) = self.gps.selected() else {
            self.solar_position = None;
            return;
        };
        let gps_utc = selected.value.fix_time.and_then(|time| match time.value {
            crate::FixTime::UtcInstant(utc) => Some(Timed::new(utc, time.ingested_at)),
            crate::FixTime::UtcTimeOfDay(_) => None,
        });
        let Some(utc) = gps_utc.or(self.device_utc) else {
            self.solar_position = None;
            return;
        };
        let unix_seconds = utc
            .value
            .saturating_add(at.saturating_since(utc.ingested_at))
            .unix_milliseconds()
            .div_euclid(1_000);
        let minute = unix_seconds.div_euclid(60);
        if self.solar_position.is_some_and(|(it, _)| it == minute) {
            return;
        }
        let Some(instant) = time::OffsetDateTime::from_unix_timestamp(unix_seconds).ok() else {
            self.solar_position = None;
            return;
        };
        self.solar_position = updraft_sun::solar_position(selected.value.position, instant)
            .ok()
            .map(|position| (minute, position));
    }

    fn update_sensor_fusion(&mut self) {
        if let DomainState::Current(fix) = self.gps
            && let Some(utc) = self.fix_utc(fix)
            && let crate::PositionCheck::Jump(distance) =
                self.position_jump_check.observe(utc, fix.value.position)
        {
            self.sensor_fusion.reset();
            let meters = distance.as_meters();
            self.ask(crate::FlightBoundaryQuestion::PositionJump { meters });
        }
        self.sensor_fusion.update(FusionInputs {
            gps: self.gps,
            true_airspeed: self.true_airspeed,
            pressure_altitude: self.pressure_altitude,
            polar: self.glide_polar,
        });
    }

    fn gps_candidate(&self, at: Timestamp) -> Option<crate::ownship::Selected<GpsSnapshot>> {
        self.external_devices
            .iter()
            .filter(|device| device.config.enabled)
            .find_map(|device| {
                select_gps_candidate(SourceId::External(device.device_id), device.gps, at)
            })
            .or_else(|| select_gps_candidate(SourceId::InternalGps, self.internal_gps, at))
    }

    fn select_gps(&mut self, at: Timestamp) {
        match self.gps_candidate(at) {
            Some(selected) => self.gps.update(selected),
            None => self.gps.mark_stale(),
        }
    }

    fn select_pressure_altitude(&mut self, at: Timestamp) {
        let selected = self
            .external_devices
            .iter()
            .filter(|device| device.config.enabled)
            .find_map(|device| {
                select_pressure_altitude_candidate(
                    SourceId::External(device.device_id),
                    device.pressure_altitude,
                    at,
                )
            });

        match selected {
            Some(selected) => self.pressure_altitude.update(selected),
            None => self.pressure_altitude.mark_stale(),
        }
    }

    fn select_pressure_altitude_after_source_reset(&mut self, source: SourceId, at: Timestamp) {
        self.select_pressure_altitude(at);
        self.pressure_altitude.discard_last_known_from(source);
    }

    fn select_true_airspeed(&mut self, at: Timestamp) {
        let selected = self
            .external_devices
            .iter()
            .filter(|device| device.config.enabled)
            .find_map(|device| {
                select_true_airspeed_candidate(
                    SourceId::External(device.device_id),
                    device.true_airspeed,
                    at,
                )
            });

        match selected {
            Some(selected) => self.true_airspeed.update(selected),
            None => self.true_airspeed.mark_stale(),
        }
    }

    fn select_true_airspeed_after_source_reset(&mut self, source: SourceId, at: Timestamp) {
        self.select_true_airspeed(at);
        self.true_airspeed.discard_last_known_from(source);
    }

    /// The current engine noise level of the first enabled device that has one.
    fn engine_noise_level(&self, at: Timestamp) -> Option<u16> {
        self.external_devices
            .iter()
            .filter(|device| device.config.enabled)
            .find_map(|device| device.engine_noise_level?.fresh_value(at))
    }

    fn select_gps_after_source_reset(&mut self, source: SourceId, at: Timestamp) {
        self.select_gps(at);
        self.gps.discard_last_known_from(source);
        self.update_solar_position(at);
    }

    fn instruments(&self) -> Instruments {
        let gps = self.gps.published();
        let derived = self.sensor_fusion.instruments().map(Box::new);
        let terrain_elevation = self.terrain_elevation.and_then(|(position, meters)| {
            let gps = gps.filter(|gps| gps.position == position)?;
            Some(crate::AltitudeInstrument {
                meters,
                stale: gps.stale,
            })
        });
        let altitude_agl = terrain_elevation.and_then(|terrain| {
            let altitude = derived.as_ref()?.altitude?;
            Some(crate::AltitudeInstrument {
                meters: altitude.altitude_msl_meters - terrain.meters,
                stale: terrain.stale || altitude.stale,
            })
        });
        let solar_position = self.solar_position;
        let solar_position = solar_position.map(|(_, position)| SolarPositionInstruments {
            azimuth_degrees: position.azimuth().as_degrees(),
            elevation_degrees: position.elevation().as_degrees(),
            stale: matches!(self.gps, DomainState::LastKnown(_)),
        });
        Instruments {
            gps,
            pressure_altitude: self.pressure_altitude.published(),
            true_airspeed: self.true_airspeed.published(),
            derived,
            terrain_elevation,
            altitude_agl,
            solar_position,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start;

impl Sealed for Start {}

impl Input for Start {
    type Response = ();

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<Self::Response> {
        let effects = core
            .external_devices
            .iter()
            .filter(|device| device.config.enabled)
            .map(|device| Effect::open(device.device_id, device.config.spec.clone()))
            .collect();
        Update::effects(effects)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick;

impl Sealed for Tick {}

impl Input for Tick {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        apply_tick(core, at, None)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtcTick {
    pub utc: crate::UtcInstant,
}

impl UtcTick {
    pub const fn new(utc: crate::UtcInstant) -> Self {
        Self { utc }
    }
}

impl Sealed for UtcTick {}

impl Input for UtcTick {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        apply_tick(core, at, Some(self.utc))
    }
}

fn apply_tick(core: &mut Core, at: Timestamp, utc: Option<UtcInstant>) -> Update<()> {
    let before = core.instruments();
    if let Some(utc) = utc {
        core.device_utc = Some(Timed::new(utc, at));
    }
    core.reevaluate_flight_data(at);
    if utc.is_some() {
        core.update_solar_position(at);
    }
    let after = core.instruments();

    let mut effects = Vec::new();
    if after != before {
        effects.push(Effect::emit(after.as_topic()));
    }
    let changes = core.traffic.expire(at);
    if let Some(delta) = core.traffic.published_delta(changes, &core.flarmnet, at) {
        effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
    }
    effects.extend(core.dump_water(at));
    Update::effects(effects)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bytes {
    pub device_id: ExternalDeviceId,
    pub data: Vec<u8>,
}

impl Bytes {
    pub fn new(device_id: ExternalDeviceId, data: impl Into<Vec<u8>>) -> Self {
        Self {
            device_id,
            data: data.into(),
        }
    }
}

impl Sealed for Bytes {}

impl Input for Bytes {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        Update::effects(core.decode(self.device_id, &self.data, at))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectionChanged {
    pub device_id: ExternalDeviceId,
    pub state: ConnectionState,
}

impl ConnectionChanged {
    pub fn new(device_id: ExternalDeviceId, state: ConnectionState) -> Self {
        Self { device_id, state }
    }
}

impl Sealed for ConnectionChanged {}

impl Input for ConnectionChanged {
    type Response = ();

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<Self::Response> {
        let Some(device) = core.external_devices.get_mut(self.device_id) else {
            return Update::empty();
        };
        if !device.config.enabled {
            return Update::empty();
        }
        device.flarm_reference = Default::default();
        core.traffic.reset_position_epochs(Some(self.device_id));
        device
            .diagnostics
            .changed(self.device_id, &device.config.spec, self.state);
        Update::empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InternalGps {
    pub fix: Fix,
}

impl InternalGps {
    pub fn new(fix: Fix) -> Self {
        Self { fix }
    }
}

impl Sealed for InternalGps {}

impl Input for InternalGps {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        Update::effects(core.apply_fix(self.fix, at))
    }
}

/// The OGN reports of one server response.
#[derive(Clone, Debug, PartialEq)]
pub struct OgnTraffic {
    /// The time of the response on the clock of the server.
    ///
    /// The core derives the age of each position from it, because the clock of the device can
    /// be wrong.
    pub server_utc: crate::UtcInstant,
    pub reports: Vec<crate::OgnReport>,
}

impl Sealed for OgnTraffic {}

impl Input for OgnTraffic {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        // A response can arrive after the pilot turned OGN traffic off.
        if !core.settings.ogn_traffic {
            return Update::empty();
        }
        let mut changes = TrafficChanges::default();
        for report in self.reports {
            core.traffic
                .observe_ogn(report, self.server_utc, at, &mut changes);
        }
        let delta = core.traffic.published_delta(changes, &core.flarmnet, at);
        let topic = delta.map(|delta| Topic::Traffic(TrafficUpdate::Delta(delta)));
        Update::effects(topic.map(Effect::emit).into_iter().collect())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GetGlideSnapshot;

impl Sealed for GetGlideSnapshot {}

impl Input for GetGlideSnapshot {
    type Response = crate::GlideSnapshot;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.glide_snapshot())
    }
}

/// Reports terrain MSL elevation for the exact position that the shell sampled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainElevation {
    pub position: crate::LatLon,
    pub meters: Option<f64>,
}

impl Sealed for TerrainElevation {}

impl Input for TerrainElevation {
    type Response = ();

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<()> {
        let before = core.instruments();
        if before.gps.is_none_or(|gps| gps.position != self.position) {
            return Update::empty();
        }
        core.terrain_elevation = self
            .meters
            .filter(|meters| meters.is_finite())
            .map(|meters| (self.position, meters));
        let after = core.instruments();
        Update::effects(if before != after {
            vec![Effect::emit(after.as_topic())]
        } else {
            Vec::new()
        })
    }
}

impl Core {
    fn glide_snapshot(&self) -> crate::GlideSnapshot {
        crate::GlideSnapshot {
            waypoints: crate::WaypointSnapshot {
                generation: self.waypoint_generation,
                catalog: self.waypoints.clone(),
            },
            instruments: self.instruments(),
            polar: self.glide_polar,
            mac_cready: self.glide_performance.mac_cready,
            arrival_reserve: self.settings.arrival_reserve,
        }
    }
}

/// Returns a new core with the setup of this core and without its flight data.
///
/// The setup is everything that the pilot chose or installed: the settings, the aircraft, the
/// pilots, the values of the day, the installed data, the task route, and the targets. The new
/// core has no external devices, and its time starts at zero. A running water dump continues.
///
/// Both cores give the installed airspace and waypoints the same generations.
#[derive(Clone, Debug)]
pub struct CopySetup;

impl Sealed for CopySetup {}

impl Input for CopySetup {
    type Response = Core;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Core> {
        let mut copy = core.copy_setup(Vec::new());
        copy.water_dumped_until = core.water_dumped_until.map(|_| Timestamp::default());
        Update::empty().with_response(copy)
    }
}

/// Returns a new core for another run from time zero, with the choices that this core has received.
///
/// Send it to a core that receives the inputs of the pilot, but no flight data. In contrast to
/// [`CopySetup`], the new core keeps the external devices and the task point that the pilot
/// selected. A water dump continues only if it has run since time zero. A later dump ends, and the
/// water is the amount from before it.
#[derive(Clone, Debug)]
pub struct RestartWithSetup;

impl Sealed for RestartWithSetup {}

impl Input for RestartWithSetup {
    type Response = Core;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Core> {
        let mut copy = core.copy_setup(core.external_devices.device_configs());
        copy.water_dumped_until = core
            .water_dumped_until
            .filter(|since| *since == Timestamp::default());
        if let Some(id) = core.task.snapshot().target {
            let selected = copy.task.change(crate::TaskCommand::Select { id });
            selected.expect("the target of a task should be one of its points");
        }
        Update::empty().with_response(copy)
    }
}

impl Core {
    /// Creates a core with the setup of this core, without flight data and without a water dump.
    fn copy_setup(&self, external_devices: Vec<crate::ExternalDeviceConfig>) -> Self {
        let settings = SettingsSnapshot {
            settings: self.settings,
            external_devices,
        };
        let aircraft = self.aircraft.clone();
        let airspace = self.airspace.clone();
        let mut copy = Self::with_stored_state(settings, aircraft, self.pilots.clone(), airspace);
        copy.glide_performance = self.glide_performance.clone();
        copy.load = self.load;
        copy.apply_glide_performance();
        copy.qnh = self.qnh;
        copy.waypoints = self.waypoints.clone();
        copy.waypoint_generation = self.waypoint_generation;
        copy.flarmnet = self.flarmnet.clone();
        copy.recent_targets = self.recent_targets.clone();
        copy.pinned_targets = self.pinned_targets.without_reports();
        let task = copy.task.restore(self.task.route().clone());
        task.expect("the task route of a core should be valid");
        copy.navigation_target = self.navigation_target.clone();
        copy.stop_task_navigation_below_two_points();
        copy
    }
}
