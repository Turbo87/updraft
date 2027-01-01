use super::super::*;
use super::support::*;
use crate::{
    AirspaceCatalog, BuddyColor, ChangeLoad, ConnectionSpec, CopySetup, LoadChange,
    NavigationTarget, OpenNewTask, PinTarget, ReplaceWaypointCatalog, RestartWithSetup, RuleSet,
    SetBuddyColor, SetEngineRunRemoved, SetNavigationTarget, TaskCommand, TaskId, TaskRules,
    UnpinTarget, WaypointCatalog,
};
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};

fn waypoint(name: &str, latitude_degrees: f64) -> NavigationTarget {
    NavigationTarget::Waypoint {
        name: name.to_owned(),
        latitude_degrees,
        longitude_degrees: 7.,
        elevation_meters: Some(100.),
    }
}

fn remove_engine_run(start: i64) -> SetEngineRunRemoved {
    SetEngineRunRemoved {
        start: UtcInstant::from_unix_milliseconds(start),
        removed: true,
    }
}

/// Returns a core in flight, with a change to each part of the setup.
fn core_in_flight() -> Core {
    let (mut core, device) = core_with_external_device();
    core.apply(
        ChangeSetting::TrailDriftCompensation { enabled: true },
        at(0),
    );
    core.apply(
        ReplaceAirspaceCatalog(Arc::new(AirspaceCatalog::default())),
        at(0),
    );
    core.apply(
        ReplaceWaypointCatalog(Arc::new(WaypointCatalog::default())),
        at(0),
    );

    set_values_of_the_day(&mut core);
    let change = LoadChange::SecondPersonOnBoard { on_board: true };
    let change = ChangeLoad {
        aircraft_id: core.aircraft.active_aircraft_id(),
        change,
    };
    assert_ok!(core.apply(change, at(0)).response);
    for (name, latitude_degrees) in [("Start", 50.), ("Finish", 51.)] {
        add_task_point(&mut core, waypoint(name, latitude_degrees), at(0));
    }
    let mut points = core.task.route().points.clone();
    points[0].zone = Some(RuleSet::Racing.zones().finish);
    let rules = TaskRules {
        rule_set: RuleSet::Aat,
        minimum_minutes: assert_ok!(serde_json::from_str("150")),
        maximum_start_height_meters: assert_ok!(serde_json::from_str("1500")),
        maximum_start_speed_meters_per_second: assert_ok!(serde_json::from_str("47")),
        minimum_finish_height_meters: assert_ok!(serde_json::from_str("550")),
    };
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    for pin in [waypoint("Pin", 52.), NavigationTarget::Task] {
        assert_ok!(core.apply(PinTarget(pin), at(0)).response);
    }
    let recents = [waypoint("Earlier", 54.), waypoint("Recent", 53.)];
    for target in recents.into_iter().chain([NavigationTarget::Task]) {
        assert_ok!(
            core.apply(SetNavigationTarget(Some(target)), at(0))
                .response
        );
    }

    let buddy = SetBuddyColor {
        radio_id: assert_ok!("DD1234".parse()),
        color: Some(BuddyColor::Green),
    };
    core.apply(buddy, at(0));
    core.apply(remove_engine_run(1_000), at(0));

    let data = [RMC, GGA, PFLAA_A].concat();
    core.apply(Bytes::new(device, data), at(1_000));
    core
}

fn is_setup(topic: &Topic) -> bool {
    matches!(
        topic,
        Topic::Settings(_)
            | Topic::Aircraft(_)
            | Topic::Pilots(_)
            | Topic::TrafficRecords(_)
            | Topic::Airspace(_)
            | Topic::Waypoints(_)
            | Topic::RecentTargets(_)
            | Topic::Task(_)
            | Topic::Qnh(_)
            | Topic::Load(_)
            | Topic::GlidePerformance(_)
    )
}

#[test]
fn copy_has_the_setup_and_no_flight_data() {
    let mut core = core_in_flight();

    let copy = core.apply(CopySetup, at(2_000)).response;

    let setup = |core: &Core| -> Vec<_> { core.topics().into_iter().filter(is_setup).collect() };
    assert_eq!(setup(&copy), setup(&core));
    assert_eq!(copy.navigation_target, core.navigation_target);
    assert_eq!(copy.pinned_targets.saved(), core.pinned_targets.saved());
    assert_eq!(copy.glide_polar, core.glide_polar);

    let new = Core::new(SettingsSnapshot::default());
    let is_flight_data = |topic: &Topic| {
        matches!(
            topic,
            Topic::Instruments(_)
                | Topic::ExternalDevices(_)
                | Topic::Traffic(_)
                | Topic::Trail(_)
                | Topic::TrailEngineRuns(_)
                | Topic::RemovedEngineRuns(_)
                | Topic::Contest(_)
                | Topic::FlightBoundaryQuestion(_)
        )
    };
    let flight_data =
        |core: &Core| -> Vec<_> { core.topics().into_iter().filter(is_flight_data).collect() };
    assert_eq!(flight_data(&copy), flight_data(&new));
}

