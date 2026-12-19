use crate::climb::Velocity;
use crate::connection::ExternalDeviceId;
use crate::effect::Effect;
use crate::external_device::{ExternalDevices, InvalidExternalDeviceOrder, UnknownExternalDevice};
use crate::fix::{Fix, FixTime, UtcInstant, UtcTime};
use crate::input::{
    AddExternalDevice, Bytes, ChangeSetting, ConnectionChanged, DeleteExternalDevice,
    EditExternalDevice, GetAirspaceSnapshot, Input, InternalGps, ReorderExternalDevices, SetBugs,
    SetEnergyCompensation, SetExternalDeviceEnabled, SetFlarmPositionCorrection, SetMacCready,
    SetQnh, SetTankWater, SetWater, SetWaterDump, Start, Tick, Update, UtcTick,
};
use crate::ownship::{
    DomainState, GpsCandidate, GpsSnapshot, SourceId, Timed, select_gps_candidate,
    select_pressure_altitude_candidate, select_true_airspeed_candidate,
};
use crate::sensor_fusion::{FusionInputs, SensorFusion};
use crate::settings::{Settings, SettingsSnapshot};
use crate::time::Timestamp;
use crate::topic::{DerivedInstruments, Instruments, SpeedInstrument, Topic};
use crate::traffic::{
    FlarmCorrection, TrafficChanges, TrafficMotion, TrafficState, TrafficTargetId, TrafficUpdate,
    target_from_pflaa,
};
use crate::{
    AddAircraft, AddAircraftConfiguration, AddAircraftError, AddConfigurationError, ChangeAircraft,
    ChangeAircraftError, RemoveAircraft, RemoveAircraftConfiguration, RemoveAircraftError,
    RemoveConfigurationError, SelectAircraft, UnknownAircraft,
};
use crate::{
    AircraftConfigurationId, AircraftId, AircraftProfiles, AirspaceSnapshot, AirspaceState,
    ReplaceAirspaceCatalog,
};
use crate::{ChangeLoad, ChangePilot, Load, PilotId, Pilots, TakeoffMass, UnknownPilot};
use crate::{GlidePerformance, Qnh, ReplaceFlarmnetDatabase, ValuesOfTheDay};
use std::sync::Arc;
use updraft_egm96::ellipsoidal_to_msl;
use updraft_flarmnet::FlarmnetDatabase;
use updraft_nmea::{GgaFixQuality, Message, PflalContent, PositioningMode, RmcStatus};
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
    solar_position: Option<crate::SolarPositionInstruments>,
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
            navigation_target: None,
            navigation_elevation: None,
            navigation_report: None,
            navigation_at: Timestamp::default(),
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
        }
    }

    /// Applies one input and returns the work it requires.
    ///
    /// `at` is supplied by the shell rather than read, which is what keeps
    /// the core deterministic.
    pub fn apply<I: Input>(&mut self, input: I, at: Timestamp) -> Update<I::Response> {
        let before_task = self.task.snapshot();
        let before_recents = self.recent_targets.clone();
        let before_pins = self.pinned_targets();
        let before = self.navigation();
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
        let after = self.navigation();
        if before != after {
            update.effects.push(Effect::Emit(Topic::Navigation(after)));
        }
        self.pinned_targets
            .update_reports(&self.traffic, &self.flarmnet, at);
        if before_recents != self.recent_targets {
            update.effects.push(Effect::Emit(Topic::RecentTargets(
                self.recent_targets.clone(),
            )));
        }
        if before_task != self.task.snapshot() {
            update
                .effects
                .push(Effect::Emit(Topic::Task(self.task.snapshot())));
        }
        let after_pins = self.pinned_targets();
        if before_pins != after_pins {
            update
                .effects
                .push(Effect::Emit(Topic::PinnedTargets(after_pins)));
        }
        if before_question != self.flight_boundary_question {
            let topic = Topic::FlightBoundaryQuestion(self.flight_boundary_question);
            update.effects.push(Effect::Emit(topic));
        }
        update.effects.extend(self.recording_effects());
        update.effects.extend(self.persist_values_of_the_day());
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

    fn recording_effects(&mut self) -> Vec<Effect> {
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
                wind,
            };
            effects.push(match fix.starts_recording {
                true => Effect::StartRecording(sample),
                false => Effect::RecordSample(sample),
            });
            // The terrain elevation can belong to an earlier fix, because
            // the shell samples it after the core publishes a position.
            let terrain_elevation = self.terrain_elevation.map(|(_, meters)| meters);
            let sample = crate::TrailSample::new(&sample, terrain_elevation);
            let recording_start = fix.recording_start.unix_milliseconds();
            self.trail = Some(crate::Trail::new(self.trail, recording_start, sample));
            effects.push(Effect::emit(Topic::Trail(self.trail)));
            if fix.starts_recording {
                self.contest = Some(crate::Contest::calculating(fix.recording_start));
                effects.push(Effect::emit(Topic::Contest(self.contest.clone())));
            }
        }
        effects
    }

    fn pinned_targets(&self) -> Vec<crate::PinnedTarget> {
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
            Topic::Contest(self.contest.clone()),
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
        let Some(instant) = time::OffsetDateTime::from_unix_timestamp(unix_seconds).ok() else {
            self.solar_position = None;
            return;
        };
        self.solar_position = updraft_sun::solar_position(selected.value.position, instant)
            .ok()
            .map(|position| crate::SolarPositionInstruments {
                azimuth_degrees: position.azimuth().as_degrees(),
                elevation_degrees: position.elevation().as_degrees(),
                stale: matches!(self.gps, DomainState::LastKnown(_)),
            });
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
        Instruments {
            gps,
            pressure_altitude: self.pressure_altitude.published(),
            true_airspeed: self.true_airspeed.published(),
            derived,
            terrain_elevation,
            altitude_agl,
            solar_position: self.solar_position,
        }
    }
}

