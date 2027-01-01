use connectivity::NetworkState;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::Manager;
use tauri_plugin_updraft::PhoneInfo;
use tokio::sync::watch;
use tracing::Subscriber;
use tracing_appender::rolling::Rotation;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[cfg(any(target_os = "android", test))]
mod activity;
mod aircraft;
mod airspace_commands;
mod airspace_distance;
mod airspace_resource;
mod airspace_storage;
mod audio_vario;
mod basemap;
mod connectivity;
mod contest;
mod data_download;
mod data_import;
mod database;
mod debug_recording;
mod developer_mode;
mod driver;
#[cfg(any(target_os = "android", test))]
mod engine_noise;
pub mod enroute;
mod file_picker;
mod flarmnet;
mod flight_recording;
mod http;
mod igc_log;
mod inspection;
mod internal_gps;
#[cfg(any(target_os = "android", test))]
mod internal_sensors;
mod ipc;
mod json_file;
mod log_files;
mod modes;
mod navigation;
mod nearby_features;
mod ogn;
mod page;
mod panic_log;
mod pilots;
mod pinned_targets;
mod public_folder;
mod quit;
mod replay;
mod settings;
mod source_files;
mod task;
mod terrain;
#[cfg(test)]
mod test_support;
mod tile_coordinates;
mod topic_router;
mod traffic_records;
mod trail_resource;
// A session only exists on Android. `test` keeps the adapter, and the tests
// that pin the wire contract it implements, compiling on the host.
#[cfg(any(target_os = "android", test))]
mod session;
mod transport;
mod updraft_uri;
mod values_of_the_day;
mod viewport;
pub mod waypoints;
mod weather;

/// Installs the process-wide `tracing` subscriber and the panic hook for the Tauri host.
fn init_tracing<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    let filter = EnvFilter::try_from_env("UPDRAFT_LOG")
        .or_else(|_| EnvFilter::try_from_default_env())
        .unwrap_or_else(|_| EnvFilter::new("info"));

    let logs_path = app.path().app_log_dir().ok();
    let logs_path = logs_path.filter(|path| std::fs::create_dir_all(path).is_ok());

    subscriber(filter, std::io::stderr, logs_path.as_deref()).init();
    panic_log::install_hook();

    if let Some(logs_path) = logs_path {
        tracing::info!("Logs will be written to {}", logs_path.display());
    }
}

/// Creates a subscriber that writes to `system_log`, and to daily files in `log_directory`.
///
/// Only the files get the events of [`panic_log`], because the default panic hook writes to the
/// system log itself.
///
/// Each event is in the file when the log call returns. A worker thread for the file could lose the
/// last events when the process ends suddenly, for example after a panic.
///
/// # Panics
///
/// Panics when the log file cannot be opened.
fn subscriber(
    filter: EnvFilter,
    system_log: impl for<'a> MakeWriter<'a> + Send + Sync + 'static,
    log_directory: Option<&Path>,
) -> impl Subscriber + Send + Sync {
    let file_layer = log_directory.map(|directory| {
        let appender = tracing_appender::rolling::RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix(log_files::FILE_PREFIX)
            .filename_suffix(log_files::FILE_SUFFIX)
            .max_log_files(7)
            .build(directory)
            .expect("failed to initialize rolling file appender");
        fmt::layer().with_ansi(false).with_writer(appender)
    });

    let system_layer = fmt::layer().with_writer(system_log);
    let not_from_panic_hook = filter_fn(|metadata| !panic_log::is_panic_event(metadata));

    tracing_subscriber::registry()
        .with(system_layer.with_filter(not_from_panic_hook))
        .with(file_layer)
        // The filter must be last. Otherwise the filter of one layer hides its level limit.
        .with(filter)
}

