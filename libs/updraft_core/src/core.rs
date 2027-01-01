mod aircraft;
mod automatic_mac_cready;
mod external_devices;
mod glide_performance;
mod igc_log;
mod installed_data;
mod navigation;
mod recording;
mod settings;
mod task;
#[cfg(test)]
#[path = "core_tests/mod.rs"]
mod tests;
mod traffic;
mod traffic_records;

pub use aircraft::*;
use automatic_mac_cready::FinalGlideMacCready;
pub use automatic_mac_cready::UseAutomaticMacCready;
pub use external_devices::*;
pub use glide_performance::*;
pub use igc_log::*;
pub use installed_data::*;
pub use navigation::*;
pub use recording::*;
pub use settings::*;
pub use task::*;
pub use traffic_records::*;

use crate::climb::Velocity;
use crate::connection::{ConnectionState, ExternalDeviceId};
use crate::effect::Effect;
use crate::external_device::ExternalDevices;
use crate::fix::{Fix, FixTime, UtcInstant};
use crate::igc_log::{IgcLogger, UsedSatellites};
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::navigation_cache::NavigationCache;
use crate::ownship::{
    DomainState, GpsCandidate, GpsSnapshot, Selected, SourceId, Timed, select_gps_candidate,
};
use crate::recording::RecordedFix;
use crate::sensor_fusion::{FusionInputs, SensorFusion};
use crate::settings::{Locale, Settings, SettingsSnapshot};
use crate::time::Timestamp;
use crate::topic::{
    DerivedInstruments, Instruments, SolarPositionInstruments, SpeedInstrument, Topic,
};
use crate::traffic::{
    TrafficChanges, TrafficRecords, TrafficState, TrafficTargetId, TrafficUpdate,
};
use crate::{AircraftConfigurationId, AircraftId, AircraftProfiles, AirspaceState};
use crate::{GlidePerformance, MacCreadySource, Qnh, ValuesOfTheDay};
use crate::{Load, PilotId, Pilots, Sample, TakeoffMass};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;
use updraft_egm96::ellipsoidal_to_msl;
use updraft_flarmnet::FlarmnetDatabase;
use updraft_nmea::Message;
use updraft_polar::GlidePolar;
use updraft_units::{Length, MslAltitude, PressureAltitude, Speed};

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
    navigation_cache: NavigationCache,
    /// The cache for the next point of the task, which also has a course during a goto.
    task_navigation_cache: NavigationCache,
    pinned_targets: crate::pinned_targets::PinnedTargets,
    recent_targets: Vec<crate::RecentTarget>,
    task: crate::task::TaskState,
    observed_fix: Option<crate::ownship::Selected<GpsSnapshot>>,
    task_save_failed: bool,
    recorder: crate::recording::FlightRecorder,
    flight_boundary_question: Option<crate::FlightBoundaryQuestion>,
    position_jump_check: crate::position_jump::PositionJumpCheck,
    trail: Option<crate::Trail>,
    contest: Option<crate::Contest>,
    /// `None` without a flight recording.
    flight_state: Option<crate::flight_state::FlightStateDetection>,
    /// The starts of the engine runs that the pilot removed. A start from an earlier flight recording
    /// stays here without an effect.
    removed_engine_runs: BTreeSet<UtcInstant>,
    /// `None` in each core that does not write IGC files, such as the core of a replay.
    igc_logger: Option<IgcLogger>,
    settings: Settings,
    /// The locale of the frontend while [`Settings::locale`] is `None`.
    automatic_locale: Locale,
    aircraft: AircraftProfiles,
    pilots: Pilots,
    glide_performance: GlidePerformance,
    mac_cready_source: MacCreadySource,
    /// `None` in the manual mode and without a [final glide](Self::solve_final_glide).
    final_glide_mac_cready: Option<FinalGlideMacCready>,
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
    /// The last engine noise level of the microphone.
    microphone_engine_noise: Option<Timed<u16>>,
    /// The solar position and the UTC of its calculation, in full minutes since the Unix epoch.
    solar_position: Option<(i64, updraft_sun::SolarPosition)>,
    /// The values after the last input, or `None` before the first input.
    published: Option<PublishedValues>,
}