impl Input for GetAirspaceSnapshot {
    type Response = AirspaceSnapshot;

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.airspace.snapshot())
    }
}

impl Input for ReplaceAirspaceCatalog {
    type Response = ();

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<Self::Response> {
        let status = core.airspace.replace(self.0);
        Update::effects(vec![Effect::emit(Topic::Airspace(status))])
    }
}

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

impl Input for Tick {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        apply_tick(core, at, None)
    }
}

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

impl Input for Bytes {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        Update::effects(core.decode(self.device_id, &self.data, at))
    }
}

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

impl Input for InternalGps {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        Update::effects(core.apply_fix(self.fix, at))
    }
}

impl Input for crate::OgnTraffic {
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

impl Input for ChangeSetting {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let previous = core.settings;
        let mut traffic_changes = TrafficChanges::default();
        match self {
            Self::Locale { locale } => core.settings.locale = Some(locale),
            Self::Units { units } => core.settings.units = units,
            Self::ArrivalReserve { reserve } => core.settings.arrival_reserve = reserve,
            Self::ClimbAverageMethod { method } => core.settings.climb_average_method = method,
            Self::HillshadeDirection { direction } => core.settings.hillshade_direction = direction,
            Self::TrailColorMode { mode } => core.settings.trail_color_mode = mode,
            Self::TrailLength { length } => core.settings.trail_length = length,
            Self::TrailDriftCompensation { enabled } => {
                core.settings.trail_drift_compensation = enabled;
            }
            Self::RelativeAltitudeDistance { distance } => {
                core.settings.relative_altitude_distance = distance;
            }
            Self::TrafficTrailMode { mode } => core.settings.traffic_trail_mode = mode,
            Self::OgnTraffic { enabled } => {
                core.settings.ogn_traffic = enabled;
                if !enabled {
                    traffic_changes = core.traffic.remove_ogn_targets();
                }
            }
            Self::OwnshipDeadReckoning { enabled } => {
                core.settings.ownship_dead_reckoning = enabled;
            }
            Self::DebugRecording { enabled } => core.settings.debug_recording = enabled,
        }
        if core.settings == previous {
            return Update::empty();
        }
        let mut effects = vec![
            Effect::emit(core.settings.as_topic()),
            Effect::persist_settings(core.settings_snapshot()),
        ];
        let delta = core
            .traffic
            .published_delta(traffic_changes, &core.flarmnet, at);
        if let Some(delta) = delta {
            effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
        }
        Update::effects(effects)
    }
}