/// Logs the version of the app, and on Android the model and the Android version of the phone.
///
/// Android can answer late, so the app start does not wait for the line.
fn log_start<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    let version = app.package_info().version.to_string();
    #[cfg(target_os = "android")]
    {
        use tauri_plugin_updraft::UpdraftMobileExt;

        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let phone = app.updraft_mobile().phone_info();
            let phone = phone.inspect_err(|error| {
                tracing::warn!(%error, "Could not read the names of the phone for the log");
            });
            log_versions(&version, phone.ok().as_ref());
        });
    }
    #[cfg(not(target_os = "android"))]
    log_versions(&version, None);
}

fn log_versions(version: &str, phone: Option<&PhoneInfo>) {
    let commit = option_env!("UPDRAFT_COMMIT");
    let android = phone.map(|phone| &*phone.android_version);
    let phone = phone.map(|phone| format!("{} {}", phone.manufacturer, phone.model));
    tracing::info!(version, commit, phone, android, "Updraft started");
}

/// Asks the platform plugin for a foreground session, prompting for location
/// access on the way. The session reports every fix its receiver produces on
/// `fixes`.
///
/// The prompts include the microphone if the pilot wants the engine noise
/// level. After the prompts, the microphone follows this setting of `driver`.
///
/// The Quit action of the session notification runs the same quit sequence
/// as the `quit` command.
///
/// Android only allows a foreground service to start while an activity is
/// visible, which is why this runs from `setup` rather than from wherever the
/// first fix is needed. The call blocks until the pilot has answered the
/// permission prompt, so it cannot run on the thread that has to show it.
#[cfg(target_os = "android")]
fn start_session<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    driver: driver::DriverHandle,
    fixes: tauri::ipc::Channel,
) {
    use tauri_plugin_updraft::UpdraftMobileExt;

    let quit_app = app.clone();
    let quit_requests = tauri::ipc::Channel::new(move |_| {
        tracing::info!("Quitting at the pilot's request from the notification");
        let app = quit_app.clone();
        tauri::async_runtime::spawn(async move { quit::end_app(&app).await });
        Ok(())
    });
    let mut is_enabled = engine_noise::follow_setting(&driver);
    tauri::async_runtime::spawn(async move {
        let setting = is_enabled.wait_for(Option::is_some).await;
        let microphone = setting.is_ok_and(|it| *it == Some(true));
        let session_app = app.clone();
        let start = tauri::async_runtime::spawn_blocking(move || {
            let mobile = session_app.updraft_mobile();
            log_session_start(mobile.start_session(fixes, quit_requests, microphone));
        });
        let _ = start.await;
        let recorder = app.state::<debug_recording::DebugRecorder>();
        let blocks = engine_noise::sound_channel(driver, recorder.inner().clone());
        engine_noise::run_microphone(app, is_enabled, blocks).await;
    });
}

/// Starts what the pilot allowed in the Android settings since the last session start.
#[cfg(target_os = "android")]
fn resume_session(app: tauri::AppHandle) {
    use tauri_plugin_updraft::UpdraftMobileExt;

    tauri::async_runtime::spawn_blocking(move || {
        if let Some(result) = app.updraft_mobile().resume_session().transpose() {
            log_session_start(result);
        }
    });
}

#[cfg(target_os = "android")]
fn log_session_start(
    result: tauri_plugin_updraft::Result<tauri_plugin_updraft::InternalGpsStatus>,
) {
    use tauri_plugin_updraft::InternalGpsStatus;

    match result {
        Ok(InternalGpsStatus::Running | InternalGpsStatus::LocationOff) => {
            tracing::info!("Background session started with the internal GPS");
        }
        Ok(InternalGpsStatus::PermissionDenied) => {
            tracing::info!("Background session started without location access");
        }
        Ok(InternalGpsStatus::Unavailable { reason }) => {
            tracing::warn!(%reason, "Background session started, but the internal GPS could not");
        }
        Err(error) => tracing::error!(%error, "Failed to start the background session"),
    }
}

/// Asks the platform plugin to report the default network to `state`.
///
/// The plugin answers on the thread that shows the app, so this does not wait for it.
#[cfg(target_os = "android")]
fn start_network_reports<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    state: watch::Sender<NetworkState>,
) {
    use tauri_plugin_updraft::UpdraftMobileExt;

    let reports = connectivity::report_channel(state.clone());
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = app.updraft_mobile().start_network_reports(reports) {
            tracing::warn!(%error, "Could not observe the network state");
            state.send_replace(NetworkState::Unknown);
        }
    });
}

