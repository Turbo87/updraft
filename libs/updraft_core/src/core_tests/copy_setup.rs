use super::super::*;
use super::support::*;
use crate::{
    AirspaceCatalog, ChangeLoad, ChangeTask, CopySetup, LoadChange, NavigationTarget, PinTarget,
    ReplaceWaypointCatalog, SetNavigationTarget, TaskCommand, WaypointCatalog,
};
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};

fn waypoint(name: &str, latitude_degrees: f64) -> NavigationTarget {
    NavigationTarget::Waypoint {
        name: name.to_owned(),
        latitude_degrees,
        longitude_degrees: 7.,
        elevation_meters: 100.,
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
    core.apply(ChangeLoad { change }, at(0));
    for (name, latitude_degrees) in [("Start", 50.), ("Finish", 51.)] {
        let target = waypoint(name, latitude_degrees);
        assert_ok!(
            core.apply(ChangeTask(TaskCommand::Add { target }), at(0))
                .response
        );
    }
    for pin in [waypoint("Pin", 52.), NavigationTarget::Task] {
        assert_ok!(core.apply(PinTarget(pin), at(0)).response);
    }
    for target in [waypoint("Recent", 53.), NavigationTarget::Task] {
        assert_ok!(
            core.apply(SetNavigationTarget(Some(target)), at(0))
                .response
        );
    }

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
                | Topic::Contest(_)
                | Topic::FlightBoundaryQuestion(_)
        )
    };
    let flight_data =
        |core: &Core| -> Vec<_> { core.topics().into_iter().filter(is_flight_data).collect() };
    assert_eq!(flight_data(&copy), flight_data(&new));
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