impl Input for AddAircraft {
    type Response = Result<(), AddAircraftError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.add(self.aircraft, self.fly) {
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

impl Input for AddAircraftConfiguration {
    type Response = Result<(), AddConfigurationError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        let Self {
            aircraft_id,
            configuration_id,
            name,
            source,
        } = self;
        match aircraft.add_configuration(aircraft_id, configuration_id, name, source) {
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

impl Input for SelectAircraft {
    type Response = Result<(), UnknownAircraft>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.select(self.aircraft_id, self.configuration_id) {
            Ok(()) if aircraft == core.aircraft => Update::empty().with_response(Ok(())),
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

impl Input for ChangeAircraft {
    type Response = Result<(), ChangeAircraftError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.change(self.aircraft_id, self.change) {
            Ok(()) if aircraft == core.aircraft => Update::empty().with_response(Ok(())),
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

impl Input for RemoveAircraft {
    type Response = Result<(), RemoveAircraftError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.remove(self.aircraft_id) {
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

impl Input for RemoveAircraftConfiguration {
    type Response = Result<(), RemoveConfigurationError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.remove_configuration(self.aircraft_id, self.configuration_id) {
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

impl Input for ChangePilot {
    type Response = Result<(), UnknownPilot>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut pilots = core.pilots.clone();
        if let Err(error) = pilots.change(self.pilot_id, self.change) {
            return Update::empty().with_response(Err(error));
        }
        if pilots == core.pilots {
            return Update::empty().with_response(Ok(()));
        }
        let mut effects = vec![
            Effect::emit(Topic::Pilots(pilots.clone())),
            Effect::PersistPilots(pilots.clone()),
        ];
        effects.extend(core.change_glide_performance(|core| core.pilots = pilots));
        Update::effects(effects).with_response(Ok(()))
    }
}

fn replace_aircraft(core: &mut Core, aircraft: AircraftProfiles) -> Update<()> {
    let mut effects = vec![
        Effect::emit(Topic::Aircraft(aircraft.published())),
        Effect::PersistAircraft(aircraft.clone()),
    ];
    effects.extend(core.change_glide_performance(|core| {
        if aircraft.active_aircraft_id() != core.aircraft.active_aircraft_id() {
            core.water_dumped_until = None;
        }
        core.aircraft = aircraft;
    }));
    Update::effects(effects)
}

impl Input for SetFlarmPositionCorrection {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        if core.settings.flarm_position_correction == self.enabled {
            return Update::empty();
        }
        core.settings.flarm_position_correction = self.enabled;
        core.traffic.reset_position_epochs(None);
        let mut effects = vec![
            Effect::emit(core.settings.as_topic()),
            Effect::persist_settings(core.settings_snapshot()),
        ];
        let changes = core.traffic.reset_climb();
        if let Some(delta) = core.traffic.published_delta(changes, &core.flarmnet, at) {
            effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
        }
        Update::effects(effects)
    }
}

impl Input for SetEnergyCompensation {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        if core.settings.energy_compensation == self.enabled {
            return Update::empty();
        }
        core.settings.energy_compensation = self.enabled;
        let mut effects = vec![
            Effect::emit(core.settings.as_topic()),
            Effect::persist_settings(core.settings_snapshot()),
        ];
        let changes = core.traffic.reset_climb();
        if let Some(delta) = core.traffic.published_delta(changes, &core.flarmnet, at) {
            effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
        }
        Update::effects(effects)
    }
}

impl Input for SetMacCready {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.glide_performance.mac_cready = self.mac_cready;
        }))
    }
}

impl Input for SetBugs {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.glide_performance.bugs = self.bugs;
        }))
    }
}

impl Input for ChangeLoad {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.load = core.load.with(self.change, core.pilots.active());
        }))
    }
}

impl Input for SetWater {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let tanks = core.aircraft.active_water_tanks();
        Update::effects(core.change_glide_performance(|core| {
            core.glide_performance.water = self.start.with_total(self.total, &tanks);
        }))
    }
}