/// The values that [`Core::apply()`] publishes when an input changes them.
#[derive(Debug)]
struct PublishedValues {
    instruments: Instruments,
    navigation: Option<crate::Navigation>,
    pinned_targets: Vec<crate::PinnedTarget>,
    task: crate::PublishedTask,
    task_values: crate::TaskValues,
    detected_start: Option<crate::TaskTime>,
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
        let traffic_records = TrafficRecords::default();
        Self::with_stored_state(snapshot, aircraft, pilots, traffic_records, airspace)
    }

    /// Creates the core with the state that the shell loaded.
    pub fn with_stored_state(
        snapshot: SettingsSnapshot,
        aircraft: AircraftProfiles,
        pilots: Pilots,
        traffic_records: TrafficRecords,
        airspace: AirspaceState,
    ) -> Self {
        let SettingsSnapshot {
            settings,
            external_devices,
        } = snapshot;
        let glide_performance = GlidePerformance::default();
        let mac_cready_source = match settings.automatic_mac_cready {
            true => MacCreadySource::Climbs,
            false => MacCreadySource::Manual,
        };
        let load = Load::default();
        let takeoff_mass =
            TakeoffMass::new(&aircraft, pilots.active(), &load, &glide_performance.water);
        let takeoff_mass = takeoff_mass.map(|mass| mass.total());
        let glide_polar = glide_performance.glide_polar(&aircraft, takeoff_mass);
        Self {
            pinned_targets: Default::default(),
            recent_targets: Vec::new(),
            task: Default::default(),
            observed_fix: None,
            task_save_failed: false,
            recorder: Default::default(),
            flight_boundary_question: None,
            position_jump_check: Default::default(),
            trail: None,
            contest: None,
            flight_state: None,
            removed_engine_runs: BTreeSet::new(),
            igc_logger: None,
            automatic_locale: Locale::En,
            navigation_target: None,
            navigation_elevation: None,
            navigation_report: None,
            navigation_at: Timestamp::default(),
            navigation_cache: NavigationCache::default(),
            task_navigation_cache: NavigationCache::default(),
            settings,
            aircraft,
            pilots,
            glide_performance,
            mac_cready_source,
            final_glide_mac_cready: None,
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
            traffic: TrafficState::new(traffic_records),
            flarmnet: Arc::default(),
            terrain_elevation: None,
            device_utc: None,
            microphone_engine_noise: None,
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
            instruments: self.instruments(),
            navigation: self.navigation(),
            pinned_targets: self.pinned_targets(),
            task: self.task.snapshot(),
            task_values: self.task_values(),
            detected_start: self.detected_start(),
        });
        let before_recents = self.recent_targets.clone();
        let before_question = self.flight_boundary_question;
        let mut update = input.apply_to(self, at);
        let samples = self.take_samples(at);
        self.observe_task_samples(&samples);
        let sample_utc = samples.last().map(|(_, sample)| sample.utc);
        let effects = self.update_automatic_mac_cready(sample_utc);
        update.effects.extend(effects);
        update.effects.extend(self.hide_own_traffic(at));
        self.navigation_at = self.navigation_at.max(at);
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
        let instruments = self.instruments();
        if before.instruments != instruments {
            update.effects.push(Effect::emit(instruments.as_topic()));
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
        // The frontend shows values of the finish, such as the speed, as soon as it gets the task with the finish. It
        // also shows the problems of a start as soon as it gets the detected start.
        let task_values = self.task_values();
        if before.task_values != task_values {
            let topic = Topic::TaskValues(task_values.clone());
            update.effects.push(Effect::Emit(topic));
        }
        let task = if self.task.is_published_as(&before.task) {
            before.task
        } else {
            let task = self.task.snapshot();
            let topic = Topic::Task(Box::new(task.clone()));
            update.effects.push(Effect::Emit(topic));
            task
        };
        let detected_start = self.detected_start();
        if before.detected_start != detected_start {
            let topic = Topic::DetectedStart(detected_start);
            update.effects.push(Effect::Emit(topic));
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
        update.effects.extend(self.recording_effects(samples));
        update.effects.extend(self.persist_values_of_the_day());
        update.effects.extend(self.igc_log_effects(at));
        self.published = Some(PublishedValues {
            instruments,
            navigation,
            pinned_targets,
            task,
            task_values,
            detected_start,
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

    /// Returns the samples of the fixes that the recorder accepted since the last call.
    ///
    /// Call this after the input updated the sensor fusion, so that each sample has the fused values for its fix.
    fn take_samples(&mut self, at: Timestamp) -> Vec<(RecordedFix, Sample)> {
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
        let samples = fixes.into_iter().map(|fix| {
            let sample = Sample {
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
            (fix, sample)
        });
        samples.collect()
    }

    fn recording_effects(&mut self, samples: Vec<(RecordedFix, Sample)>) -> Vec<Effect> {
        let mut effects = Vec::new();
        for (fix, sample) in samples {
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
            pin.navigation
                .resolve_traffic_name(&self.traffic, &self.flarmnet);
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
            Topic::TrafficRecords(self.traffic.records().clone()),
            Topic::Trail(self.trail),
            Topic::TrailEngineRuns(self.trail_engine_runs()),
            self.removed_engine_runs_topic(),
            Topic::Contest(self.contest.clone()),
            Topic::FlightState(self.flight_state()),
            Topic::Navigation(self.navigation()),
            Topic::PinnedTargets(self.pinned_targets()),
            Topic::RecentTargets(self.recent_targets.clone()),
            Topic::Task(Box::new(self.task.snapshot())),
            Topic::OtherTasks(self.task.others()),
            Topic::TaskSaveFailed(self.task_save_failed),
            Topic::TaskValues(self.task_values()),
            Topic::DetectedStart(self.detected_start()),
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
            let is_known = |(message, _): &(Message, _)| !matches!(message, Message::Unknown(_));
            let has_known_sentence = messages.iter().any(is_known);
            if !data.is_empty() {
                device.connection_activity.received(has_known_sentence, at);
            }
            messages
        };

        let own_traffic_id = |core: &Self| core.external_devices.get(device_id)?.own_traffic_id;
        let own_traffic_id_before = own_traffic_id(self);
        let mut traffic_changes = TrafficChanges::default();
        for (message, ingested_at) in messages {
            self.handle_message(device_id, message, ingested_at, &mut traffic_changes);
        }
        self.reevaluate_flight_data(at);

        let mut effects = Vec::new();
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

    fn apply_fix(&mut self, fix: Fix, at: Timestamp) {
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
    }

    fn handle_message(
        &mut self,
        device_id: ExternalDeviceId,
        message: Message,
        at: Timestamp,
        traffic_changes: &mut TrafficChanges,
    ) {
        let Some(device) = self.external_devices.get_mut(device_id) else {
            return;
        };
        let position_updated = device.observe(&message, at);
        let fix = if position_updated {
            let source = SourceId::External(device_id);
            self.gps_candidate(at).filter(|fix| fix.source == source)
        } else {
            None
        };
        self.observe_igc_message(device_id, &message, fix, at);
        match message {
            Message::Pflaa(pflaa) => {
                self.observe_flarm_target(device_id, &pflaa, at, traffic_changes);
            }
            Message::Pflam(pflam) => {
                let id = TrafficTargetId::new(pflam.id_type.into(), pflam.id.address);
                self.traffic
                    .observe_broadcast_identity(id, pflam.identity, traffic_changes);
                self.update_recent_names(|recent| recent == id);
            }
            _ => {}
        }
        if let Some(fix) = fix {
            self.observe_fix(fix);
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
        self.select_gps(at);
        self.gps.discard_last_known_from(source);
        self.update_solar_position(at);
        self.select_pressure_altitude(at);
        self.pressure_altitude.discard_last_known_from(source);
        self.select_true_airspeed(at);
        self.true_airspeed.discard_last_known_from(source);
        self.update_sensor_fusion();
    }

    /// Returns the UTC of the device clock at `at`, or `None` before the first [`UtcTick`].
    fn device_utc_at(&self, at: Timestamp) -> Option<UtcInstant> {
        let utc = self.device_utc?;
        let elapsed = at.saturating_since(utc.ingested_at);
        Some(utc.value.saturating_add(elapsed))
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
        // A position jump or a new recording resets the fusion, so this comes first.
        self.observe_selected_fix();
        self.sensor_fusion.update(FusionInputs {
            gps: self.gps,
            true_airspeed: self.true_airspeed,
            pressure_altitude: self.pressure_altitude,
            polar: self.glide_polar,
        });
    }

    fn gps_candidate(&self, at: Timestamp) -> Option<crate::ownship::Selected<GpsSnapshot>> {
        self.external_devices
            .enabled()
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

    fn pressure_altitude_candidate(&self, at: Timestamp) -> Option<Selected<PressureAltitude>> {
        let devices = &self.external_devices;
        devices.select(|device| device.pressure_altitude, at)
    }

    fn select_pressure_altitude(&mut self, at: Timestamp) {
        match self.pressure_altitude_candidate(at) {
            Some(selected) => self.pressure_altitude.update(selected),
            None => self.pressure_altitude.mark_stale(),
        }
    }

    fn select_true_airspeed(&mut self, at: Timestamp) {
        let devices = &self.external_devices;
        let selected = devices.select(|device| device.true_airspeed, at);
        match selected {
            Some(selected) => self.true_airspeed.update(selected),
            None => self.true_airspeed.mark_stale(),
        }
    }

    /// Returns the current engine noise level of the first enabled device that has one, and otherwise
    /// the one of the microphone.
    fn engine_noise_level(&self, at: Timestamp) -> Option<u16> {
        let devices = &self.external_devices;
        let selected = devices.select(|device| device.engine_noise_level, at);
        let device_level = selected.map(|selected| selected.value);
        device_level.or_else(|| self.microphone_engine_noise?.fresh_value(at))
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
            .enabled()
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
    if let Some(utc) = utc {
        core.device_utc = Some(Timed::new(utc, at));
    }
    core.reevaluate_flight_data(at);
    if utc.is_some() {
        core.update_solar_position(at);
    }
    let mut effects = Vec::new();
    let changes = core.traffic.expire(at);
    if let Some(delta) = core.traffic.published_delta(changes, &core.flarmnet, at) {
        effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
    }
    if core.external_devices.update_connection_status(at) {
        effects.push(Effect::emit(core.external_devices.as_topic()));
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

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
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
        device.connection_activity.changed(self.state, at);
        Update::empty()
    }
}

/// A fix of the GNSS receiver of the phone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InternalGps {
    pub fix: Fix,
    /// The radius around the position that contains the true position with a probability of 68 %, or
    /// `None` when it is not known.
    pub accuracy: Option<Length>,
    /// The satellites that the receiver used, or `None` when they are not known.
    pub satellites: Option<UsedSatellites>,
    /// Whether another app supplied the position. `None` means that this is not known.
    ///
    /// The IGC log uses only a fix with `Some(false)`. Navigation uses all fixes.
    pub is_mock: Option<bool>,
    /// The time of the measurement, on the clock of [`PressureSample::measured_at`]. `None` means that
    /// this is not known.
    ///
    /// The IGC log uses only a fix with this time. Navigation uses all fixes.
    pub measured_at: Option<Duration>,
}

impl InternalGps {
    /// Creates a fix without the values that only the IGC log needs.
    pub fn new(fix: Fix) -> Self {
        Self {
            fix,
            accuracy: None,
            satellites: None,
            is_mock: None,
            measured_at: None,
        }
    }
}

impl Sealed for InternalGps {}

impl Input for InternalGps {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        core.apply_fix(self.fix, at);
        core.observe_igc_internal_gnss(&self, at);
        Update::empty()
    }
}

/// The WeGlide Live reports of one server response.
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
        // A response can arrive after the pilot turned WeGlide Live traffic off.
        if !core.settings.ogn_traffic {
            return Update::empty();
        }
        let mut changes = TrafficChanges::default();
        for report in self.reports {
            let id = TrafficTargetId::from(report.radio_id);
            core.traffic
                .observe_ogn(report, self.server_utc, at, &mut changes);
            core.update_recent_names(|recent| recent == id);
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
        let gps = core.gps.published();
        if gps.is_none_or(|gps| gps.position != self.position) {
            return Update::empty();
        }
        core.terrain_elevation = self
            .meters
            .filter(|meters| meters.is_finite())
            .map(|meters| (self.position, meters));
        Update::empty()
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
/// pilots, the traffic records, the values of the day, the installed data, the open task, and the
/// targets. The actions of the pilot in the task and the removed engine runs belong to the flight. The
/// new core has no external devices, and its time starts at zero. A running water dump continues.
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
/// [`CopySetup`], the new core keeps the external devices and the removed engine runs. A water dump
/// continues only if it has run since time zero. A later dump ends, and the water is the amount from
/// before it.
///
/// The next point of the task is its start. [`RestoreTaskActions`] brings the actions of the pilot back
/// after the run.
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
        copy.removed_engine_runs = core.removed_engine_runs.clone();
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
        let pilots = self.pilots.clone();
        let records = self.traffic.records().clone();
        let mut copy = Self::with_stored_state(settings, aircraft, pilots, records, airspace);
        copy.glide_performance = self.glide_performance.clone();
        copy.load = self.load;
        copy.apply_glide_performance();
        copy.qnh = self.qnh;
        copy.waypoints = self.waypoints.clone();
        copy.waypoint_generation = self.waypoint_generation;
        copy.flarmnet = self.flarmnet.clone();
        for recent in self.recent_targets.iter().rev() {
            copy.remember_target(recent.target.clone());
        }
        copy.pinned_targets = self.pinned_targets.without_reports();
        copy.task.restore(crate::Tasks {
            open: self.task.route().clone(),
            others: Vec::new(),
            at_takeoff: None,
        });
        copy.navigation_target = self.navigation_target.clone();
        copy.stop_task_navigation_without_next_point();
        copy
    }
}
