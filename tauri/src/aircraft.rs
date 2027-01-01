use crate::json_file;
use crate::modes::{AllModes, CommandMode, Modes, SharedSetup};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use updraft_core::{
    AddAircraft, AddAircraftConfiguration, AddAircraftError, Aircraft, AircraftChange,
    AircraftConfiguration, AircraftConfigurationId, AircraftConfigurationSource, AircraftId,
    AircraftPresetFamily, AircraftProfiles, AircraftSuggestions, ChangeAircraft, ChangeLoad, Fuel,
    FuelAmount, GetAircraft, GetFlarmnetDatabase, Load, LoadChange, NewAircraft, PolarPreview,
    PolarValues, RemoveAircraft, RemoveAircraftConfiguration, SeatArms, SelectAircraft, Vne,
    VneLimit,
};
use uuid::Uuid;

const FILE_NAME: &str = "aircraft.json";

/// The fields that one invalid value makes unusable as a whole.
const SETS: &[&str] = &[
    "centerOfGravityLimits",
    "equipment",
    "flaps",
    "polar",
    "stallSpeed",
    "trimBallast",
    "vne",
    "waterTanks",
];

/// The file that stores all aircraft and the active selection.
#[derive(Clone, Debug)]
pub struct AircraftFile {
    path: PathBuf,
}

impl AircraftFile {
    pub fn new(config_dir: impl Into<PathBuf>) -> Self {
        Self {
            path: config_dir.into().join(FILE_NAME),
        }
    }

    /// Loads the aircraft, or creates the example aircraft without a usable one in the file.
    ///
    /// An invalid value counts as missing. [`SETS`] lists the fields that are then missing as a
    /// whole.
    pub fn load(&self) -> AircraftProfiles {
        let json = json_file::read(&self.path, "aircraft");
        let profiles = json.and_then(|json| json_file::parse_with_sets(json, "aircraft", SETS));
        if let Some(profiles) = profiles {
            self.warn_about_unknown_presets(&profiles);
            return profiles;
        }
        let (id, configuration_id) = new_ids();
        AircraftProfiles::example(id, configuration_id)
    }

    fn warn_about_unknown_presets(&self, profiles: &AircraftProfiles) {
        for aircraft in profiles.aircraft() {
            for configuration in &aircraft.configurations {
                if aircraft.has_unknown_preset(configuration) {
                    tracing::warn!(
                        preset_id = aircraft.preset_id.as_deref(),
                        configuration_id = configuration.preset_configuration_id.as_deref(),
                        "Aircraft preset is unknown"
                    );
                }
            }
        }
    }

    pub fn writer(self) -> impl Fn(AircraftProfiles) + Send + 'static {
        json_file::writer(self.path, "aircraft")
    }
}

/// Creates the permanent IDs of a new aircraft with one configuration.
pub fn new_ids() -> (AircraftId, AircraftConfigurationId) {
    (
        AircraftId(Uuid::new_v4()),
        AircraftConfigurationId(Uuid::new_v4()),
    )
}

/// Returns all aircraft presets that the pilot can select, grouped by family.
#[tauri::command]
pub fn get_aircraft_presets() -> Vec<AircraftPresetFamily> {
    AircraftPresetFamily::all().collect()
}

/// Returns the values that FlarmNet suggests for a registration.
///
/// # Errors
///
/// Returns an error if the driver stopped.
#[tauri::command]
pub async fn suggest_aircraft(
    registration: String,
    modes: tauri::State<'_, Arc<Modes>>,
) -> Result<AircraftSuggestions, String> {
    let database = modes.normal().send(GetFlarmnetDatabase).await;
    let database = database.map_err(|error| error.to_string())?;
    Ok(AircraftSuggestions::new(&database, &registration))
}

/// Adds an aircraft and returns its ID.
///
/// # Errors
///
/// Returns an error if the registration or the configurations are missing, if
/// the preset does not exist, or if the driver stopped.
#[tauri::command]
pub async fn add_aircraft(aircraft: NewAircraft, setup: SharedSetup) -> Result<AircraftId, String> {
    let new_id = || AircraftConfigurationId(Uuid::new_v4());
    let configurations: Vec<_> = if aircraft.preset_id.is_none() {
        vec![AircraftConfiguration::without_preset(new_id())]
    } else {
        let preset_ids = aircraft.preset_configuration_ids.into_iter();
        preset_ids
            .map(|preset_id| AircraftConfiguration::from_preset(new_id(), preset_id))
            .collect()
    };
    let fly = match aircraft.fly_configuration {
        Some(index) => {
            let configuration = configurations.get(index);
            let configuration =
                configuration.ok_or_else(|| AddAircraftError::UnknownConfiguration.to_string())?;
            Some(configuration.id)
        }
        None => None,
    };
    let id = AircraftId(Uuid::new_v4());
    let aircraft = Aircraft {
        id,
        registration: Some(aircraft.registration),
        competition_id: aircraft.competition_id,
        radio_ids: aircraft.radio_ids,
        type_name: aircraft.type_name,
        preset_id: aircraft.preset_id,
        seats: None,
        seat_arms: SeatArms::default(),
        baggage_arm_meters: None,
        engine: None,
        fuel: Fuel::default(),
        fuel_on_board_liters: FuelAmount::default(),
        load: Load::default(),
        equipment: None,
        equipment_on_board: None,
        trim_ballast: None,
        trim_ballast_pieces: BTreeMap::new(),
        configurations,
    };
    let modes = setup.lock().await;
    let result = modes.send(AddAircraft { aircraft, fly }).await;
    result
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    Ok(id)
}