impl Input for SetTankWater {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.glide_performance.water.set(&self.tank, self.amount);
        }))
    }
}

impl Input for SetWaterDump {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.water_dumped_until = match self.running {
                true => core.water_dumped_until.or(Some(at)),
                false => None,
            };
        }))
    }
}

impl Input for SetQnh {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        if core.qnh == self.qnh {
            return Update::empty();
        }
        core.qnh = self.qnh;
        Update::effects(vec![Effect::emit(Topic::Qnh(self.qnh))])
    }
}

impl Input for AddExternalDevice {
    type Response = ExternalDeviceId;

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<Self::Response> {
        let device_id = core.external_devices.add(self.spec.clone());
        let mut effects = vec![Effect::open(device_id, self.spec)];
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(device_id)
    }
}

impl Input for DeleteExternalDevice {
    type Response = Result<(), UnknownExternalDevice>;

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let before = core.instruments();
        let Some(device) = core.external_devices.remove(self.device_id) else {
            return Update::empty().with_response(Err(UnknownExternalDevice {
                device_id: self.device_id,
            }));
        };
        let mut effects = Vec::new();
        if device.config.enabled {
            effects.push(Effect::close(self.device_id));
        }
        core.reselect_after_source_reset(SourceId::External(self.device_id), at);
        let after = core.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(Ok(()))
    }
}

impl Input for ReorderExternalDevices {
    type Response = Result<(), InvalidExternalDeviceOrder>;

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let before = core.instruments();
        match core.external_devices.reorder(&self.order) {
            Ok(false) => return Update::empty().with_response(Ok(())),
            Ok(true) => {}
            Err(error) => return Update::empty().with_response(Err(error)),
        }
        core.reevaluate_flight_data(at);

        let mut effects = Vec::new();
        let after = core.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(Ok(()))
    }
}

impl Input for EditExternalDevice {
    type Response = Result<(), UnknownExternalDevice>;

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let before = core.instruments();
        let Some(device) = core.external_devices.get_mut(self.device_id) else {
            return Update::empty().with_response(Err(UnknownExternalDevice {
                device_id: self.device_id,
            }));
        };
        if device.config.spec == self.spec {
            return Update::empty().with_response(Ok(()));
        }
        let enabled = device.config.enabled;
        device.config.spec = self.spec.clone();
        device.reset_runtime();
        core.traffic.reset_position_epochs(Some(self.device_id));

        let mut effects = Vec::new();
        if enabled {
            effects.push(Effect::close(self.device_id));
            effects.push(Effect::open(self.device_id, self.spec));
        }
        core.reselect_after_source_reset(SourceId::External(self.device_id), at);
        let after = core.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(Ok(()))
    }
}

impl Input for SetExternalDeviceEnabled {
    type Response = Result<(), UnknownExternalDevice>;

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let before = core.instruments();
        let Some(device) = core.external_devices.get_mut(self.device_id) else {
            return Update::empty().with_response(Err(UnknownExternalDevice {
                device_id: self.device_id,
            }));
        };
        if device.config.enabled == self.enabled {
            return Update::empty().with_response(Ok(()));
        }
        device.config.enabled = self.enabled;
        device.reset_runtime();
        core.traffic.reset_position_epochs(Some(self.device_id));
        let spec = device.config.spec.clone();

        let mut effects = if self.enabled {
            vec![Effect::open(self.device_id, spec)]
        } else {
            vec![Effect::close(self.device_id)]
        };
        core.reselect_after_source_reset(SourceId::External(self.device_id), at);
        let after = core.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(Ok(()))
    }
}

impl Input for crate::ReplaceWaypointCatalog {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.waypoints = self.0;
        core.waypoint_generation += 1;
        let status = core.waypoints.status(core.waypoint_generation);
        Update::effects(vec![Effect::emit(Topic::Waypoints(status))])
    }
}

impl Input for crate::GetFlarmnetDatabase {
    type Response = Arc<FlarmnetDatabase>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.flarmnet.clone())
    }
}

impl Input for crate::GetWaypointCatalog {
    type Response = Arc<crate::WaypointCatalog>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.waypoints.clone())
    }
}

