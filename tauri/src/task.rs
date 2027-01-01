use crate::driver::{DriverHandle, DriverStopped};
use crate::json_file;
use crate::modes::{CommandMode, NormalMode};
use crate::terrain::{Terrain, sample_elevation};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::Manager as _;
use updraft_core::{
    ChangeTask, CopyTask, CopyTaskAtTakeoff, GetTasks, LatLon, NavigationTarget, OpenNewTask,
    OpenTask, PreviewTarget, RemoveTask, RenameTask, RestoreTasks, TargetPreview, Task,
    TaskCommand, TaskId, TaskName, TaskTargetElevation, Tasks, UndoTaskRemoval,
};
use uuid::Uuid;

/// Restores the saved tasks and manages their file.
///
/// [`TaskFile::start()`] must follow, so that the app also saves the changes that the core makes.
///
/// # Errors
///
/// Returns an error when the driver stops.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    config_directory: &Path,
    driver: &DriverHandle,
) -> Result<Arc<TaskFile>, DriverStopped> {
    let file = Arc::new(TaskFile::new(config_directory.to_owned()));
    tauri::async_runtime::block_on(driver.send(RestoreTasks(file.load())))?;
    app.manage(file.clone());
    Ok(file)
}

/// The content of the task file.
#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredTasks {
    /// The open task, or `None` when the file has no valid one.
    open: Option<Task>,
    #[serde(default)]
    others: Vec<Task>,
    /// See [`PublishedTask::at_takeoff`](updraft_core::PublishedTask::at_takeoff).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at_takeoff: Option<Task>,
}

pub struct TaskFile {
    path: PathBuf,
    changes: tokio::sync::Mutex<()>,
}

impl TaskFile {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            path: directory.join("tasks.json"),
            changes: Default::default(),
        }
    }

    /// Loads the tasks without the invalid points and without the invalid zones of the other points.
    ///
    /// Without a stored open task, this creates an empty one.
    pub fn load(&self) -> Tasks {
        let stored = json_file::load_or_rename(&self.path, "tasks");
        let StoredTasks {
            open,
            others,
            at_takeoff,
        } = stored.unwrap_or_default();
        let open = open.unwrap_or_else(|| Task {
            id: new_id(),
            ..Default::default()
        });
        Tasks {
            open,
            others,
            at_takeoff,
        }
    }

    pub fn start(
        self: &Arc<Self>,
        handle: DriverHandle,
        navigation: crate::navigation::NavigationFile,
    ) {
        let (changes, mut receiver) = tokio::sync::watch::channel(());
        let initial = std::sync::atomic::AtomicBool::new(true);
        handle.subscribe(Box::new(move |topic| {
            if matches!(topic, updraft_core::Topic::Task(_))
                && !initial.swap(false, std::sync::atomic::Ordering::Relaxed)
            {
                changes.send_replace(());
            }
            !changes.is_closed()
        }));
        let file = self.clone();
        tauri::async_runtime::spawn(async move {
            while receiver.changed().await.is_ok() {
                if let Err(error) = persist(&file, &navigation, &handle).await {
                    tracing::warn!(%error, "Task persistence worker stopped");
                    break;
                }
            }
        });
    }

    pub async fn save(&self, handle: &DriverHandle) -> Result<bool, String> {
        let tasks = handle.send(GetTasks).await;
        let tasks = tasks.map_err(|error| error.to_string())?;
        let tasks = StoredTasks {
            open: Some(tasks.open),
            others: tasks.others,
            at_takeoff: tasks.at_takeoff,
        };
        let path = self.path.clone();
        match tauri::async_runtime::spawn_blocking(move || {
            crate::navigation::save_target_file(path, &tasks)
        })
        .await
        {
            Ok(Ok(())) => Ok(true),
            error => {
                tracing::warn!(?error, "Could not save tasks");
                Ok(false)
            }
        }
    }
}

fn new_id() -> TaskId {
    TaskId(Uuid::new_v4())
}

#[tauri::command]
pub async fn change_task(
    task_id: TaskId,
    command: TaskCommand,
    mode: CommandMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    mode.driver
        .send(ChangeTask::new(task_id, command))
        .await
        .map_err(|error| error.to_string())?
        .map_err(str::to_owned)?;
    persist_mode(&file, &navigation, &mode).await
}