#[test]
fn copy_has_only_the_open_task() {
    let mut core = core_in_flight();
    let new_id = TaskId(uuid::Uuid::from_u128(1));
    core.apply(OpenNewTask(new_id), at(0));
    let tasks = core.task.tasks();
    assert_eq!(tasks.others.len(), 1);

    let copy = core.apply(CopySetup, at(0)).response.task.tasks();
    assert_eq!(copy.open, tasks.open);
    assert_eq!(copy.others, []);
}

#[test]
fn copy_does_not_keep_the_report_of_a_traffic_target() {
    let mut core = core_in_flight();
    let id = crate::TrafficTargetId {
        id_type: crate::TrafficTargetIdType::Address,
        value: 0xABC123,
    };
    let target = NavigationTarget::Traffic { id };
    assert_ok!(core.apply(PinTarget(target.clone()), at(2_000)).response);
    assert_ok!(
        core.apply(SetNavigationTarget(Some(target)), at(2_000))
            .response
    );
    assert_some!(assert_some!(core.navigation()).traffic);

    let copy = core.apply(CopySetup, at(3_000)).response;

    assert_none!(assert_some!(copy.navigation()).traffic);
    assert_none!(
        &assert_some!(copy.pinned_targets().last())
            .navigation
            .traffic
    );
}

#[test]
fn running_water_dump_continues_from_the_start_of_the_copy() {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(fill(100.), at(0));
    core.apply(SetWaterDump { running: true }, at(0));
    assert_some_eq!(core.water_dumped_until, at(0));
    core.apply(Tick, at(10_000));
    let water = core.glide_performance.water.clone();

    let mut copy = core.apply(CopySetup, at(10_000)).response;
    copy.apply(Tick, at(0));
    assert_eq!(copy.glide_performance.water, water);

    copy.apply(Tick, at(10_000));
    core.apply(Tick, at(20_000));
    assert_eq!(copy.glide_performance.water, core.glide_performance.water);
}

/// Returns the pinned target IDs after the core pins a new target.
fn pin_ids(core: &mut Core) -> Vec<u32> {
    let pins = core.apply(PinTarget(waypoint("New", 54.)), at(0)).response;
    assert_ok!(pins).iter().map(|pin| pin.id).collect()
}

#[test]
fn restart_keeps_the_choices_of_the_pilot() {
    let mut setup = core_in_flight().apply(CopySetup, at(0)).response;
    let device = setup
        .apply(
            AddExternalDevice::new(ConnectionSpec::tcp("replay", 0)),
            at(0),
        )
        .response;
    assert_ok!(setup.apply(UnpinTarget(1), at(5_000)).response);
    setup.apply(remove_engine_run(2_000), at(5_000));

    let mut restarted = setup.apply(RestartWithSetup, at(6_000)).response;

    assert_eq!(restarted.topics(), setup.topics());
    let removed = Topic::RemovedEngineRuns(vec![2_000]);
    assert!(restarted.topics().contains(&removed));
    assert_eq!(pin_ids(&mut restarted), pin_ids(&mut setup));
    restarted.apply(Bytes::new(device, RMC), at(0));
    assert_some!(instruments(&restarted).gps);
}

#[test]
fn a_copy_and_a_restart_target_the_start() {
    let (mut core, device) = core_with_external_device();
    for (name, latitude_degrees) in [("Start", 50.), ("Finish", 51.)] {
        add_task_point(&mut core, waypoint(name, latitude_degrees), at(0));
    }
    core.apply(Bytes::new(device, RMC), at(1_000));
    let select = TaskCommand::Select { id: 1 };
    change_task(&mut core, select.clone(), at(1_000));
    assert_some_eq!(core.task.snapshot().target, 1);

    let mut copy = core.apply(CopySetup, at(2_000)).response;
    assert_some_eq!(copy.task.snapshot().target, 0);
    assert_eq!(copy.task.route().actions, []);

    change_task(&mut copy, select, at(0));
    let restarted = copy.apply(RestartWithSetup, at(0)).response;
    assert_some_eq!(restarted.task.snapshot().target, 0);
}

#[test]
fn restart_ends_a_dump_that_started_later_and_keeps_a_dump_from_the_start() {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(fill(100.), at(0));
    let dump = |running| SetWaterDump { running };
    let mut setup = core.apply(CopySetup, at(0)).response;
    let water = setup.glide_performance.water.clone();

    setup.apply(dump(true), at(5_000));
    for _ in 0..2 {
        let restarted = setup.apply(RestartWithSetup, at(6_000)).response;
        assert_none!(restarted.water_dumped_until);
        assert_eq!(restarted.glide_performance.water, water);
    }

    core.apply(dump(true), at(0));
    let mut setup = core.apply(CopySetup, at(3_000)).response;
    let restarted = setup.apply(RestartWithSetup, at(6_000)).response;
    assert_some_eq!(restarted.water_dumped_until, at(0));
}