impl Input for crate::GetWaypointSnapshot {
    type Response = crate::WaypointSnapshot;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(crate::WaypointSnapshot {
            generation: core.waypoint_generation,
            catalog: core.waypoints.clone(),
        })
    }
}

impl Input for crate::GetGlideSnapshot {
    type Response = crate::GlideSnapshot;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.glide_snapshot())
    }
}

impl Input for crate::TerrainElevation {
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

impl Input for ReplaceFlarmnetDatabase {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        let before = core.traffic.published_targets(&core.flarmnet, at);
        core.flarmnet = self.0;
        let after = core.traffic.published_targets(&core.flarmnet, at);
        if before == after {
            return Update::empty();
        }
        let topic = Topic::Traffic(TrafficUpdate::Snapshot(after));
        Update::effects(vec![Effect::emit(topic)])
    }
}

impl Core {
    /// Persists the values of the day after a change, and regularly so that
    /// the stored time stays current.
    fn persist_values_of_the_day(&mut self) -> Option<Effect> {
        let values = ValuesOfTheDay {
            last_ran: self.device_utc?.value,
            glide_performance: self.glide_performance.clone(),
            qnh: self.qnh,
            load: self.load,
        };
        if let Some(persisted) = &self.persisted_values_of_the_day
            && !values.must_replace(persisted)
        {
            return None;
        }
        self.persisted_values_of_the_day = Some(values.clone());
        Some(Effect::PersistValuesOfTheDay(values))
    }

    /// Runs a change of the glide performance, the load, the pilot, or the aircraft, and
    /// returns the topics that it changed.
    fn change_glide_performance(&mut self, change: impl FnOnce(&mut Self)) -> Vec<Effect> {
        let topic = self.glide_performance_topic();
        let load = self.load_topic();
        let instruments = self.instruments();
        change(self);
        self.apply_glide_performance();
        let mut effects = Vec::new();
        let changed = self.load_topic();
        if changed != load {
            effects.push(Effect::emit(changed));
        }
        let changed = self.glide_performance_topic();
        if changed != topic {
            effects.push(Effect::emit(changed));
        }
        let changed = self.instruments();
        if changed != instruments {
            effects.push(Effect::emit(changed.as_topic()));
        }
        effects
    }

    /// Reduces the water by the running dump up to `at`, and returns the topics that
    /// it changed.
    ///
    /// The water changes in steps of full seconds, so that the core does not publish
    /// and persist it at each tick.
    fn dump_water(&mut self, at: Timestamp) -> Vec<Effect> {
        let Some(dumped_until) = self.water_dumped_until else {
            return Vec::new();
        };
        let seconds = at.saturating_since(dumped_until).as_secs();
        if seconds == 0 {
            return Vec::new();
        }
        self.change_glide_performance(|core| {
            let until = dumped_until.as_millis() + seconds * 1_000;
            core.water_dumped_until = Some(Timestamp::from_millis(until));
            let tanks = core.aircraft.active_water_tanks();
            let water = &mut core.glide_performance.water;
            *water = water.after_dump(seconds as f64, &tanks);
        })
    }

    /// Reduces the water to the tanks of the active configuration and the load to the
    /// active aircraft, ends a dump without water to dump, and updates the polar.
    ///
    /// Each change of the aircraft, the pilot, the load, the water, or the bugs needs this
    /// call. The stored polar is otherwise out of date.
    fn apply_glide_performance(&mut self) {
        let tanks = self.aircraft.active_water_tanks();
        let water = &mut self.glide_performance.water;
        *water = water.reduced_to_fit(&tanks);
        self.load = self.load.reduced_to_fit(&self.aircraft);
        if water.remaining_dump_seconds(&tanks).unwrap_or_default() == 0. {
            self.water_dumped_until = None;
        }
        let takeoff_mass = self.takeoff_mass().map(|mass| mass.total());
        let performance = &self.glide_performance;
        self.glide_polar = performance.glide_polar(&self.aircraft, takeoff_mass);
        self.sensor_fusion.polar_changed(self.glide_polar.as_ref());
    }

    fn glide_performance_topic(&self) -> Topic {
        let performance = &self.glide_performance;
        let dump_running = self.water_dumped_until.is_some();
        Topic::GlidePerformance(performance.published(
            &self.aircraft,
            self.takeoff_mass().map(|mass| mass.total()),
            dump_running,
        ))
    }

