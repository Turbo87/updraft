use updraft_core::{
    ConnectionSpec, Core, Effect, ExternalDeviceConfig, ExternalDeviceId, Settings,
    SettingsSnapshot, Topic,
};

pub const EXTERNAL_DEVICE_ID_FILTER: (&str, &str) =
    (r"ExternalDeviceId\(\d+\)", "ExternalDeviceId([ID])");

/// Rounds to a quantity-appropriate precision so snapshots record real
/// behaviour changes and not last-bit float differences.
pub fn describe(effect: &Effect) -> String {
    fn number(value: Option<f64>, decimals: usize) -> String {
        value.map_or_else(|| "none".to_owned(), |v| format!("{v:.decimals$}"))
    }

    match effect {
        Effect::Emit(Topic::TaskSaveFailed(failed)) => format!("task save failed {failed}"),
        Effect::Emit(Topic::TaskValues(values)) => format!("task values {values:?}"),
        Effect::Emit(Topic::DetectedStart(start)) => format!("detected start {start:?}"),
        Effect::Emit(Topic::Task(task)) => format!("task {task:?}"),
        Effect::Emit(Topic::OtherTasks(tasks)) => format!("other tasks {tasks:?}"),
        Effect::Emit(Topic::FlightBoundaryQuestion(question)) => {
            format!("flight boundary question {question:?}")
        }
        Effect::Emit(Topic::RecentTargets(targets)) => format!("recent targets {targets:?}"),
        Effect::Emit(Topic::PinnedTargets(pins)) => format!("emit pinned targets {pins:?}"),
        Effect::Emit(Topic::Navigation(value)) => format!("navigation {value:?}"),
        Effect::Emit(Topic::Instruments(instruments)) => {
            let position = instruments.gps.map_or_else(
                || "none".to_owned(),
                |gps| {
                    format!(
                        "{:.5},{:.5}",
                        gps.position.latitude_degrees, gps.position.longitude_degrees
                    )
                },
            );

            format!(
                "instruments pos={position} track={} gs={} alt={}",
                number(instruments.gps.and_then(|gps| gps.track_degrees), 2),
                number(
                    instruments
                        .gps
                        .and_then(|gps| gps.ground_speed_meters_per_second),
                    2
                ),
                number(instruments.gps.and_then(|gps| gps.altitude_meters), 1),
            )
        }
        Effect::Emit(Topic::Pilots(pilots)) => format!("emit pilots {pilots:?}"),
        Effect::Emit(Topic::Aircraft(aircraft)) => format!("emit aircraft {aircraft:?}"),
        Effect::Emit(Topic::Settings(settings)) => format!("settings {settings:?}"),
        Effect::Emit(Topic::Qnh(qnh)) => format!("QNH {qnh:?}"),
        Effect::Emit(Topic::GlidePerformance(performance)) => {
            format!("glide performance {performance:?}")
        }
        Effect::Emit(Topic::Load(load)) => format!("load {load:?}"),
        Effect::Emit(Topic::ExternalDevices(devices)) => {
            format!("external devices {devices:?}")
        }
        Effect::Emit(Topic::Waypoints(status)) => format!("waypoints {status:?}"),
        Effect::Emit(Topic::Airspace(status)) => format!("airspace {status:?}"),
        Effect::Emit(Topic::Traffic(update)) => format!("traffic {update:?}"),
        Effect::Emit(Topic::TrafficRecords(records)) => format!("traffic records {records:?}"),
        Effect::Emit(Topic::Trail(trail)) => {
            let utc = trail.map(|trail| trail.sample.unix_milliseconds);
            format!("trail {utc:?}")
        }
        Effect::Emit(Topic::TrailEngineRuns(runs)) => format!("trail engine runs {runs:?}"),
        Effect::Emit(Topic::RemovedEngineRuns(runs)) => format!("removed engine runs {runs:?}"),
        Effect::Emit(Topic::FlightState(state)) => format!("flight state {state:?}"),
        Effect::Emit(Topic::Contest(contest)) => format!("contest {contest:?}"),
        Effect::Emit(Topic::Replay(replay)) => format!("replay {replay:?}"),
        Effect::OpenConnection { device_id, spec } => format!("open {device_id:?} {spec:?}"),
        Effect::CloseConnection { device_id } => format!("close {device_id:?}"),
        Effect::PersistPilots(pilots) => format!("persist pilots {pilots:?}"),
        Effect::PersistTrafficRecords(records) => format!("persist traffic records {records:?}"),
        Effect::PersistAircraft(aircraft) => format!("persist aircraft {aircraft:?}"),
        Effect::PersistValuesOfTheDay(values) => format!("persist values of the day {values:?}"),
        Effect::PersistSettings(snapshot) => {
            // No scenario changes a setting. The snapshots leave the settings out, so that a new
            // setting does not change them.
            assert_eq!(snapshot.settings, Settings::default());
            let devices = &snapshot.external_devices;
            format!("persist external devices {devices:?}")
        }
        Effect::StartRecording(sample) => format!("start recording {:?}", sample.utc),
        Effect::RecordSample(sample) => format!("record sample {:?}", sample.utc),
        Effect::DiscardRecording => "discard recording".to_owned(),
        Effect::SetEngineRunRemoved { start, removed } => {
            format!("set engine run {start:?} removed {removed}")
        }
        Effect::IgcLog(write) => format!("IGC log {write:?}"),
    }
}

pub fn core_with_external_device() -> (Core, ExternalDeviceId) {
    let core = Core::new(SettingsSnapshot {
        settings: Default::default(),
        external_devices: vec![ExternalDeviceConfig {
            enabled: true,
            spec: ConnectionSpec::tcp("127.0.0.1", 4353),
        }],
    });
    let Some(Topic::ExternalDevices(devices)) = core
        .topics()
        .into_iter()
        .find(|topic| matches!(topic, Topic::ExternalDevices(_)))
    else {
        panic!("the configured external devices topic should be published");
    };
    (core, devices[0].device_id)
}

pub fn core_with_two_external_devices() -> Core {
    Core::new(SettingsSnapshot {
        settings: Default::default(),
        external_devices: vec![
            ExternalDeviceConfig {
                enabled: true,
                spec: ConnectionSpec::tcp("127.0.0.1", 4353),
            },
            ExternalDeviceConfig {
                enabled: false,
                spec: ConnectionSpec::bluetooth_spp("00:11:22:33:44:55"),
            },
        ],
    })
}

pub fn external_device_ids(core: &Core) -> Vec<ExternalDeviceId> {
    let Some(Topic::ExternalDevices(devices)) = core
        .topics()
        .into_iter()
        .find(|topic| matches!(topic, Topic::ExternalDevices(_)))
    else {
        panic!("the configured external devices topic should be published");
    };
    devices.iter().map(|device| device.device_id).collect()
}

pub fn mutation_effects(effects: &[Effect]) -> String {
    effects.iter().map(describe).collect::<Vec<_>>().join("\n")
}

pub fn core_with_disabled_external_device() -> (Core, ExternalDeviceId) {
    let core = Core::new(SettingsSnapshot {
        settings: Default::default(),
        external_devices: vec![ExternalDeviceConfig {
            enabled: false,
            spec: ConnectionSpec::tcp("127.0.0.1", 4353),
        }],
    });
    let device_id = external_device_ids(&core)[0];
    (core, device_id)
}