/// Tells the session, the IGC log, and the online services that the pilot sees the app again.
#[cfg(target_os = "android")]
fn resume(app: &tauri::AppHandle) {
    resume_session(app.clone());
    app.state::<igc_log::IgcLogWriter>().resume();
    app.state::<Arc<flarmnet::FlarmnetService>>().check_due();
    app.state::<Arc<ogn::OgnService>>().set_foreground(true);
}

/// Installs the process-wide TLS provider.
///
/// `reqwest` is built without a default TLS provider. Each client without its own TLS
/// configuration, including clients in dependencies, uses the process-wide provider and panics if
/// there is none.
fn install_tls_provider() {
    // An error means that a provider is already installed, which is sufficient.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}

fn context<R: tauri::Runtime>() -> tauri::Context<R> {
    tauri::generate_context!()
}

/// Loads the stored data, starts the workers, and manages all state that commands and resource
/// requests use.
///
/// While `network` is [`NetworkState::Unavailable`], no worker sends a request.
///
/// # Errors
///
/// Returns an error when the airspace or waypoint files cannot be listed, when a thread or an HTTP
/// client cannot start, or when the driver stops.
fn manage_state<R: tauri::Runtime>(
    app: &tauri::App<R>,
    config_directory: &Path,
    data_directory: &Path,
    log_directory: PathBuf,
    network: watch::Sender<NetworkState>,
) -> Result<(), Box<dyn std::error::Error>> {
    app.manage(log_files::LogDirectory(log_directory));
    enroute::set_up(app, data_directory);

    let settings_file = settings::SettingsFile::new(config_directory.to_owned());
    let mut snapshot = settings_file.load();
    if developer_mode::is_always_on(app.package_info()) {
        snapshot.settings.developer_mode = true;
    }
    let aircraft_file = aircraft::AircraftFile::new(config_directory.to_owned());
    let aircraft = aircraft_file.load();
    let pilots_file = pilots::PilotsFile::new(config_directory.to_owned());
    let pilots = pilots_file.load();
    let traffic_records_file =
        traffic_records::TrafficRecordsFile::new(config_directory.to_owned());
    let traffic_records = traffic_records_file.load();
    let values_of_the_day_file =
        values_of_the_day::ValuesOfTheDayFile::new(config_directory.to_owned());
    let values_of_the_day = values_of_the_day_file.load();
    let airspace = airspace_commands::set_up(app, data_directory)?;
    basemap::set_up(app, data_directory);
    let elevations = terrain::set_up(app, data_directory);
    let contest_elevation = elevations.sampler();

    let recorder = debug_recording::set_up(app, data_directory)?;
    let (igc_log, write_igc_log): (_, driver::WriteIgcLogFn) =
        if cfg!(any(desktop, target_os = "android")) {
            let (igc_log, writer) = igc_log::set_up(app, data_directory, network.subscribe())?;
            (Some(igc_log), Box::new(move |write| writer.write(write)))
        } else {
            (None, Box::new(|_| {}))
        };

    let (handle, contest_worker) = {
        let app_handle = app.handle().clone();
        let transport_recorder = recorder.clone();
        let recording_path = data_directory.join("state.sqlite");
        let (recording, record) = flight_recording::load(recording_path.clone());
        app.manage(flight_recording::FlightRecordingPath(recording_path));
        let (contest_worker, score) = contest::ContestWorker::new(&recording);
        let handle = driver::Driver::start(
            driver::StoredState {
                settings: snapshot,
                aircraft,
                pilots,
                traffic_records,
                airspace,
                values_of_the_day,
                recording,
                igc_log,
            },
            driver::Callbacks {
                open: Box::new(move |device_id, spec, position, handle| {
                    let app = app_handle.clone();
                    transport::open(device_id, spec, position, handle, app, &transport_recorder)
                }),
                persist_settings: Box::new(settings_file.writer()),
                persist_aircraft: Box::new(aircraft_file.writer()),
                persist_pilots: Box::new(pilots_file.writer()),
                persist_traffic_records: Box::new(traffic_records_file.writer()),
                persist_values_of_the_day: Box::new(values_of_the_day_file.writer()),
                record: Box::new(move |write| {
                    score(write);
                    record(write);
                }),
                write_igc_log,
                elevations,
            },
            std::time::Duration::from_millis(100),
            tauri::async_runtime::handle().inner().clone(),
        )?;
        (handle, contest_worker)
    };
    contest_worker.start(handle.clone(), move |sample| {
        contest_elevation(sample.position)
    })?;
    #[cfg(target_os = "android")]
    recorder.connect_microphone(app.handle().clone(), config_directory);
    #[cfg(target_os = "android")]
    internal_sensors::start_barometer(
        app.handle().clone(),
        internal_sensors::barometer_channel(handle.clone(), recorder.barometer()),
    );
    recorder.follow_setting(&handle);

    let task_file = task::set_up(app, config_directory, &handle)?;
    let navigation_file = navigation::set_up(app, config_directory, &handle)?;
    task_file.start(handle.clone(), navigation_file);
    pinned_targets::set_up(app, config_directory, &handle)?;

    app.manage(network.clone());
    let modes = Arc::new(modes::Modes::start(handle.clone())?);
    app.manage(modes.clone());
    waypoints::commands::set_up(app, data_directory, modes.clone())?;
    audio_vario::set_up(modes.shown_driver())?;
    flarmnet::set_up(app, data_directory, modes, network.subscribe())?;
    ogn::set_up(app, data_directory, handle.clone(), network.subscribe())?;
    weather::set_up(app, data_directory, &handle, &network.subscribe())?;

    app.manage(waypoints::arrival_stream::ArrivalStreams::default());
    let file_picker = file_picker::TauriFileBytesPicker::new(app.handle().clone());
    let file_picker: file_picker::FileBytesPickerState = Box::new(file_picker);
    app.manage(file_picker);
    app.manage(data_import::DataImportState::default());
    app.manage(quit::Quit::default());
    app.manage(replay::ReplayOpening::default());

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    install_tls_provider();

    tauri::Builder::default()
        .register_asynchronous_uri_scheme_protocol("updraft", updraft_uri::handle_updraft_uri)
        .invoke_handler(tauri::generate_handler![
            developer_mode::is_developer_mode_always_on,
            ipc::bonded_bluetooth_devices,
            ipc::internal_gps_status,
            ipc::microphone_access,
            ipc::request_microphone_access,
            enroute::catalog::refresh_enroute_catalog,
            enroute::catalog::commands::subscribe_enroute_catalog,
            data_download::get_enroute_basemap_updates,
            data_download::get_enroute_terrain_updates,
            enroute::catalog::commands::unsubscribe_enroute_catalog,
            enroute::commands::subscribe_enroute_downloads,
            enroute::commands::unsubscribe_enroute_downloads,
            enroute::commands::cancel_enroute_download,
            data_download::download_enroute_files,
            basemap::commands::subscribe_basemaps,
            basemap::commands::get_basemap_file_details,
            terrain::commands::get_terrain_file_details,
            basemap::commands::unsubscribe_basemaps,
            basemap::commands::set_basemap_enabled,
            basemap::commands::remove_basemap,
            terrain::commands::subscribe_terrain,
            terrain::commands::unsubscribe_terrain,
            terrain::commands::set_terrain_enabled,
            terrain::commands::remove_terrain,
            data_import::select_data_file,
            data_import::import_data_file,
            data_import::discard_data_file,
            waypoints::commands::remove_waypoints,
            waypoints::commands::set_waypoints_enabled,
            waypoints::arrival_stream::start_arrivals,
            waypoints::arrival_stream::update_arrival_viewport,
            waypoints::arrival_stream::stop_arrivals,
            ogn::set_traffic_viewport,
            ogn::flight::load_weglide_flight_track,
            ogn::flight::load_weglide_glider,
            ogn::flight::load_weglide_picture,
            ogn::flight::stored_weglide_flight_track,
            ogn::status::subscribe_ogn_status,
            ogn::status::unsubscribe_ogn_status,
            weather::select_weather_image,
            weather::set_weather_viewport,
            igc_log::commands::delete_igc_log,
            igc_log::commands::list_igc_logs,
            igc_log::commands::share_igc_log,
            igc_log::commands::stop_igc_log,
            igc_log::commands::subscribe_igc_log_status,
            igc_log::commands::unsubscribe_igc_log_status,
            weather::subscribe_weather_layer,
            weather::unsubscribe_weather_layer,
            airspace_commands::remove_airspace,
            airspace_commands::set_airspace_enabled,
            ipc::change_setting,
            ipc::set_automatic_locale,
            aircraft::get_aircraft_presets,
            aircraft::suggest_aircraft,
            aircraft::add_aircraft,
            aircraft::add_aircraft_configuration,
            aircraft::select_aircraft,
            aircraft::change_aircraft,
            aircraft::change_load,
            aircraft::preview_polar,
            aircraft::calculate_vne_table,
            aircraft::remove_aircraft,
            aircraft::remove_aircraft_configuration,
            pilots::change_pilot,
            traffic_records::set_buddy_color,
            traffic_records::set_entered_values,
            ipc::set_navigation_target,
            inspection::inspect_position,
            airspace_distance::airspace_distance,
            nearby_features::nearby_features,
            task::change_task,
            task::preview_target,
            task::open_task,
            task::open_new_task,
            task::copy_task,
            task::copy_task_at_takeoff,
            task::remove_task,
            task::undo_task_removal,
            task::rename_task,
            task::save_task,
            pinned_targets::pin_target,
            pinned_targets::unpin_target,
            ipc::set_mac_cready,
            ipc::use_automatic_mac_cready,
            ipc::set_engine_run_removed,
            ipc::start_new_flight,
            ipc::continue_flight,
            ipc::set_bugs,
            ipc::set_water,
            ipc::set_tank_water,
            ipc::set_water_dump,
            ipc::set_qnh,
            ipc::add_external_device,
            ipc::delete_external_device,
            ipc::reorder_external_devices,
            ipc::edit_external_device,
            ipc::set_external_device_enabled,
            log_files::list_log_files,
            log_files::share_log_file,
            debug_recording::commands::set_debug_audio,
            debug_recording::commands::list_debug_recordings,
            debug_recording::commands::delete_debug_recording,
            debug_recording::commands::share_debug_recording,
            debug_recording::commands::subscribe_debug_recording_status,
            debug_recording::commands::unsubscribe_debug_recording_status,
            replay::open_replay,
            replay::replay_debug_recording,
            replay::replay_igc_log,
            replay::cancel_replay,
            replay::set_replay_playing,
            replay::step_replay,
            replay::seek_replay,
            replay::set_replay_speed,
            replay::confirm_replay_clock,
            replay::stop_replay,
            ipc::subscribe,
            ipc::log_frontend_error,
            ipc::quit,
        ])
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updraft::init())
        .setup(|app| {
            init_tracing(app.handle());
            log_start(app.handle());
            http::set_app_version(app.package_info().version.to_string());
            let network = watch::Sender::new(NetworkState::Unknown);
            #[cfg(target_os = "android")]
            start_network_reports(app.handle().clone(), network.clone());
            let config_directory = app.path().app_config_dir()?;
            let data_directory = app.path().app_data_dir()?;
            let log_directory = app.path().app_log_dir()?;
            manage_state(
                app,
                &config_directory,
                &data_directory,
                log_directory,
                network,
            )?;

            let catalog = app.state::<Arc<enroute::catalog::CatalogService>>();
            let catalog = catalog.inner().clone();
            tauri::async_runtime::spawn(async move { catalog.refresh().await });

            // `manage_state()` must run before this point. Android can load the
            // page while this closure runs.
            // A request for missing state fails or panics, and the page does
            // not retry its topic subscription. `"create": false` in
            // `tauri.conf.json` stops Tauri from building the window earlier.
            for config in &app.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(app.handle(), config)?.build()?;
            }

            #[cfg(target_os = "android")]
            {
                let driver = app.state::<Arc<modes::Modes>>().normal().clone();
                let recording = app.state::<debug_recording::DebugRecorder>().internal_gps();
                let fixes = session::fix_channel(driver.clone(), recording);
                start_session(app.handle().clone(), driver, fixes);
            }

            Ok(())
        })
        .build(context())
        .expect("error while building tauri application")
        .run(|_app, event| match event {
            #[cfg(target_os = "android")]
            tauri::RunEvent::ActivityRequested { activity_id, .. } => {
                activity::attach_window(_app, activity_id);
                // Tauri does not report the first resume of an activity.
                resume(_app);
            }
            #[cfg(target_os = "android")]
            tauri::RunEvent::WindowEvent {
                event: tauri::WindowEvent::Resumed,
                ..
            } => resume(_app),
            #[cfg(target_os = "android")]
            tauri::RunEvent::WindowEvent {
                event: tauri::WindowEvent::Suspended,
                ..
            } => _app.state::<Arc<ogn::OgnService>>().set_foreground(false),
            #[cfg(target_os = "android")]
            tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } => {
                // tao's Android event loop calls `std::process::exit` when the
                // last window closes, which kills the foreground service with
                // it. A session has to outlive the activity that started it.
                // A deliberate quit ends the process through the platform
                // instead, which this arm never sees. See `ipc::quit`.
                api.prevent_exit();
            }
            tauri::RunEvent::Exit => tauri::async_runtime::block_on(quit::shut_down(_app)),
            _ => {}
        });
}