    fn load_topic(&self) -> Topic {
        Topic::Load(self.load.published(self.takeoff_mass()))
    }

    fn takeoff_mass(&self) -> Option<TakeoffMass> {
        TakeoffMass::new(
            &self.aircraft,
            self.pilots.active(),
            &self.load,
            &self.glide_performance.water,
        )
    }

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

    fn task_navigation(&self) -> crate::Navigation {
        let mut navigation = crate::Navigation::new(
            self.task
                .target()
                .cloned()
                .unwrap_or(crate::NavigationTarget::Task),
            &self.glide_snapshot(),
            None,
            None,
            self.navigation_at,
        );
        navigation.target = crate::NavigationTarget::Task;
        navigation
    }

    fn navigation(&self) -> Option<crate::Navigation> {
        if self.navigation_target == Some(crate::NavigationTarget::Task) {
            return Some(self.task_navigation());
        }

        self.navigation_target.clone().map(|target| {
            let mut navigation = crate::Navigation::new(
                target,
                &self.glide_snapshot(),
                self.navigation_elevation,
                self.navigation_report.as_ref(),
                self.navigation_at,
            );
            navigation.resolve_traffic_name(&self.flarmnet);
            navigation
        })
    }
}

impl Input for crate::SetNavigationTarget {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        if let Some(target) = &self.0
            && let Err(error) = target.validate()
        {
            return Update::empty().with_response(Err(error));
        }
        if self.0 == Some(crate::NavigationTarget::Task) && core.task.route().points.len() < 2 {
            return Update::empty().with_response(Err("A task needs two points"));
        }
        if core.navigation_target != self.0 {
            core.navigation_elevation = None;
            core.navigation_report = None;
        }
        if let Some(target) = &self.0 {
            core.remember_target(target.clone());
        }
        core.navigation_target = self.0;
        Update::empty().with_response(Ok(()))
    }
}

#[cfg(test)]
#[path = "core_tests/mod.rs"]
mod tests;

impl Input for crate::NavigationElevation {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        if let Some(target @ crate::NavigationTarget::MapPosition { .. }) = &core.navigation_target
            && target.position() == Some(self.position)
        {
            core.navigation_elevation = self.meters.filter(|meters| meters.is_finite());
        }
        Update::empty()
    }
}

impl Input for crate::PinTarget {
    type Response = Result<Vec<crate::SavedPinnedTarget>, &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.pinned_targets.pin(self.0))
    }
}

impl Input for crate::UnpinTarget {
    type Response = Result<Vec<crate::SavedPinnedTarget>, &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        if let Some(target) = core.pinned_targets.target(self.0) {
            core.remember_target(target);
        }
        Update::empty().with_response(Ok(core.pinned_targets.unpin(self.0)))
    }
}

impl Input for crate::RestorePinnedTargets {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.pinned_targets.restore(self.0))
    }
}

impl Input for crate::PinnedTargetElevation {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.pinned_targets.set_elevation(self);
        Update::empty()
    }
}

impl Core {
    fn remember_target(&mut self, target: crate::NavigationTarget) {
        if target == crate::NavigationTarget::Task {
            return;
        }
        self.recent_targets.retain(|other| !other.matches(&target));
        self.recent_targets.insert(0, target);
        self.recent_targets.truncate(30);
    }
}
impl Input for crate::GetRecentTargets {
    type Response = Vec<crate::NavigationTarget>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.recent_targets.clone())
    }
}
impl Input for crate::RestoreRecentTargets {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        for target in &self.0 {
            if let Err(error) = target.validate() {
                return Update::empty().with_response(Err(error));
            }
        }
        core.recent_targets.clear();
        for target in self.0.into_iter().rev() {
            core.remember_target(target);
        }
        Update::empty().with_response(Ok(()))
    }
}