/// Returns the values for the target of an AAT area at another place, such as the place below the finger of the pilot. This
/// does not change the task. After a terrain read failure, the target has no arrival height.
///
/// # Errors
///
/// Returns an error when the task with this ID is not open, when the point is not an area, when the position is not valid,
/// or when the driver stopped.
#[tauri::command]
pub async fn preview_target(
    task_id: TaskId,
    id: u32,
    position: LatLon,
    mode: CommandMode,
    terrain: tauri::State<'_, Arc<Mutex<Terrain>>>,
) -> Result<TargetPreview, String> {
    let input = PreviewTarget::new(task_id, id, position);
    let preview = mode.driver.send(input).await;
    let preview = preview.map_err(|error| error.to_string())??;
    let navigation = preview.navigation.as_ref();
    let to_task = navigation.filter(|it| it.target == NavigationTarget::Task);
    let Some(position) = to_task.and_then(|navigation| navigation.position) else {
        return Ok(preview);
    };
    // Only the first preview tells where the target is. It can be at the edge of the area, and a target of a later area
    // also moves the automatic target of the next one.
    let meters = sample_elevation(&terrain, position.into()).await;
    let meters = meters.unwrap_or_else(|error| {
        // A drag asks for many previews each second. The driver warns when the target stays at such a place.
        tracing::debug!(%error, "Could not sample the terrain at a previewed target");
        None
    });
    let input = input.with_elevation(TaskTargetElevation { position, meters });
    let preview = mode.driver.send(input).await;
    Ok(preview.map_err(|error| error.to_string())??)
}

/// Opens another task. Returns `false` when the app could not save this.
///
/// # Errors
///
/// Returns an error in a replay, when there is no task with this ID, or when the driver stopped.
#[tauri::command]
pub async fn open_task(
    task_id: TaskId,
    mode: NormalMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    let opened = mode.driver.send(OpenTask(task_id)).await;
    opened.map_err(|error| error.to_string())??;
    persist(&file, &navigation, &mode.driver).await
}

/// Opens a new empty task. Returns `false` when the app could not save this.
///
/// # Errors
///
/// Returns an error in a replay, or when the driver stopped.
#[tauri::command]
pub async fn open_new_task(
    mode: NormalMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    let opened = mode.driver.send(OpenNewTask(new_id())).await;
    opened.map_err(|error| error.to_string())?;
    persist(&file, &navigation, &mode.driver).await
}

/// Opens a copy of a task. Returns `false` when the app could not save this.
///
/// # Errors
///
/// Returns an error in a replay, when there is no task with a point and with this ID, or when the driver
/// stopped.
#[tauri::command]
pub async fn copy_task(
    task_id: TaskId,
    mode: NormalMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    let copy = CopyTask {
        id: task_id,
        copy_id: new_id(),
    };
    let copied = mode.driver.send(copy).await;
    copied.map_err(|error| error.to_string())??;
    persist(&file, &navigation, &mode.driver).await
}

/// Opens a copy of the task at takeoff. Returns `false` when the app could not save this.
///
/// # Errors
///
/// Returns an error in a replay, when there is no task at takeoff, or when the driver stopped.
#[tauri::command]
pub async fn copy_task_at_takeoff(
    mode: NormalMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    let copied = mode.driver.send(CopyTaskAtTakeoff(new_id())).await;
    copied.map_err(|error| error.to_string())??;
    persist(&file, &navigation, &mode.driver).await
}

/// Removes a task. An empty task opens when it was the open one. Returns `false` when the app could not
/// save this.
///
/// # Errors
///
/// Returns an error in a replay, when there is no task with a point and with this ID, or when the driver
/// stopped.
#[tauri::command]
pub async fn remove_task(
    task_id: TaskId,
    mode: NormalMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    let removal = RemoveTask {
        id: task_id,
        empty_id: new_id(),
    };
    let removed = mode.driver.send(removal).await;
    removed.map_err(|error| error.to_string())??;
    persist(&file, &navigation, &mode.driver).await
}

/// Brings a removed task back to the tasks that are not open. Returns `false` when the app could not save
/// this.
///
/// # Errors
///
/// Returns an error in a replay, when the pilot removed no task with this ID since the start of the app, or
/// when the driver stopped.
#[tauri::command]
pub async fn undo_task_removal(
    task_id: TaskId,
    mode: NormalMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    let restored = mode.driver.send(UndoTaskRemoval(task_id)).await;
    restored.map_err(|error| error.to_string())??;
    persist(&file, &navigation, &mode.driver).await
}

/// Changes the name of a task, or removes it without a `name`. Returns `false` when the app could not save
/// this.
///
/// # Errors
///
/// Returns an error in a replay, when there is no task with this ID, or when the driver stopped.
#[tauri::command]
pub async fn rename_task(
    task_id: TaskId,
    name: Option<TaskName>,
    mode: NormalMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    let renamed = mode.driver.send(RenameTask { id: task_id, name }).await;
    renamed.map_err(|error| error.to_string())??;
    persist(&file, &navigation, &mode.driver).await
}