// Tauri provides `App::run_iteration()` only on desktop.
#[cfg(all(test, desktop))]
mod tests {
    use super::*;
    use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Mutex;
    use std::time::Duration;
    use tracing::level_filters::LevelFilter;
    use updraft_core::{Settings, Topic};

    #[test]
    #[expect(deprecated, reason = "`run()` does not return with the mock runtime")]
    fn no_window_exists_before_setup() {
        let (sender, receiver) = std::sync::mpsc::channel();
        let builder = tauri::test::mock_builder().setup(move |app| {
            sender.send(app.webview_windows().len())?;
            Ok(())
        });
        let mut app = assert_ok!(builder.build(context()));
        app.run_iteration(|_, _| {});

        assert_eq!(assert_ok!(receiver.try_recv()), 0);
    }

    /// Returns the content of the only file in `directory`.
    fn read_log(directory: &Path) -> String {
        let mut files = assert_ok!(std::fs::read_dir(directory));
        let file = assert_ok!(assert_some!(files.next()));
        assert_none!(files.next());
        assert_ok!(std::fs::read_to_string(file.path()))
    }

    #[test]
    fn an_event_is_in_the_log_file_when_the_log_call_returns() {
        let directory = assert_ok!(tempfile::tempdir());
        let filter = EnvFilter::new("info");
        let subscriber = subscriber(filter, std::io::sink, Some(directory.path()));

        let log = tracing::subscriber::with_default(subscriber, || {
            tracing::info!("The glider landed");
            read_log(directory.path())
        });

        assert!(log.ends_with(" The glider landed\n"), "{log:?}");
    }