impl Input for crate::GetTask {
    type Response = crate::PublishedTask;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.task.snapshot())
    }
}
impl Input for crate::RestoreTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let response = core.task.restore(self.0);
        core.stop_task_navigation_below_two_points();
        Update::empty().with_response(response)
    }
}
impl Input for crate::ChangeTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let select = matches!(self.0, crate::TaskCommand::Select { .. });
        if let Err(error) = core.task.change(self.0) {
            return Update::empty().with_response(Err(error));
        }
        if select {
            core.navigation_target = Some(crate::NavigationTarget::Task);
        }
        core.stop_task_navigation_below_two_points();
        Update::empty().with_response(Ok(()))
    }
}

impl Input for crate::GetNavigationTarget {
    type Response = Option<crate::NavigationTarget>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.navigation_target.clone())
    }
}

impl Core {
    /// Clears the navigation target when it is the task and the route has
    /// fewer than two points. Other navigation targets stay.
    fn stop_task_navigation_below_two_points(&mut self) {
        let follows_task = self.navigation_target == Some(crate::NavigationTarget::Task);
        if follows_task && self.task.route().points.len() < 2 {
            self.navigation_target = None;
        }
    }

    fn update_task(&mut self) {
        let DomainState::Current(fix) = self.gps else {
            return;
        };
        if self.task_fix.is_some_and(|previous| {
            previous.source == fix.source
                && previous.ingested_at == fix.ingested_at
                && previous.value.position == fix.value.position
        }) {
            return;
        }
        self.observe_task_fix(fix);
    }

    /// The fix UTC, or the device UTC without a fix time. A fix time of day
    /// takes its date from the device UTC.
    fn fix_utc(&self, fix: crate::ownship::Selected<GpsSnapshot>) -> Option<UtcInstant> {
        let utc = fix
            .value
            .fix_time
            .and_then(|time| match time.value {
                crate::FixTime::UtcInstant(utc) => Some(
                    utc.saturating_add(fix.ingested_at.saturating_since(time.ingested_at))
                        .unix_milliseconds(),
                ),
                _ => None,
            })
            .or_else(|| {
                self.device_utc.map(|utc| {
                    utc.value
                        .saturating_add(fix.ingested_at.saturating_since(utc.ingested_at))
                        .unix_milliseconds()
                })
            });
        let time_of_day = fix.value.fix_time.and_then(|time| match time.value {
            crate::FixTime::UtcTimeOfDay(time) => Some(time),
            _ => None,
        });
        let utc = match (utc, time_of_day) {
            (Some(reference), Some(time)) => Some(
                UtcInstant::from_unix_milliseconds(reference)
                    .nearest_with_time_of_day(time)
                    .unix_milliseconds(),
            ),
            _ => utc,
        };
        utc.map(UtcInstant::from_unix_milliseconds)
    }

    /// Opens the question unless a question is open already.
    fn ask(&mut self, question: crate::FlightBoundaryQuestion) {
        self.flight_boundary_question.get_or_insert(question);
    }

    fn observe_task_fix(&mut self, fix: crate::ownship::Selected<GpsSnapshot>) {
        if self.task_fix == Some(fix) {
            return;
        }
        self.task_fix = Some(fix);
        let Some(utc) = self.fix_utc(fix) else {
            return;
        };
        let shell_utc = self.device_utc.map(|shell_utc| {
            shell_utc
                .value
                .saturating_add(fix.ingested_at.saturating_since(shell_utc.ingested_at))
        });
        let observation = self.recorder.observe(utc, fix.value.position, shell_utc);
        if observation.shell_gap_exceeded {
            self.sensor_fusion.reset();
        }
        if let Some(milliseconds) = observation.fix_utc_jump {
            self.ask(crate::FlightBoundaryQuestion::FixUtcJump { milliseconds });
        }
        let Some(starts_recording) = observation.starts_recording else {
            return;
        };
        if starts_recording {
            self.flight_boundary_question = None;
            self.task.start_recording();
        }
        if self.task.observe(fix.value.position, utc)
            && self.navigation_target == Some(crate::NavigationTarget::Task)
        {
            self.navigation_target = None;
        }
    }
}