/// Adds a configuration to an aircraft and returns its ID.
///
/// # Errors
///
/// Returns an error if the aircraft or the source is unknown, if the
/// configuration cannot have this name, or if the driver stopped.
#[tauri::command]
pub async fn add_aircraft_configuration(
    aircraft_id: AircraftId,
    name: String,
    source: AircraftConfigurationSource,
    setup: SharedSetup,
) -> Result<AircraftConfigurationId, String> {
    let configuration_id = AircraftConfigurationId(Uuid::new_v4());
    let add = AddAircraftConfiguration {
        aircraft_id,
        configuration_id,
        name,
        source,
    };
    let modes = setup.lock().await;
    let result = modes.send(add).await;
    result
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    Ok(configuration_id)
}

/// Makes a configuration of an aircraft the active one.
///
/// # Errors
///
/// Returns an error if the aircraft does not have this configuration, or if the
/// driver stopped.
#[tauri::command]
pub async fn select_aircraft(
    aircraft_id: AircraftId,
    configuration_id: AircraftConfigurationId,
    mode: CommandMode,
    modes: tauri::State<'_, Arc<Modes>>,
) -> Result<(), String> {
    // A removal checks the active aircraft of each mode first. It must not change before the end.
    let _setup = modes.lock_setup().await;
    let select = SelectAircraft {
        aircraft_id,
        configuration_id,
    };
    let result = mode.driver.send(select).await;
    result
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Returns the curve and the performance values of a polar before the pilot
/// saves it.
#[tauri::command]
pub fn preview_polar(polar: PolarValues) -> PolarPreview {
    polar.preview()
}

/// Returns the never-exceed speed at these altitudes for a constant true
/// airspeed, before or after the pilot saves the values.
#[tauri::command]
pub fn calculate_vne_table(vne: Vne, altitudes_meters: Vec<f64>) -> Vec<VneLimit> {
    vne.calculated_table(&altitudes_meters)
}

/// Changes one value of an aircraft.
///
/// # Errors
///
/// Returns an error if the aircraft or the configuration is unknown, if the new
/// registration is blank, if the configuration cannot have the new name, or if
/// the driver stopped.
#[tauri::command]
pub async fn change_aircraft(
    aircraft_id: AircraftId,
    change: AircraftChange,
    setup: SharedSetup,
) -> Result<(), String> {
    let change = ChangeAircraft {
        aircraft_id,
        change,
    };
    let modes = setup.lock().await;
    let result = modes.send(change).await;
    result
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Changes the second person or the baggage in an aircraft.
///
/// # Errors
///
/// Returns an error if the aircraft is unknown, or if the driver stopped.
#[tauri::command]
pub async fn change_load(
    aircraft_id: AircraftId,
    change: LoadChange,
    setup: SharedSetup,
) -> Result<(), String> {
    let change = ChangeLoad {
        aircraft_id,
        change,
    };
    let modes = setup.lock().await;
    let result = modes.send(change).await;
    result
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Removes an aircraft.
///
/// # Errors
///
/// Returns an error if the aircraft is active or unknown, or if the driver
/// stopped.
#[tauri::command]
pub async fn remove_aircraft(aircraft_id: AircraftId, setup: SharedSetup) -> Result<(), String> {
    let modes = setup.lock().await;
    let is_accepted = |profiles: &mut AircraftProfiles| profiles.remove(aircraft_id);
    check_in_all_modes(&modes, is_accepted).await?;
    let result = modes.send(RemoveAircraft { aircraft_id }).await;
    result
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Removes a configuration of an aircraft.
///
/// # Errors
///
/// Returns an error if the configuration is active, unknown, or the last one of
/// the aircraft, or if the driver stopped.
#[tauri::command]
pub async fn remove_aircraft_configuration(
    aircraft_id: AircraftId,
    configuration_id: AircraftConfigurationId,
    setup: SharedSetup,
) -> Result<(), String> {
    let remove = RemoveAircraftConfiguration {
        aircraft_id,
        configuration_id,
    };
    let modes = setup.lock().await;
    let is_accepted = |profiles: &mut AircraftProfiles| {
        profiles.remove_configuration(aircraft_id, configuration_id)
    };
    check_in_all_modes(&modes, is_accepted).await?;
    let result = modes.send(remove).await;
    result
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Checks that all modes accept a change, without applying it.
///
/// Each mode has its own active aircraft, so one mode can refuse a removal that another one
/// accepts.
async fn check_in_all_modes<E: std::error::Error>(
    modes: &AllModes<'_>,
    change: impl Fn(&mut AircraftProfiles) -> Result<(), E>,
) -> Result<(), String> {
    for driver in modes.drivers() {
        let profiles = driver.send(GetAircraft).await;
        let mut profiles = profiles.map_err(|error| error.to_string())?;
        change(&mut profiles).map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::{Callbacks, Driver, StoredState};
    use crate::test_support::{example_aircraft, invoke, spawn_driver};
    use claims::{assert_err, assert_ok, assert_some};
    use serde_json::{Value, json};
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Duration;
    use tempfile::tempdir;
    use tracing_test::traced_test;
    use updraft_core::{AirspaceState, ReplaceFlarmnetDatabase, SettingsSnapshot};
    use updraft_flarmnet::FlarmnetDatabase;

    /// Returns the only aircraft as `preset/configuration`.
    fn only_preset(profiles: &AircraftProfiles) -> String {
        let [aircraft] = profiles.aircraft() else {
            panic!("expected one aircraft");
        };
        let [configuration] = aircraft.configurations.as_slice() else {
            panic!("expected one configuration");
        };
        let preset_id = assert_some!(aircraft.preset_id.as_deref());
        let configuration_id = assert_some!(configuration.preset_configuration_id.as_deref());
        format!("{preset_id}/{configuration_id}")
    }

    fn file_names(directory: &Path) -> Vec<String> {
        assert_ok!(std::fs::read_dir(directory))
            .map(|entry| assert_ok!(entry).file_name().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    #[traced_test]
    fn missing_file_loads_the_example_aircraft() {
        let directory = assert_ok!(tempdir());

        let profiles = AircraftFile::new(directory.path()).load();

        assert_eq!(only_preset(&profiles), "ls-8/15m");
        assert!(file_names(directory.path()).is_empty());
        assert!(!logs_contain("WARN"));
    }

    #[test]
    #[traced_test]
    fn stored_aircraft_loads_again() {
        let directory = assert_ok!(tempdir());
        let file = AircraftFile::new(directory.path());
        let (id, configuration_id) = new_ids();
        let profiles = AircraftProfiles::example(id, configuration_id);

        assert_ok!(json_file::write(&file.path, &profiles));

        assert_eq!(file.load(), profiles);
        assert!(!logs_contain("WARN"));
    }

    /// Loads a file with an active and another aircraft. `change` changes its content first.
    fn load_changed(change: impl FnOnce(&mut Value)) -> Value {
        let directory = assert_ok!(tempdir());
        let configuration = |id| json!({ "id": id, "presetConfigurationId": "15m" });
        let mut stored = json!({
            "activeAircraftId": Uuid::from_u128(1),
            "activeConfigurationId": Uuid::from_u128(11),
            "aircraft": [
                {
                    "id": Uuid::from_u128(1),
                    "registration": "D-0001",
                    "presetId": "ls-8",
                    "configurations": [
                        configuration(Uuid::from_u128(11)),
                        configuration(Uuid::from_u128(12)),
                    ],
                },
                {
                    "id": Uuid::from_u128(2),
                    "registration": "D-0002",
                    "presetId": "ls-8",
                    "configurations": [configuration(Uuid::from_u128(21))],
                },
            ],
        });
        change(&mut stored);
        let path = directory.path().join("aircraft.json");
        assert_ok!(std::fs::write(path, stored.to_string()));
        let profiles = AircraftFile::new(directory.path()).load();
        assert_eq!(file_names(directory.path()), ["aircraft.json"]);
        assert_ok!(serde_json::to_value(profiles))
    }

    #[test]
    #[traced_test]
    fn invalid_single_values_are_ignored_and_the_other_values_stay() {
        let profiles = load_changed(|stored| {
            stored["aircraft"][0]["radioIds"] = json!(["DD1234", "invalid"]);
            let configuration = &mut stored["aircraft"][0]["configurations"][0];
            configuration["maxTakeoffMass"] = json!(-1.0);
            configuration["emptyMass"] = json!(250.0);
            configuration["speeds"] = json!({ "vra": -1.0, "va": 50.0 });
            let person = json!({ "mass": 70.0, "inFront": false });
            stored["aircraft"][0]["load"] = json!({ "secondPerson": person, "baggage": -1.0 });
        });

        let aircraft = &profiles["aircraft"][0];
        assert_eq!(aircraft["registration"], "D-0001");
        assert_eq!(aircraft["radioIds"], json!(["DD1234"]));
        assert_eq!(aircraft["load"]["secondPerson"]["mass"], 70.0);
        assert_eq!(aircraft["load"]["baggage"], 0.0);
        let configuration = &aircraft["configurations"][0];
        assert_eq!(configuration["maxTakeoffMass"], Value::Null);
        assert_eq!(configuration["emptyMass"], 250.0);
        assert_eq!(configuration["speeds"]["vra"], Value::Null);
        assert_eq!(configuration["speeds"]["va"], 50.0);
        assert!(logs_contain("configurations[0].maxTakeoffMass"));
    }

    #[test]
    fn one_invalid_value_removes_the_complete_set() {
        let tank =
            |capacity: Value| json!({ "name": capacity.to_string(), "capacityLiters": capacity });
        let range = json!({ "forwardMeters": 0.2, "cautionMeters": "x", "aftMeters": 0.4 });
        let configuration_sets = [
            ("waterTanks", json!([tank(json!(50.0)), tank(json!("x"))])),
            (
                "flaps",
                json!({ "settings": [{ "name": "0" }, { "name": "L", "maxMetersPerSecond": -1.0 }] }),
            ),
            (
                "polar",
                json!({ "referenceMassKilograms": "x", "points": [] }),
            ),
            (
                "centerOfGravityLimits",
                json!({ "type": "allMasses", "range": range }),
            ),
        ];
        for (name, set) in configuration_sets {
            let profiles = load_changed(|stored| {
                stored["aircraft"][0]["configurations"][0][name] = set;
            });
            let configuration = &profiles["aircraft"][0]["configurations"][0];
            assert_eq!(configuration["id"], json!(Uuid::from_u128(11)));
            assert_eq!(configuration[name], Value::Null, "{name}");
        }

        let speeds = [
            (
                "vne",
                json!({ "speedMetersPerSecond": 70.0, "constantUpToMeters": "x", "table": [] }),
            ),
            (
                "stallSpeed",
                json!({ "speedMetersPerSecond": 20.0, "massKilograms": "x" }),
            ),
        ];
        for (name, speed) in speeds {
            let profiles = load_changed(|stored| {
                stored["aircraft"][0]["configurations"][0]["speeds"] = json!({ name: speed });
            });
            let configuration = &profiles["aircraft"][0]["configurations"][0];
            assert_eq!(configuration["speeds"][name], Value::Null, "{name}");
        }

        for name in ["equipment", "trimBallast"] {
            let profiles = load_changed(|stored| {
                let item = |name, mass| json!({ "name": name, "mass": mass, "pieceMass": mass, "maxPieces": 1, "maxMass": mass });
                stored["aircraft"][0][name] = json!([item("A", 2.5), item("B", -1.0)]);
            });
            assert_eq!(profiles["aircraft"][0][name], Value::Null, "{name}");
        }
    }

    #[test]
    fn unusable_active_selection_selects_another_configuration() {
        let selection = |profiles: &Value| {
            let ids = ["activeAircraftId", "activeConfigurationId"];
            ids.map(|id| profiles[id].clone())
        };
        let ids = |aircraft, configuration| {
            [aircraft, configuration].map(|id| json!(Uuid::from_u128(id)))
        };

        let profiles = load_changed(|stored| {
            stored["aircraft"][0]["configurations"][0]["id"] = json!("invalid");
        });
        assert_eq!(selection(&profiles), ids(1, 12));

        let profiles = load_changed(|stored| {
            stored["activeConfigurationId"] = json!("invalid");
        });
        assert_eq!(selection(&profiles), ids(1, 11));

        let profiles = load_changed(|stored| {
            stored["aircraft"][0]["id"] = json!("invalid");
        });
        assert_eq!(selection(&profiles), ids(2, 21));
        assert_eq!(assert_some!(profiles["aircraft"].as_array()).len(), 1);
    }

    #[test]
    #[traced_test]
    fn file_without_usable_aircraft_loads_the_example_aircraft() {
        for stored in [r#"{"aircraft":[]}"#, "{"] {
            let directory = assert_ok!(tempdir());
            let path = directory.path().join("aircraft.json");
            assert_ok!(std::fs::write(path, stored));

            let profiles = AircraftFile::new(directory.path()).load();

            assert_eq!(only_preset(&profiles), "ls-8/15m");
            assert_eq!(file_names(directory.path()), ["aircraft.json"]);
        }
        assert!(logs_contain("Could not load aircraft"));
    }

    #[test]
    #[traced_test]
    fn unknown_preset_warns_and_keeps_the_aircraft() {
        let directory = assert_ok!(tempdir());
        let (id, configuration_id) = new_ids();
        let stored = json!({
            "activeAircraftId": id,
            "activeConfigurationId": configuration_id,
            "aircraft": [{
                "id": id,
                "presetId": "unknown",
                "configurations": [{ "id": configuration_id, "presetConfigurationId": "15m" }],
            }],
        });
        let path = directory.path().join("aircraft.json");
        assert_ok!(std::fs::write(path, stored.to_string()));

        let profiles = AircraftFile::new(directory.path()).load();

        assert_eq!(only_preset(&profiles), "unknown/15m");
        assert_eq!(file_names(directory.path()), ["aircraft.json"]);
        assert!(logs_contain("Aircraft preset is unknown"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn list_commands_select_and_remove_aircraft() {
        let [ls_8, ls_8_15m, ls_8_18m, ask_21, ask_21_default] =
            std::array::from_fn(|_| Uuid::new_v4());
        let profiles = assert_ok!(serde_json::from_value(json!({
            "activeAircraftId": ls_8,
            "activeConfigurationId": ls_8_15m,
            "aircraft": [
                {
                    "id": ls_8,
                    "presetId": "ls-8",
                    "configurations": [
                        { "id": ls_8_15m, "presetConfigurationId": "15m" },
                        { "id": ls_8_18m, "presetConfigurationId": "18m" },
                    ],
                },
                {
                    "id": ask_21,
                    "presetId": "ask-21",
                    "configurations": [
                        { "id": ask_21_default, "presetConfigurationId": "default" },
                    ],
                },
            ],
        })));
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            StoredState {
                aircraft: profiles,
                ..StoredState::default()
            },
            Callbacks {
                persist_aircraft: Box::new(move |aircraft| {
                    assert_ok!(persisted_tx.send(aircraft));
                }),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![select_aircraft, remove_aircraft])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");

        let unknown = json!({ "aircraftId": ls_8, "configurationId": ask_21_default });
        let error = assert_err!(invoke(&app, "select_aircraft", unknown));
        assert_eq!(error, json!("Unknown aircraft or aircraft configuration"));

        let known = json!({ "aircraftId": ls_8, "configurationId": ls_8_18m });
        assert_ok!(invoke(&app, "select_aircraft", known));
        let persisted = assert_some!(persisted_rx.recv().await);
        let persisted = assert_ok!(serde_json::to_value(persisted));
        assert_eq!(persisted["activeConfigurationId"], json!(ls_8_18m));

        let active = json!({ "aircraftId": ls_8 });
        let error = assert_err!(invoke(&app, "remove_aircraft", active));
        assert_eq!(error, json!("The active aircraft cannot be removed"));

        let inactive = json!({ "aircraftId": ask_21 });
        assert_ok!(invoke(&app, "remove_aircraft", inactive));
        let persisted = assert_some!(persisted_rx.recv().await);
        assert_eq!(only_aircraft_id(&persisted), ls_8);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn suggestions_use_the_flarmnet_database_of_the_core() {
        let handle = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let json =
            json!([{ "flarm_id": "DD0007", "registration": "D-0007", "plane_type": "LS-7" }]);
        let database = FlarmnetDatabase::from_json(json.to_string().as_bytes());
        let replace = ReplaceFlarmnetDatabase(Arc::new(assert_ok!(database)));
        assert_ok!(handle.send(replace).await);
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![
                get_aircraft_presets,
                suggest_aircraft
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");

        let suggestions = invoke(&app, "suggest_aircraft", json!({ "registration": "d0007" }));
        let suggestions = assert_ok!(suggestions);
        assert_eq!(suggestions["presetIds"], json!(["ls-7"]));

        let families = assert_ok!(invoke(&app, "get_aircraft_presets", json!({})));
        let families = assert_some!(families.as_array());
        let family = assert_some!(families.iter().find(|family| family["name"] == "ASK 23"));
        let preset = &family["presets"][0];
        assert_eq!(preset["id"], "ask-23");
        assert_eq!(preset["name"], "ASK 23");
        assert!(preset["alternativeNames"].is_array());
        let configuration = json!({ "id": "default", "name": null });
        assert_eq!(preset["configurations"], json!([configuration]));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn add_command_creates_an_aircraft() {
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            StoredState::default(),
            Callbacks {
                persist_aircraft: Box::new(move |aircraft| {
                    assert_ok!(persisted_tx.send(aircraft));
                }),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![add_aircraft])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");
        let new_aircraft = json!({
            "registration": "D-0008",
            "competitionId": "aB",
            "radioIds": ["DD0008"],
            "typeName": null,
            "presetId": "ls-8",
            "presetConfigurationIds": ["15m", "18m"],
            "flyConfiguration": 1,
        });

        let added = invoke(&app, "add_aircraft", json!({ "aircraft": new_aircraft }));
        let id = assert_ok!(added);
        let persisted = assert_some!(persisted_rx.recv().await);
        let persisted = assert_ok!(serde_json::to_value(persisted));
        let aircraft = &persisted["aircraft"][1];
        assert_eq!(aircraft["id"], id);
        assert_eq!(aircraft["registration"], "D-0008");
        assert_eq!(aircraft["competitionId"], "aB");
        assert_eq!(aircraft["radioIds"], json!(["DD0008"]));
        assert_eq!(aircraft["presetId"], "ls-8");
        let [first, second] = [0, 1].map(|index| &aircraft["configurations"][index]);
        assert_eq!(first["presetConfigurationId"], "15m");
        assert_eq!(second["presetConfigurationId"], "18m");
        assert_ne!(first["id"], second["id"]);
        assert_eq!(persisted["activeAircraftId"], id);
        assert_eq!(persisted["activeConfigurationId"], second["id"]);

        for (field, value, message) in [
            (
                "registration",
                json!(""),
                "The aircraft has no registration",
            ),
            ("presetId", json!("unknown"), "Unknown aircraft preset"),
            (
                "flyConfiguration",
                json!(2),
                "The aircraft does not have the active configuration",
            ),
        ] {
            let mut invalid = new_aircraft.clone();
            invalid[field] = value;
            let error = invoke(&app, "add_aircraft", json!({ "aircraft": invalid }));
            assert_eq!(assert_err!(error), json!(message));
        }

        let without_preset = json!({
            "registration": "D-0022",
            "competitionId": null,
            "radioIds": [],
            "typeName": "Ka 8",
            "presetId": null,
            "presetConfigurationIds": [],
            "flyConfiguration": 0,
        });
        let added = invoke(&app, "add_aircraft", json!({ "aircraft": without_preset }));
        let id = assert_ok!(added);
        let persisted = assert_some!(persisted_rx.recv().await);
        let persisted = assert_ok!(serde_json::to_value(persisted));
        let aircraft = &persisted["aircraft"][2];
        assert_eq!(aircraft["typeName"], "Ka 8");
        assert_eq!(aircraft["presetId"], json!(null));
        let configuration = &aircraft["configurations"][0];
        assert_eq!(configuration["presetConfigurationId"], json!(null));
        assert_eq!(persisted["activeAircraftId"], id);
        assert_eq!(persisted["activeConfigurationId"], configuration["id"]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn change_command_changes_one_value_of_an_aircraft() {
        let profiles = example_aircraft();
        let id = only_aircraft_id(&profiles);
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            StoredState {
                aircraft: profiles,
                ..StoredState::default()
            },
            Callbacks {
                persist_aircraft: Box::new(move |aircraft| {
                    assert_ok!(persisted_tx.send(aircraft));
                }),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![change_aircraft])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");
        let change = |change| {
            let arguments = json!({ "aircraftId": id, "change": change });
            invoke(&app, "change_aircraft", arguments)
        };

        let battery = json!({ "name": "Battery A", "mass": 3.5, "armMeters": -1.06 });
        let ballast =
            json!({ "name": "Fin", "maxMass": 12.0, "pieceMass": 1.2, "armMeters": null });

        for (value, field, expected) in [
            (
                json!({ "type": "registration", "registration": "D-0008" }),
                "registration",
                json!("D-0008"),
            ),
            (
                json!({ "type": "competitionId", "competitionId": "aB" }),
                "competitionId",
                json!("aB"),
            ),
            (
                json!({ "type": "typeName", "typeName": "LS 8-a" }),
                "typeName",
                json!("LS 8-a"),
            ),
            (
                json!({ "type": "seats", "seats": "sideBySide" }),
                "seats",
                json!("sideBySide"),
            ),
            (
                json!({ "type": "seatArm", "seat": "rear", "armMeters": -0.25 }),
                "seatArms",
                json!({ "frontMeters": null, "rearMeters": -0.25 }),
            ),
            (
                json!({ "type": "baggageArm", "armMeters": 0.25 }),
                "baggageArmMeters",
                json!(0.25),
            ),
            (
                json!({ "type": "engine", "engine": { "type": "sustainer", "drive": "jet" } }),
                "engine",
                json!({ "type": "sustainer", "drive": "jet" }),
            ),
            (
                json!({ "type": "fuelCapacity", "capacityLiters": 40.5 }),
                "fuel",
                json!({
                    "capacityLiters": 40.5,
                    "consumptionLitersPerHour": null,
                    "armMeters": null,
                }),
            ),
            (
                json!({ "type": "fuelOnBoard", "liters": 12.5 }),
                "fuelOnBoardLiters",
                json!(12.5),
            ),
            (
                json!({ "type": "equipment", "equipment": [battery.clone()] }),
                "equipment",
                json!([battery]),
            ),
            (
                json!({ "type": "equipmentOnBoard", "name": "Battery A", "onBoard": false }),
                "equipmentOnBoard",
                json!([]),
            ),
            (
                json!({ "type": "trimBallast", "trimBallast": [ballast.clone()] }),
                "trimBallast",
                json!([ballast]),
            ),
            (
                json!({ "type": "trimBallastPieces", "name": "Fin", "pieces": 3 }),
                "trimBallastPieces",
                json!({ "Fin": 3 }),
            ),
            (
                json!({ "type": "addRadioId", "radioId": "dd0008" }),
                "radioIds",
                json!(["DD0008"]),
            ),
            (
                json!({ "type": "removeRadioId", "radioId": "DD0008" }),
                "radioIds",
                json!([]),
            ),
        ] {
            assert_ok!(change(value));
            let persisted = assert_some!(persisted_rx.recv().await);
            let persisted = assert_ok!(serde_json::to_value(persisted));
            assert_eq!(persisted["aircraft"][0][field], expected);
        }

        let blank = change(json!({ "type": "registration", "registration": "" }));
        assert_eq!(
            assert_err!(blank),
            json!("The aircraft has no registration")
        );
        assert_err!(change(json!({ "type": "addRadioId", "radioId": "DD00" })));
        assert_err!(change(json!({ "type": "fuelOnBoard", "liters": -1.0 })));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn load_command_persists_the_load_and_validates_masses() {
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            StoredState {
                aircraft: example_aircraft(),
                ..StoredState::default()
            },
            Callbacks {
                persist_aircraft: Box::new(move |aircraft| {
                    assert_ok!(persisted_tx.send(aircraft));
                }),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let id = only_aircraft_id(&assert_ok!(handle.send(GetAircraft).await));
        let seats = ChangeAircraft {
            aircraft_id: AircraftId(id),
            change: assert_ok!(serde_json::from_value(
                json!({ "type": "seats", "seats": "tandem" })
            )),
        };
        assert_ok!(assert_ok!(handle.send(seats).await));
        assert_some!(persisted_rx.recv().await);
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![change_load])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");
        let change = |id, change| {
            let arguments = json!({ "aircraftId": id, "change": change });
            invoke(&app, "change_load", arguments)
        };

        let person = |mass: f64, in_front: bool| json!({ "mass": mass, "inFront": in_front });
        for (value, second_person, baggage) in [
            (
                json!({ "type": "secondPersonOnBoard", "onBoard": true }),
                person(85.0, false),
                0.0,
            ),
            (
                json!({ "type": "secondPersonMass", "mass": 70.5 }),
                person(70.5, false),
                0.0,
            ),
            (
                json!({ "type": "pilotSeat", "rear": true }),
                person(70.5, true),
                0.0,
            ),
            (
                json!({ "type": "baggage", "baggage": 5.5 }),
                person(70.5, true),
                5.5,
            ),
        ] {
            assert_ok!(change(id, value));
            let persisted = assert_some!(persisted_rx.recv().await);
            let persisted = assert_ok!(serde_json::to_value(persisted));
            let expected = json!({ "secondPerson": second_person, "baggage": baggage });
            assert_eq!(persisted["aircraft"][0]["load"], expected);
        }

        for invalid in [
            json!({ "type": "secondPersonMass", "mass": 0.0 }),
            json!({ "type": "baggage", "baggage": -1.0 }),
        ] {
            assert_err!(change(id, invalid));
        }
        let unknown = Uuid::from_u128(1);
        assert_err!(change(
            unknown,
            json!({ "type": "baggage", "baggage": 5.5 })
        ));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn change_command_changes_the_values_of_a_configuration() {
        let profiles = example_aircraft();
        let id = only_aircraft_id(&profiles);
        let configuration_id = profiles.aircraft()[0].configurations[0].id;
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            StoredState {
                aircraft: profiles,
                ..StoredState::default()
            },
            Callbacks {
                persist_aircraft: Box::new(move |aircraft| {
                    assert_ok!(persisted_tx.send(aircraft));
                }),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![
                change_aircraft,
                calculate_vne_table,
                preview_polar
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");
        let change = |mut change: serde_json::Value| {
            change["configurationId"] = json!(configuration_id);
            let arguments = json!({ "aircraftId": id, "change": change });
            invoke(&app, "change_aircraft", arguments)
        };
        let polar = json!({
            "points": [
                { "speedMetersPerSecond": 25.0, "sinkMetersPerSecond": 0.8 },
                { "speedMetersPerSecond": 35.0, "sinkMetersPerSecond": 1.3 },
                { "speedMetersPerSecond": 45.0, "sinkMetersPerSecond": 2.6 },
            ],
            "referenceMassKilograms": 333.0,
        });
        let mut invalid = polar.clone();
        invalid["points"][1]["speedMetersPerSecond"] = json!(25.0);
        let tank = json!({
            "name": "Wing",
            "capacityLiters": 150.0,
            "dump": { "timeSeconds": 270 },
            "armMeters": 0.2,
        });

        let stall_speed = json!({ "speedMetersPerSecond": 20.0, "massKilograms": 350.0 });
        let vne = json!({
            "speedMetersPerSecond": 70.0,
            "constantUpToMeters": 3000.0,
            "table": [{ "altitudeMeters": 4000.0, "speedMetersPerSecond": 66.0 }],
        });
        let flaps = json!({
            "referenceMassKilograms": 350.0,
            "settings": [
                { "name": "0", "bestFromMetersPerSecond": 30.0, "maxMetersPerSecond": 70.0 },
            ],
        });

        let limits = json!({
            "type": "byMass",
            "limits": [
                { "mass": 350.0, "range": { "forwardMeters": 0.27, "cautionMeters": 0.35, "aftMeters": 0.4 } },
                { "mass": 500.0, "range": { "forwardMeters": 0.3, "cautionMeters": null, "aftMeters": 0.4 } },
            ],
        });

        for (value, field) in [
            (
                json!({ "type": "configurationName", "name": "Competition" }),
                "name",
            ),
            (json!({ "type": "polar", "polar": polar }), "polar"),
            (json!({ "type": "wingArea", "wingArea": 10.9 }), "wingArea"),
            (
                json!({ "type": "waterTanks", "waterTanks": [tank] }),
                "waterTanks",
            ),
            (
                json!({ "type": "speed", "kind": "vra", "speed": 50.0 }),
                "speeds/vra",
            ),
            (
                json!({ "type": "stallSpeed", "stallSpeed": stall_speed }),
                "speeds/stallSpeed",
            ),
            (json!({ "type": "vne", "vne": vne }), "speeds/vne"),
            (json!({ "type": "flaps", "flaps": flaps }), "flaps"),
            (
                json!({ "type": "dmstIndex", "dmstIndex": 107.5 }),
                "dmstIndex",
            ),
            (
                json!({ "type": "olcHandicap", "olcHandicap": 106.0 }),
                "olcHandicap",
            ),
            (
                json!({ "type": "emptyMass", "emptyMass": 262.5 }),
                "emptyMass",
            ),
            (
                json!({ "type": "maxTakeoffMass", "maxTakeoffMass": 500.0 }),
                "maxTakeoffMass",
            ),
            (
                json!({ "type": "emptyArm", "armMeters": 0.6 }),
                "emptyArmMeters",
            ),
            (
                json!({ "type": "centerOfGravityLimits", "limits": limits }),
                "centerOfGravityLimits",
            ),
        ] {
            assert_ok!(change(value.clone()));
            let persisted = assert_some!(persisted_rx.recv().await);
            let persisted = assert_ok!(serde_json::to_value(persisted));
            let configuration = &persisted["aircraft"][0]["configurations"][0];
            let name = field.rsplit('/').next().unwrap_or(field);
            let expected = value.get(name).or_else(|| {
                let mut names = ["speed", "armMeters", "limits"].iter();
                names.find_map(|name| value.get(name))
            });
            assert_eq!(configuration.pointer(&format!("/{field}")), expected);
        }
        assert_err!(change(json!({ "type": "polar", "polar": invalid })));
        assert_err!(change(json!({ "type": "wingArea", "wingArea": 0.0 })));
        assert_err!(change(json!({ "type": "dmstIndex", "dmstIndex": 0.0 })));
        assert_err!(change(
            json!({ "type": "olcHandicap", "olcHandicap": -1.0 })
        ));
        assert_err!(change(json!({ "type": "emptyMass", "emptyMass": 0.0 })));
        assert_err!(change(
            json!({ "type": "maxTakeoffMass", "maxTakeoffMass": -1.0 })
        ));
        let mut unordered = limits.clone();
        unordered["limits"][0]["mass"] = json!(500.0);
        assert_err!(change(
            json!({ "type": "centerOfGravityLimits", "limits": unordered })
        ));
        let duplicate = json!({ "type": "waterTanks", "waterTanks": [tank, tank] });
        assert_err!(change(duplicate));
        let mut unordered = flaps.clone();
        unordered["settings"][0]["maxMetersPerSecond"] = json!(30.0);
        assert_err!(change(json!({ "type": "flaps", "flaps": unordered })));
        assert_err!(change(
            json!({ "type": "speed", "kind": "vra", "speed": 0.0 })
        ));
        let blank = change(json!({ "type": "configurationName", "name": "" }));
        assert_eq!(
            assert_err!(blank),
            json!("The aircraft configuration has no name")
        );

        let preview = |polar| assert_ok!(invoke(&app, "preview_polar", json!({ "polar": polar })));
        assert!(preview(polar)["evaluation"]["bestGlideRatio"].is_f64());
        assert_eq!(preview(invalid)["evaluation"], json!(null));

        let arguments = json!({ "vne": vne, "altitudesMeters": [2000.0, 3000.0, 5000.0] });
        let table = assert_ok!(invoke(&app, "calculate_vne_table", arguments));
        assert_eq!(table[0]["altitudeMeters"], 5000.0);
        assert!(table[0]["speedMetersPerSecond"].is_f64());
        assert_eq!(table[1], json!(null));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn configuration_commands_add_and_remove_configurations() {
        let profiles = example_aircraft();
        let id = only_aircraft_id(&profiles);
        let configuration_id = profiles.aircraft()[0].configurations[0].id;
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            StoredState {
                aircraft: profiles,
                ..StoredState::default()
            },
            Callbacks {
                persist_aircraft: Box::new(move |aircraft| {
                    assert_ok!(persisted_tx.send(aircraft));
                }),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![
                add_aircraft_configuration,
                remove_aircraft_configuration
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");
        let add = |name, source| {
            let arguments = json!({ "aircraftId": id, "name": name, "source": source });
            invoke(&app, "add_aircraft_configuration", arguments)
        };
        let copy = json!({ "type": "copy", "configurationId": configuration_id });
        let preset = json!({ "type": "preset", "presetConfigurationId": "18m" });

        let copied = assert_ok!(add("Competition", copy.clone()));
        assert_some!(persisted_rx.recv().await);
        let added = assert_ok!(add("18 m", preset));
        let persisted = assert_some!(persisted_rx.recv().await);
        let persisted = assert_ok!(serde_json::to_value(persisted));
        let [_, second, third] = assert_some!(
            persisted["aircraft"][0]["configurations"]
                .as_array()
                .map(Vec::as_slice)
        ) else {
            panic!("expected three configurations");
        };
        assert_eq!(second["id"], copied);
        assert_eq!(second["name"], "Competition");
        assert_eq!(third["id"], added);
        assert_eq!(third["presetConfigurationId"], "18m");

        let error = assert_err!(add("18 M", copy));
        let message = "Another configuration of the aircraft has this name";
        assert_eq!(error, json!(message));

        let remove = |configuration_id| {
            let arguments = json!({ "aircraftId": id, "configurationId": configuration_id });
            invoke(&app, "remove_aircraft_configuration", arguments)
        };
        assert_ok!(remove(copied));
        let persisted = assert_some!(persisted_rx.recv().await);
        assert_eq!(persisted.aircraft()[0].configurations.len(), 2);
        let error = assert_err!(remove(json!(configuration_id)));
        let message = "The active aircraft configuration cannot be removed";
        assert_eq!(error, json!(message));
    }

    fn only_aircraft_id(profiles: &AircraftProfiles) -> Uuid {
        let [aircraft] = profiles.aircraft() else {
            panic!("expected one aircraft");
        };
        aircraft.id.0
    }
}
