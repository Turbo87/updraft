use crate::driver::{DriverHandle, DriverStopped};
use crate::json_file;
use crate::modes::CommandMode;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::Manager as _;
use updraft_core::{ChangeTask, GetTask, RestoreTask, Task, TaskCommand, TaskId};
use uuid::Uuid;

/// Restores the saved task and manages its file.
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
    tauri::async_runtime::block_on(driver.send(RestoreTask(file.load())))?;
    app.manage(file.clone());
    Ok(file)
}

/// The content of the task file.
#[derive(Deserialize, Serialize)]
struct StoredTasks {
    /// The open task, or `None` when the file has no valid one.
    open: Option<Task>,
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

    /// Loads the open task without its invalid points and without the invalid zones of the other points.
    ///
    /// Without a stored task, this creates an empty one.
    pub fn load(&self) -> Task {
        let stored = json_file::load_or_rename::<StoredTasks>(&self.path, "tasks");
        let open = stored.and_then(|tasks| tasks.open);
        open.unwrap_or_else(|| Task {
            id: TaskId(Uuid::new_v4()),
            ..Default::default()
        })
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
        let task = handle.send(GetTask).await;
        let task = task.map_err(|error| error.to_string())?;
        let tasks = StoredTasks {
            open: Some(task.route),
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
    use crate::test_support::{invoke, spawn_driver};
    use claims::{assert_ok, assert_ok_eq, assert_some};
    use serde_json::json;
    use tauri::Manager;

    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn commands_save_the_route_and_primary_selection() {
        let directory = assert_ok!(tempfile::tempdir());
        let driver = spawn_driver(
            Default::default(),
            updraft_core::AirspaceState::none_at_startup(),
        );
        let app = tauri::test::mock_builder()
            .manage(Arc::new(TaskFile::new(directory.path().to_owned())))
            .manage(crate::navigation::NavigationFile::new(
                directory.path().to_owned(),
            ))
            .manage(crate::test_support::modes(driver.clone()))
            .invoke_handler(tauri::generate_handler![change_task, save_task])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let point = |id, name| json!({"id":id,"target":{"type":"waypoint","name":name,"latitudeDegrees":50.,"longitudeDegrees":6.,"elevationMeters":100.}});
        let mut zone = json!({"style":"symmetrical","r1Meters":3000.,"a1Degrees":180.,"r2Meters":0.,"a2Degrees":0.,"a12Degrees":0.,"line":false});
        let free_point = json!({"id":1,"target":{"type":"mapPosition","latitudeDegrees":51.,"longitudeDegrees":6.},"elevationMeters":210.,"zone":zone});
        let points = [point(0, "Start"), free_point];
        let rules = json!({"ruleSet":"aat","minimumMinutes":150});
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
        let changed_at = saved["open"]
            .as_object_mut()
            .and_then(|it| it.remove("changedAt"));
        assert_some!(changed_at.and_then(|it| it.as_i64()));
        let task = json!({"id":TaskId::default(),"points":points,"rules":rules,"nextId":2});
        assert_eq!(saved, json!({"open":task}));
        zone["r1Meters"] = json!(0.);
        let mut invalid = point(0, "Start");
        invalid["zone"] = zone;
        let set_points = json!({"taskId":TaskId::default(),"command":{"type":"edit","points":[invalid],"rules":rules}});
        claims::assert_err!(invoke(&app, "change_task", set_points));
        assert_eq!(app.state::<Arc<TaskFile>>().load().points.len(), 2);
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
        assert_eq!(app.state::<Arc<TaskFile>>().load().points, []);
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
        let unsaved = assert_ok!(driver.send(GetTask).await).route;
        assert_eq!(
            assert_ok!(invoke(&app, "save_task", json!({}))),
            json!(true)
        );
        assert_eq!(unsaved.points.len(), 1);
        assert_some!(unsaved.changed_at);
        assert_eq!(file.load(), unsaved);
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("Could not save tasks"));
    }

    #[test]
    #[tracing_test::traced_test]
    fn a_missing_file_gives_an_empty_task_with_an_id_of_its_own() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let task = file.load();
        assert_ne!(task.id, file.load().id);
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
            assert_eq!(file.load().points, []);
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
        assert_eq!(file.load(), route);
    }

    #[test]
    #[tracing_test::traced_test]
    fn an_invalid_zone_is_left_out_and_its_point_stays() {
        let directory = assert_ok!(tempfile::tempdir());
        let file = TaskFile::new(directory.path().to_owned());
        let keyhole = json!({"style":"symmetrical","r1Meters":5000.,"a1Degrees":45.,"r2Meters":500.,"a2Degrees":180.,"a12Degrees":0.,"line":false});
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

        let points = file.load().points;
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
            let task = file.load();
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
                                elevation_meters: 100.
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
                    if file.load().points.len() == 1 {
                        return;
                    }
                }
                panic!("Task persistence notifications stopped");
            })
            .await
        );
        assert_eq!(file.load().points[0].id, 0);
    }
}