impl Input for crate::RestoreNavigationTarget {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let target = self.0.filter(|target| {
            *target != crate::NavigationTarget::Task || core.task.target().is_some()
        });
        crate::SetNavigationTarget(target).apply_to(core, at)
    }
}
impl Input for crate::RestoreRecording {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let (Some(first), Some(last), Some(stored_utc)) =
            (self.samples.first(), self.samples.last(), self.stored_utc)
        else {
            return Update::empty();
        };
        if !core
            .recorder
            .restore(first.sample.utc, last.sample.utc, stored_utc, self.utc)
        {
            return Update::effects(vec![Effect::DiscardRecording]);
        }
        core.task
            .restore_recording(self.samples.iter().map(|stored| &stored.sample));
        let recording_start = first.sample.utc.unix_milliseconds();
        core.trail = self.samples.iter().fold(None, |trail, stored| {
            let sample = crate::TrailSample::new(&stored.sample, stored.terrain_elevation_meters);
            Some(crate::Trail::new(trail, recording_start, sample))
        });
        core.contest = Some(crate::Contest::calculating(first.sample.utc));
        if let Some(wind) = last.sample.wind {
            core.sensor_fusion.restore_wind(wind);
        }
        core.position_jump_check
            .observe(last.sample.utc, last.sample.position);
        Update::empty()
    }
}
impl Input for crate::ContestCalculated {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let recording_start = self.recording_start.unix_milliseconds();
        let Some(contest) = core
            .contest
            .as_mut()
            .filter(|contest| contest.recording_start == recording_start)
        else {
            return Update::empty();
        };
        let result = Some(Box::new(self.result));
        if contest.result == result {
            return Update::empty();
        }
        contest.result = result;
        Update::effects(vec![Effect::emit(Topic::Contest(core.contest.clone()))])
    }
}
impl Input for crate::RestoreValuesOfTheDay {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        if self.values.survive_a_start_at(self.utc) {
            core.glide_performance = self.values.glide_performance;
            core.qnh = self.values.qnh;
            core.load = self.values.load;
            core.apply_glide_performance();
        }
        Update::empty()
    }
}
impl Input for crate::StartNewFlight {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.flight_boundary_question = None;
        core.recorder.start_new_flight();
        let mut effects = Vec::new();
        if core.qnh != Qnh::default() {
            core.qnh = Qnh::default();
            effects.push(Effect::emit(Topic::Qnh(core.qnh)));
        }
        effects.extend(core.change_glide_performance(|core| {
            core.sensor_fusion.reset();
            core.glide_performance = GlidePerformance::default();
            core.load = Load::default();
        }));
        Update::effects(effects)
    }
}
impl Input for crate::ContinueFlight {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.flight_boundary_question = None;
        Update::empty()
    }
}
impl Input for crate::SetTaskSaveFailed {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.task_save_failed = self.0;
        Update {
            response: (),
            effects: vec![Effect::Emit(Topic::TaskSaveFailed(self.0))],
        }
    }
}
impl Input for crate::CopySetup {
    type Response = Core;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Core> {
        let settings = SettingsSnapshot {
            settings: core.settings,
            external_devices: Vec::new(),
        };
        let aircraft = core.aircraft.clone();
        let airspace = core.airspace.clone();
        let mut copy = Core::with_stored_state(settings, aircraft, core.pilots.clone(), airspace);
        copy.glide_performance = core.glide_performance.clone();
        copy.load = core.load;
        copy.water_dumped_until = core.water_dumped_until.map(|_| Timestamp::default());
        copy.apply_glide_performance();
        copy.qnh = core.qnh;
        copy.waypoints = core.waypoints.clone();
        copy.waypoint_generation = core.waypoint_generation;
        copy.flarmnet = core.flarmnet.clone();
        copy.recent_targets = core.recent_targets.clone();
        let pins = copy.pinned_targets.restore(core.pinned_targets.saved());
        pins.expect("the saved pins of a core should be valid");
        let task = copy.task.restore(core.task.route().clone());
        task.expect("the task route of a core should be valid");
        copy.navigation_target = core.navigation_target.clone();
        copy.stop_task_navigation_below_two_points();
        Update::empty().with_response(copy)
    }
}
impl Input for crate::GetAircraft {
    type Response = AircraftProfiles;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<AircraftProfiles> {
        Update::empty().with_response(core.aircraft.clone())
    }
}