#[tauri::command]
pub async fn save_task(
    mode: CommandMode,
    file: tauri::State<'_, Arc<TaskFile>>,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    persist_mode(&file, &navigation, &mode).await
}

/// Saves the tasks of normal mode. An overlay saves nothing, which also counts as a success.
async fn persist_mode(
    file: &TaskFile,
    navigation: &crate::navigation::NavigationFile,
    mode: &CommandMode,
) -> Result<bool, String> {
    if !mode.is_normal() {
        return Ok(true);
    }
    persist(file, navigation, &mode.driver).await
}

async fn persist(
    file: &TaskFile,
    navigation: &crate::navigation::NavigationFile,
    handle: &DriverHandle,
) -> Result<bool, String> {
    let _guard = file.changes.lock().await;
    let task_saved = file.save(handle).await?;
    let navigation_saved = navigation.save_current(handle).await?;
    let saved = task_saved && navigation_saved;
    handle
        .send(updraft_core::SetTaskSaveFailed(!saved))
        .await
        .map_err(|error| error.to_string())?;
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::{Callbacks, Driver, StoredState, tests::flown_samples};
    use crate::flight_recording::StoredRecording;
    use crate::terrain::{self, tests::terrain_at_100_meters};
    use crate::test_support::{invoke, spawn_driver};
    use claims::{assert_ok, assert_ok_eq, assert_some};
    use serde_json::json;
    use std::time::Duration;
    use tauri::Manager;
    use updraft_core::{Topic, UtcInstant};

    /// Returns an app with the commands for tasks. It saves the tasks and the targets in `directory`.
    fn task_app(directory: &Path, driver: &DriverHandle) -> tauri::App<tauri::test::MockRuntime> {
        task_app_with_terrain(directory, driver, Terrain::default())
    }

    fn task_app_with_terrain(
        directory: &Path,
        driver: &DriverHandle,
        terrain: Terrain,
    ) -> tauri::App<tauri::test::MockRuntime> {
        let navigation = crate::navigation::NavigationFile::new(directory.to_owned());
        tauri::test::mock_builder()
            .manage(Arc::new(TaskFile::new(directory.to_owned())))
            .manage(navigation)
            .manage(crate::test_support::modes(driver.clone()))
            .manage(Arc::new(Mutex::new(terrain)))
            .invoke_handler(tauri::generate_handler![
                change_task,
                preview_target,
                open_task,
                open_new_task,
                copy_task,
                copy_task_at_takeoff,
                remove_task,
                undo_task_removal,
                rename_task,
                save_task
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap()
    }

    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn commands_save_the_route_and_primary_selection() {
        let directory = assert_ok!(tempfile::tempdir());
        let driver = spawn_driver(
            Default::default(),
            updraft_core::AirspaceState::none_at_startup(),
        );
        let app = task_app(directory.path(), &driver);
        let point = |id, name| json!({"id":id,"target":{"type":"waypoint","name":name,"latitudeDegrees":50.,"longitudeDegrees":6.,"elevationMeters":100.}});
        let mut zone = json!({"style":"symmetrical","r1Meters":3000.,"a1Degrees":180.,"r2Meters":0.,"a2Degrees":0.,"a12Degrees":0.,"line":false,"distanceToEdge":false});
        let free_point = json!({"id":1,"target":{"type":"mapPosition","latitudeDegrees":51.,"longitudeDegrees":6.},"elevationMeters":210.,"zone":zone});
        let points = [point(0, "Start"), free_point];
        let rules = json!({"ruleSet":"aat","minimumMinutes":150,"maximumStartHeightMeters":1500.0,"maximumStartSpeedMetersPerSecond":47.25,"minimumFinishHeightMeters":548.64});
        assert_eq!(
            assert_ok!(invoke(
                &app,
                "change_task",
                json!({"taskId":TaskId::default(),"command":{"type":"edit","points":points,"rules":rules}})
            )),
            json!(true)
        );
        assert_eq!(
            assert_ok!(invoke(
                &app,
                "change_task",
                json!({"taskId":TaskId::default(),"command":{"type":"select","id":1}})
            )),
            json!(true)
        );
        let saved = assert_ok!(std::fs::read_to_string(directory.path().join("tasks.json")));
        let mut saved: serde_json::Value = assert_ok!(serde_json::from_str(&saved));
        let open = assert_some!(saved["open"].as_object_mut());
        for time in ["editedAt", "declaredAt"] {
            assert_some!(open.remove(time).and_then(|it| it.as_i64()));
        }
        let task = json!({"id":TaskId::default(),"points":points,"rules":rules,"nextId":2});
        assert_eq!(saved, json!({"open":task,"others":[]}));
        zone["r1Meters"] = json!(0.);
        let mut invalid = point(0, "Start");
        invalid["zone"] = zone;
        let set_points = json!({"taskId":TaskId::default(),"command":{"type":"edit","points":[invalid],"rules":rules}});
        claims::assert_err!(invoke(&app, "change_task", set_points));
        assert_eq!(app.state::<Arc<TaskFile>>().load().open.points.len(), 2);
        claims::assert_some_eq!(
            app.state::<crate::navigation::NavigationFile>().load(),
            updraft_core::NavigationTarget::Task
        );
        assert_eq!(
            assert_ok!(invoke(
                &app,
                "change_task",
                json!({"taskId":TaskId::default(),"command":{"type":"edit","points":[],"rules":rules}})
            )),
            json!(true)
        );
        assert_eq!(app.state::<Arc<TaskFile>>().load().open.points, []);
        claims::assert_none!(app.state::<crate::navigation::NavigationFile>().load());
        let file = app.state::<Arc<TaskFile>>();
        assert_ok!(std::fs::remove_file(&file.path));
        assert_ok!(std::fs::create_dir(&file.path));
        assert_eq!(
            assert_ok!(invoke(
                &app,
                "change_task",
                json!({"taskId":TaskId::default(),"command":{"type":"edit","points":[point(0, "Extra")],"rules":rules}})
            )),
            json!(false)
        );
        assert_ok!(std::fs::remove_dir(&file.path));
        let unsaved = assert_ok!(driver.send(GetTasks).await);
        assert_eq!(
            assert_ok!(invoke(&app, "save_task", json!({}))),
            json!(true)
        );
        assert_eq!(unsaved.open.points.len(), 1);
        assert_some!(unsaved.open.declared_at);
        assert_eq!(file.load(), unsaved);
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("Could not save tasks"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn commands_open_and_save_another_task_and_a_new_one() {
        let directory = assert_ok!(tempfile::tempdir());
        let driver = spawn_driver(
            Default::default(),
            updraft_core::AirspaceState::none_at_startup(),
        );
        let app = task_app(directory.path(), &driver);
        let point = |id| json!({"id":id,"target":{"type":"mapPosition","latitudeDegrees":50.,"longitudeDegrees":6. + f64::from(id)}});
        let points = json!([point(0), point(1)]);
        let edit = json!({"type":"edit","points":points,"rules":{"ruleSet":"dmst"}});
        let change = json!({"taskId":TaskId::default(),"command":edit});
        assert_ok_eq!(invoke(&app, "change_task", change), json!(true));
        let file = app.state::<Arc<TaskFile>>();
        let first = file.load().open;

        assert_ok_eq!(invoke(&app, "open_new_task", json!({})), json!(true));
        let tasks = file.load();
        assert_ne!(tasks.open.id, first.id);
        assert_eq!(tasks.open.points, []);
        assert_eq!(tasks.open.rules, first.rules);
        assert_eq!(tasks.others, std::slice::from_ref(&first));
        let navigation = app.state::<crate::navigation::NavigationFile>();
        claims::assert_none!(navigation.load());

        let unknown = json!({"taskId":new_id()});
        claims::assert_err!(invoke(&app, "open_task", unknown));
        let open = json!({"taskId":first.id});
        assert_ok_eq!(invoke(&app, "open_task", open), json!(true));
        let tasks = file.load();
        assert_eq!(tasks.open.id, first.id);
        assert_eq!(tasks.others, []);
        claims::assert_some_eq!(navigation.load(), updraft_core::NavigationTarget::Task);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_command_opens_and_saves_a_copy() {
        let directory = assert_ok!(tempfile::tempdir());
        let driver = spawn_driver(
            Default::default(),
            updraft_core::AirspaceState::none_at_startup(),
        );
        let file = TaskFile::new(directory.path().to_owned());
        let point = json!({"id":0,"target":{"type":"mapPosition","latitudeDegrees":50.,"longitudeDegrees":6.}});
        let id = TaskId(Uuid::from_u128(1));
        let stored = json!({"open":{"id":id,"name":"Task A","points":[point],"nextId":1}});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        let original = file.load().open;
        assert_ok!(driver.send(RestoreTasks(file.load())).await);
        let app = task_app(directory.path(), &driver);

        assert_ok_eq!(invoke(&app, "copy_task", json!({"taskId":id})), json!(true));
        let tasks = file.load();
        assert_ne!(tasks.open.id, id);
        assert_eq!(json!(tasks.open.name), json!("Task A (2)"));
        assert_eq!(tasks.open.points, original.points);
        assert_eq!(tasks.others, [original]);
        claims::assert_err!(invoke(&app, "copy_task", json!({"taskId":new_id()})));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn commands_remove_tasks_from_the_file_and_bring_them_back() {
        let directory = assert_ok!(tempfile::tempdir());
        let driver = spawn_driver(
            Default::default(),
            updraft_core::AirspaceState::none_at_startup(),
        );
        let file = TaskFile::new(directory.path().to_owned());
        let point = json!({"id":0,"target":{"type":"mapPosition","latitudeDegrees":50.,"longitudeDegrees":6.}});
        let ids = [1, 2].map(|id| TaskId(Uuid::from_u128(id)));
        let [open, other] = ids.map(|id| json!({"id":id,"points":[point],"nextId":1}));
        let stored = json!({"open":open,"others":[other]});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        let before = file.load();
        assert_ok!(driver.send(RestoreTasks(file.load())).await);
        let app = task_app(directory.path(), &driver);
        let call = |command, id| invoke(&app, command, json!({"taskId":id}));

        for id in ids {
            assert_ok_eq!(call("remove_task", id), json!(true));
        }
        let tasks = file.load();
        assert!(!ids.contains(&tasks.open.id));
        assert_eq!(tasks.open.points, []);
        assert_eq!(tasks.others, []);

        for id in ids {
            assert_ok_eq!(call("undo_task_removal", id), json!(true));
        }
        let brought_back = file.load();
        assert_eq!(brought_back.open, tasks.open);
        assert_eq!(
            brought_back.others,
            [vec![before.open], before.others].concat()
        );
        claims::assert_err!(call("undo_task_removal", ids[0]));
        claims::assert_err!(call("remove_task", new_id()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_command_changes_and_saves_the_name_of_each_task() {
        let directory = assert_ok!(tempfile::tempdir());
        let driver = spawn_driver(
            Default::default(),
            updraft_core::AirspaceState::none_at_startup(),
        );
        let file = TaskFile::new(directory.path().to_owned());
        let point = json!({"id":0,"target":{"type":"mapPosition","latitudeDegrees":50.,"longitudeDegrees":6.}});
        let ids = [1, 2].map(|id| TaskId(Uuid::from_u128(id)));
        let [open, other] = ids.map(|id| json!({"id":id,"points":[point]}));
        let stored = json!({"open":open,"others":[other]});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        assert_ok!(driver.send(RestoreTasks(file.load())).await);
        let app = task_app(directory.path(), &driver);
        let rename = |id, name| invoke(&app, "rename_task", json!({"taskId":id,"name":name}));
        let names = || {
            let Tasks { open, others, .. } = file.load();
            json!([open.name, others[0].name])
        };

        assert_ok_eq!(rename(ids[1], json!("Task B")), json!(true));
        assert_eq!(names(), json!([null, "Task B"]));
        assert_ok_eq!(rename(ids[0], json!("Task A")), json!(true));
        assert_eq!(names(), json!(["Task A", "Task B"]));
        assert_ok_eq!(rename(ids[1], json!(null)), json!(true));
        assert_eq!(names(), json!(["Task A", null]));

        claims::assert_err!(rename(ids[0], json!(" ")));
        claims::assert_err!(rename(new_id(), json!("Unknown")));
        assert_eq!(names(), json!(["Task A", null]));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_change_in_flight_keeps_the_stored_task_at_takeoff_and_a_command_opens_a_copy() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let point = json!({"id":0,"target":{"type":"mapPosition","latitudeDegrees":50.,"longitudeDegrees":6.}});
        let task = json!({"id":TaskId::default(),"points":[point],"nextId":1});
        let stored = json!({"open":task,"atTakeoff":task});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        let at_takeoff = assert_some!(file.load().at_takeoff);
        let recording = StoredRecording {
            samples: flown_samples(&[(60, 28., 0., 0)]),
            stored_utc: Some(UtcInstant::from_offset_date_time(
                time::OffsetDateTime::now_utc(),
            )),
            ..Default::default()
        };
        let state = StoredState {
            recording,
            ..Default::default()
        };
        let driver = Driver::spawn(state, Callbacks::default(), Duration::from_secs(60));
        assert_ok!(driver.send(RestoreTasks(file.load())).await);
        let app = task_app(directory.path(), &driver);

        let edit = json!({"type":"edit","points":[],"rules":{"ruleSet":"racing"}});
        let change = json!({"taskId":TaskId::default(),"command":edit});
        assert_ok_eq!(invoke(&app, "change_task", change), json!(true));
        let tasks = file.load();
        assert_eq!(tasks.open.points, []);
        claims::assert_some_eq!(tasks.at_takeoff, at_takeoff.clone());

        let copied = invoke(&app, "copy_task_at_takeoff", json!({}));
        assert_ok_eq!(copied, json!(true));
        let tasks = file.load();
        assert_ne!(tasks.open.id, at_takeoff.id);
        assert_eq!(tasks.open.points, at_takeoff.points);
    }

    #[test]
    #[tracing_test::traced_test]
    fn an_invalid_name_is_left_out_and_the_task_stays() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let stored = json!({"open":{"id":TaskId::default(),"name":"","nextId":7}});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        let task = file.load().open;
        claims::assert_none!(task.name);
        assert_eq!(task.next_id, 7);
        assert!(logs_contain(
            "Ignored an invalid value in tasks location=open.name "
        ));
    }

    #[test]
    #[tracing_test::traced_test]
    fn an_invalid_task_does_not_remove_the_others() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let id = |id| TaskId(Uuid::from_u128(id));
        let stored = json!({"open":{"id":5},"others":[{"id":id(1)},{"points":[]},{"id":id(2)}],"atTakeoff":{"id":5}});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        let tasks = file.load();
        let others: Vec<_> = tasks.others.iter().map(|task| task.id).collect();
        assert_eq!(others, [id(1), id(2)]);
        assert_eq!(tasks.open.points, []);
        claims::assert_none!(tasks.at_takeoff);
        for location in ["open.id", "open", "others[1]", "atTakeoff"] {
            let warning = format!("Ignored an invalid value in tasks location={location} ");
            assert!(logs_contain(&warning), "{location}");
        }
    }

    #[test]
    #[tracing_test::traced_test]
    fn a_missing_file_gives_an_empty_task_with_an_id_of_its_own() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let task = file.load().open;
        assert_ne!(task.id, file.load().open.id);
        assert_ne!(task.id, TaskId::default());
        assert_eq!(task.points, []);
        assert!(!logs_contain("WARN"));
    }

    #[test]
    #[tracing_test::traced_test]
    fn an_unreadable_file_is_renamed_and_not_overwritten() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        for content in ["{\"open\":", "5"] {
            assert_ok!(std::fs::write(&file.path, content));
            assert_eq!(file.load().open.points, []);
            assert!(!file.path.exists());
            let broken = directory.path().join("tasks.json.broken");
            assert_ok_eq!(std::fs::read_to_string(broken), content);
        }
        assert!(logs_contain("Could not load tasks"));
    }

    #[test]
    fn invalid_points_and_an_invalid_next_id_keep_the_other_points() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let point = |id, elevation: serde_json::Value| json!({"id":id,"target":{"type":"waypoint","name":"Start","latitudeDegrees":50.,"longitudeDegrees":6.,"elevationMeters":elevation}});
        let points = [point(0, json!(100.)), point(1, json!("invalid"))];
        let task = |points| json!({"id":TaskId::default(),"points":points});
        let mut saved = json!({"open":task(points.to_vec())});
        saved["open"]["nextId"] = json!("invalid");
        assert_ok!(std::fs::write(&file.path, saved.to_string()));
        let [valid, _] = points;
        let route: Task = assert_ok!(serde_json::from_value(task(vec![valid])));
        assert_eq!(file.load().open, route);
    }

    #[test]
    #[tracing_test::traced_test]
    fn an_invalid_zone_is_left_out_and_its_point_stays() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let keyhole = json!({"style":"symmetrical","r1Meters":5000.,"a1Degrees":45.,"r2Meters":500.,"a2Degrees":180.,"a12Degrees":0.,"line":false,"distanceToEdge":false});
        let zones = [
            ("r1Meters", None),
            ("r1Meters", Some(json!("invalid"))),
            ("r1Meters", Some(json!(1e9))),
            ("style", Some(json!("invalid"))),
        ];
        let zones = zones.map(|(field, value)| {
            let mut zone = keyhole.clone();
            let fields = zone.as_object_mut().unwrap();
            fields.remove(field);
            fields.extend(value.map(|value| (field.to_owned(), value)));
            zone
        });
        let zones = [vec![keyhole], zones.to_vec(), vec![json!(5)]].concat();
        let points = zones.iter().zip(0..).map(|(zone, id)| {
            json!({"id":id,"target":{"type":"mapPosition","latitudeDegrees":50.,"longitudeDegrees":6.},"zone":zone})
        });
        let points: Vec<_> = points.collect();
        assert_ok!(std::fs::write(
            &file.path,
            json!({"open":{"id":TaskId::default(),"points":points}}).to_string()
        ));

        let points = file.load().open.points;
        let ids: Vec<_> = points.iter().map(|point| point.id).collect();
        assert_eq!(ids, [0, 1, 2, 3, 4, 5]);
        assert_eq!(assert_ok!(serde_json::to_value(points[0].zone)), zones[0]);
        for (index, point) in points.iter().enumerate().skip(1) {
            claims::assert_none!(point.zone);
            assert!(logs_contain(&format!(
                "Ignored an invalid value in tasks location=open.points[{index}].zone"
            )));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_command_saves_the_selected_point_with_the_time_of_the_last_fix() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let point = |id| json!({"id":id,"target":{"type":"mapPosition","latitudeDegrees":10. * f64::from(id),"longitudeDegrees":100.}});
        let stored =
            json!({"open":{"id":TaskId::default(),"points":[point(0), point(1), point(2)]}});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        let samples = flown_samples(&[(60, 28., 0., 0)]);
        let last_fix = assert_some!(samples.last()).sample.utc;
        let recording = StoredRecording {
            samples,
            stored_utc: Some(UtcInstant::from_offset_date_time(
                time::OffsetDateTime::now_utc(),
            )),
            ..Default::default()
        };
        let state = StoredState {
            recording,
            ..Default::default()
        };
        let driver = Driver::spawn(state, Callbacks::default(), Duration::from_secs(60));
        assert_ok!(driver.send(RestoreTasks(file.load())).await);
        let app = task_app(directory.path(), &driver);

        let select = json!({"taskId":TaskId::default(),"command":{"type":"select","id":2}});
        assert_ok_eq!(invoke(&app, "change_task", select), json!(true));
        let saved = assert_ok!(std::fs::read_to_string(&file.path));
        let saved: serde_json::Value = assert_ok!(serde_json::from_str(&saved));
        let expected = json!([{"type":"select","points":[2],"utc":last_fix.unix_milliseconds()}]);
        assert_eq!(saved["open"]["actions"], expected);
        assert_eq!(json!(file.load().open.actions), expected);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_command_saves_and_resets_the_target_of_an_area() {
        let directory = assert_ok!(tempfile::tempdir());
        let driver = spawn_driver(
            Default::default(),
            updraft_core::AirspaceState::none_at_startup(),
        );
        let file = TaskFile::new(directory.path().to_owned());
        let point = |id| json!({"id":id,"target":{"type":"mapPosition","latitudeDegrees":50. + f64::from(id),"longitudeDegrees":6.}});
        let points = [point(0), point(1), point(2)];
        let stored =
            json!({"open":{"id":TaskId::default(),"points":points,"rules":{"ruleSet":"aat"}}});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        assert_ok!(driver.send(RestoreTasks(file.load())).await);
        let app = task_app(directory.path(), &driver);
        let set_target = |id, position| {
            let command = json!({"type":"setTarget","id":id,"position":position});
            let change = json!({"taskId":TaskId::default(),"command":command});
            invoke(&app, "change_task", change)
        };

        let position = json!({"latitudeDegrees":51.0625,"longitudeDegrees":6.125});
        assert_ok_eq!(set_target(1, position.clone()), json!(true));
        let saved = json!([{"id":1,"position":position}]);
        assert_eq!(json!(file.load().open.manual_targets), saved);
        claims::assert_err!(set_target(2, position));
        assert_eq!(json!(file.load().open.manual_targets), saved);
        assert_ok_eq!(set_target(1, json!(null)), json!(true));
        assert_eq!(file.load().open.manual_targets, []);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_preview_has_the_arrival_height_above_the_terrain_and_does_not_move_the_target() {
        let directory = assert_ok!(tempfile::tempdir());
        let terrain = terrain_at_100_meters(directory.path());
        let driver = terrain::tests::spawn_driver(&terrain, Duration::from_secs(60));
        let (sender, navigations) = std::sync::mpsc::channel();
        driver.subscribe(Box::new(move |topic| match topic {
            Topic::Navigation(navigation) => sender.send(json!(navigation)).is_ok(),
            _ => true,
        }));
        let last_navigation = || assert_some!(navigations.try_iter().last());
        let app = task_app_with_terrain(directory.path(), &driver, terrain);
        assert_ok!(driver.send(terrain::tests::fix_at(50.5)).await);
        let point = |id| json!({"id":id,"target":{"type":"mapPosition","latitudeDegrees":50. + f64::from(id),"longitudeDegrees":6.}});
        let edit = json!({"type":"edit","points":[point(0), point(1), point(2)],"rules":{"ruleSet":"aat"}});
        for command in [edit, json!({"type":"select","id":1})] {
            let change = json!({"taskId":TaskId::default(),"command":command});
            assert_ok!(invoke(&app, "change_task", change));
        }
        last_navigation();

        let position = json!({"latitudeDegrees":51.0625,"longitudeDegrees":6.125});
        let preview = |id, position| {
            let body = json!({"taskId":TaskId::default(),"id":id,"position":position});
            invoke(&app, "preview_target", body)
        };
        let preview_of_area = assert_ok!(preview(1, position.clone()));
        assert_eq!(navigations.try_iter().count(), 0);
        assert_eq!(
            assert_ok!(driver.send(GetTasks).await).open.manual_targets,
            []
        );

        let command = json!({"type":"setTarget","id":1,"position":position});
        let change = json!({"taskId":TaskId::default(),"command":command});
        assert_ok!(invoke(&app, "change_task", change));
        let navigation = last_navigation();
        assert!(navigation["arrival"]["marginMeters"].is_number());
        for field in ["position", "arrival"] {
            assert_eq!(preview_of_area["navigation"][field], navigation[field]);
        }
        assert_eq!(preview_of_area["taskValues"]["manualTargets"], json!([1]));

        claims::assert_err!(preview(2, position));
        let invalid = json!({"latitudeDegrees":91.,"longitudeDegrees":6.});
        claims::assert_err!(preview(1, invalid));
    }

    #[test]
    #[tracing_test::traced_test]
    fn an_invalid_action_is_left_out_and_the_others_stay() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let select = json!({"type":"select","points":[2, 3],"utc":1_000});
        let accept_start = json!({"type":"acceptStart","utc":1_000});
        let actions = json!([
            {"type":"select","points":[2]},
            {"type":"select","points":["2"],"utc":1_000},
            {"type":"unknown","utc":1_000},
            {"type":"acceptStart"},
            select,
            accept_start,
        ]);
        let stored = json!({"open":{"id":TaskId::default(),"actions":actions}});
        assert_ok!(std::fs::write(&file.path, stored.to_string()));
        assert_eq!(
            json!(file.load().open.actions),
            json!([select, accept_start])
        );
        let warning = "Ignored an invalid value in tasks location=open.actions[0]";
        assert!(logs_contain(warning));
    }

    #[test]
    #[tracing_test::traced_test]
    fn an_invalid_rule_gets_its_default_and_the_points_stay() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let point = json!({"id":0,"target":{"type":"mapPosition","latitudeDegrees":50.,"longitudeDegrees":6.}});
        let load = |rules| {
            let task = json!({"id":TaskId::default(),"points":[point],"rules":rules});
            let saved = json!({"open":task});
            assert_ok!(std::fs::write(&file.path, saved.to_string()));
            let task = file.load().open;
            assert_eq!(task.points.len(), 1);
            assert_ok!(serde_json::to_value(task.rules))
        };

        let rules = |rule_set, minutes| json!({"ruleSet":rule_set,"minimumMinutes":minutes});
        assert_eq!(
            load(json!({"ruleSet":"grandPrix"})),
            rules("grandPrix", 180)
        );
        assert!(!logs_contain("Ignored"));
        for (stored, location, expected) in [
            (rules("unknown", 150), "rules.ruleSet", rules("racing", 150)),
            (rules("aat", 14), "rules.minimumMinutes", rules("aat", 180)),
            (
                json!({"ruleSet":"aat","minimumMinutes":150,"minimumFinishHeightMeters":-1}),
                "rules.minimumFinishHeightMeters",
                rules("aat", 150),
            ),
            (json!(5), "rules", rules("racing", 180)),
        ] {
            assert_eq!(load(stored), expected);
            let warning = format!("Ignored an invalid value in tasks location=open.{location} ");
            assert!(logs_contain(&warning), "{location}");
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn background_changes_save_without_a_frontend_command() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = Arc::new(TaskFile::new(directory.path().to_owned()));
        let handle = spawn_driver(
            Default::default(),
            updraft_core::AirspaceState::none_at_startup(),
        );
        let navigation = crate::navigation::NavigationFile::new(directory.path().to_owned());
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        handle.subscribe(Box::new(move |topic| {
            if matches!(topic, updraft_core::Topic::TaskSaveFailed(false)) {
                return sender.send(()).is_ok();
            }
            true
        }));
        file.start(handle.clone(), navigation);
        assert_ok!(
            handle
                .send(ChangeTask::new(
                    TaskId::default(),
                    TaskCommand::Edit {
                        points: vec![updraft_core::TaskPoint::new(
                            0,
                            updraft_core::NavigationTarget::Waypoint {
                                name: "Start".into(),
                                latitude_degrees: 50.,
                                longitude_degrees: 6.,
                                elevation_meters: Some(100.)
                            }
                        )],
                        rules: Default::default(),
                    }
                ))
                .await
        )
        .unwrap();
        assert_ok!(
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while receiver.recv().await.is_some() {
                    if file.load().open.points.len() == 1 {
                        return;
                    }
                }
                panic!("Task persistence notifications stopped");
            })
            .await
        );
        assert_eq!(file.load().open.points[0].id, 0);
    }
}