    /// Without this limit, dependencies send each `trace!` record of the `log` crate to the filter.
    #[test]
    fn the_filter_sets_the_highest_log_level() {
        let directory = assert_ok!(tempfile::tempdir());
        let filter = EnvFilter::new("info");
        let subscriber = subscriber(filter, std::io::sink, Some(directory.path()));

        assert_some_eq!(subscriber.max_level_hint(), LevelFilter::INFO);
    }

    #[test]
    fn a_panic_is_in_the_log_file_and_not_twice_in_the_system_log() {
        let directory = assert_ok!(tempfile::tempdir());
        let system_log = assert_ok!(tempfile::NamedTempFile::new());
        let system_writer = Arc::new(assert_ok!(system_log.reopen()));
        let filter = EnvFilter::new("info");
        let subscriber = subscriber(filter, system_writer, Some(directory.path()));
        panic_log::install_hook();

        tracing::subscriber::with_default(subscriber, || {
            assert_err!(std::panic::catch_unwind(|| panic!("Broken\nwing")));
            tracing::info!("The glider landed");
        });

        let log = read_log(directory.path());
        let lines: Vec<_> = log.lines().collect();
        let thread = std::thread::current();
        let thread = assert_some!(thread.name());
        let entry = format!(r#" A thread panicked thread="{thread}" location="#) + file!();
        assert!(lines[0].contains(&entry), "{log}");
        assert!(lines[0].ends_with(r#" reason="Broken\nwing""#), "{log}");
        assert!(lines[1].ends_with(" Backtrace of the panic:"), "{log}");
        assert!(
            lines[2..].iter().any(|line| line.contains(module_path!())),
            "{log}"
        );
        assert!(log.ends_with(" The glider landed\n"), "{log}");

        // The default hook writes the panic to the standard error output, and not to this file.
        let system_log = assert_ok!(std::fs::read_to_string(system_log.path()));
        assert_eq!(system_log.lines().count(), 1, "{system_log}");
        assert!(system_log.contains("The glider landed"), "{system_log}");
    }

    #[test]
    #[tracing_test::traced_test]
    fn the_start_line_has_the_versions_of_the_app_and_of_the_phone() {
        let phone = PhoneInfo {
            manufacturer: "samsung".to_owned(),
            model: "SM-S911B".to_owned(),
            android_version: "16".to_owned(),
            gnss_receiver: None,
            barometer: None,
        };
        log_versions("1.2.3", Some(&phone));
        log_versions("1.2.3", None);

        let commit = option_env!("UPDRAFT_COMMIT");
        let commit = commit.map_or_else(String::new, |commit| format!(r#" commit="{commit}""#));
        let app = format!(r#"Updraft started version="1.2.3"{commit}"#);
        let with_phone = format!(r#"{app} phone="samsung SM-S911B" android="16""#);
        logs_assert(|lines: &[&str]| {
            let ends = [with_phone.as_str(), app.as_str()];
            let matches = lines
                .iter()
                .zip(ends)
                .filter(|(line, end)| line.ends_with(end));
            let complete = lines.len() == ends.len() && matches.count() == ends.len();
            complete.then_some(()).ok_or_else(|| format!("{lines:#?}"))
        });
    }

    /// Lists for each type whether `$app` manages it. The key is the type without module paths.
    macro_rules! managed {
        ($app:expr, $($state:ty),+ $(,)?) => {
            BTreeMap::from([$((
                without_paths(stringify!($state)),
                $app.try_state::<$state>().is_some(),
            )),+])
        };
    }

    #[test]
    fn a_debug_build_starts_in_developer_mode() {
        install_tls_provider();
        let directory = assert_ok!(tempfile::tempdir());
        assert_ok!(std::fs::write(
            directory.path().join("settings.json"),
            r#"{"developerMode":false,"debugPanel":true}"#,
        ));
        let app = assert_ok!(tauri::test::mock_builder().build(context()));
        assert_ok!(manage_state(
            &app,
            directory.path(),
            &directory.path().join("data"),
            directory.path().join("logs"),
            watch::Sender::new(NetworkState::Unavailable),
        ));

        let (sender, receiver) = std::sync::mpsc::channel();
        let modes = app.state::<Arc<modes::Modes>>();
        modes.normal().subscribe(Box::new(move |topic| {
            if let Topic::Settings(settings) = topic {
                let _ = sender.send(*settings);
            }
            true
        }));

        let settings = assert_ok!(receiver.recv_timeout(Duration::from_secs(2)));
        let expected = Settings {
            developer_mode: true,
            debug_panel: true,
            ..Settings::default()
        };
        assert_eq!(settings, expected);
    }

    /// Commands and resource requests fail or panic when their state is missing, and Tauri cannot
    /// list the state that they need. The source files therefore show whether the list is complete.
    #[test]
    fn all_state_in_the_source_files_is_managed() {
        install_tls_provider();
        let directory = assert_ok!(tempfile::tempdir());
        let app = assert_ok!(tauri::test::mock_builder().build(context()));
        assert_ok!(manage_state(
            &app,
            &directory.path().join("config"),
            &directory.path().join("data"),
            directory.path().join("logs"),
            watch::Sender::new(NetworkState::Unavailable),
        ));

        let managed = managed!(
            app,
            Arc<Mutex<basemap::Basemaps>>,
            Arc<Mutex<terrain::Terrain>>,
            Arc<debug_recording::commands::StatusChannels>,
            Arc<enroute::catalog::CatalogService>,
            Arc<flarmnet::FlarmnetService>,
            Arc<modes::Modes>,
            Arc<ogn::OgnService>,
            Arc<task::TaskFile>,
            airspace_commands::AirspaceCommandState,
            data_import::DataImportState,
            debug_recording::DebugRecorder,
            enroute::catalog::commands::CatalogSubscriptions,
            enroute::commands::DownloadCommands,
            file_picker::FileBytesPickerState,
            flight_recording::FlightRecordingPath,
            igc_log::IgcLogWriter,
            igc_log::commands::IgcLogSubscriptions,
            log_files::LogDirectory,
            navigation::NavigationFile,
            ogn::flight::WeglideClient,
            ogn::status::OgnSubscriptions,
            pinned_targets::PinnedTargetsFile,
            quit::Quit,
            replay::ReplayOpening,
            waypoints::arrival_stream::ArrivalStreams,
            waypoints::commands::WaypointCommandState,
            weather::WeatherLayers,
        );

        let mut used = BTreeSet::new();
        let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        assert_ok!(collect_used_state(&sources, &mut used));
        let listed: BTreeSet<_> = managed.keys().cloned().collect();
        assert_eq!(
            listed, used,
            "the list must match the state in the source files"
        );

        let missing: Vec<_> = managed.iter().filter(|(_, managed)| !**managed).collect();
        assert!(
            missing.is_empty(),
            "`manage_state()` must manage {missing:?}"
        );
    }

    /// Collects each `T` of `State<'_, T>` and `state::<T>()` outside of the tests.
    ///
    /// The test module must be the last item of its file.
    fn collect_used_state(directory: &Path, used: &mut BTreeSet<String>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(directory)? {
            let path = entry?.path();
            if path.is_dir() {
                collect_used_state(&path, used)?;
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && !path.ends_with("tests.rs")
            {
                let source = std::fs::read_to_string(&path)?;
                let source = source.split("\nmod tests {").next().unwrap_or_default();
                for marker in [" State<", ":State<", "state::<"] {
                    used.extend(source.split(marker).skip(1).map(first_type));
                }
            }
        }
        Ok(())
    }

    /// Returns the type before the `>` that closes the generic arguments, without a lifetime.
    fn first_type(arguments: &str) -> String {
        let mut depth = 1;
        let end = arguments.find(|character| {
            match character {
                '<' => depth += 1,
                '>' => depth -= 1,
                _ => {}
            }
            depth == 0
        });
        let arguments = arguments[..end.unwrap_or(arguments.len())].trim();
        let state = match arguments.split_once(',') {
            Some((lifetime, state)) if lifetime.starts_with('\'') => state,
            _ => arguments,
        };
        without_paths(state)
    }

    /// Removes the module paths and the whitespace, so `Arc<modes::Modes>` becomes `Arc<Modes>`.
    fn without_paths(state: &str) -> String {
        let parts = state.split_inclusive(['<', '>', ',']);
        let names = parts.map(|part| part.rsplit("::").next().unwrap_or(part).trim());
        names.collect()
    }
}
