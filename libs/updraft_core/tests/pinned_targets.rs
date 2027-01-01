use claims::{assert_err, assert_none, assert_ok, assert_some_eq};
use std::{collections::BTreeMap, sync::Arc};
use updraft_core::*;
use updraft_waypoint::WaypointDataset;

fn waypoint(name: &str, latitude_degrees: f64) -> NavigationTarget {
    NavigationTarget::Waypoint {
        name: name.to_owned(),
        latitude_degrees,
        longitude_degrees: 6.,
        elevation_meters: Some(100.),
    }
}

fn pins(core: &Core) -> Vec<PinnedTarget> {
    core.topics()
        .into_iter()
        .find_map(|topic| match topic {
            Topic::PinnedTargets(pins) => Some(pins),
            _ => None,
        })
        .unwrap()
}

#[test]
fn pins_keep_order_snapshots_and_identity_independently_of_navigation() {
    let mut core = Core::new(SettingsSnapshot::default());
    let at = Timestamp::default();
    let first = waypoint("Home", 50.);
    let saved = assert_ok!(core.apply(PinTarget(first.clone()), at).response);
    let id = saved[0].id;
    let mut duplicate = waypoint("Home", 50.00005);
    if let NavigationTarget::Waypoint {
        elevation_meters, ..
    } = &mut duplicate
    {
        *elevation_meters = Some(200.);
    }
    assert_eq!(
        assert_ok!(core.apply(PinTarget(duplicate.clone()), at).response),
        saved
    );
    assert_ok!(
        core.apply(PinTarget(waypoint("Alternate", 50.)), at)
            .response
    );
    assert_ok!(
        core.apply(SetNavigationTarget(Some(duplicate)), at)
            .response
    );
    assert!(pins(&core)[0].primary);
    assert!(!pins(&core)[1].primary);
    assert_ok!(core.apply(SetNavigationTarget(None), at).response);
    assert!(!pins(&core)[0].primary);
    assert_eq!(pins(&core)[0].navigation.target, first);
    assert_ok!(core.apply(UnpinTarget(id), at).response);
    assert_ok!(core.apply(PinTarget(first), at).response);
    assert_ne!(pins(&core)[1].id, id);
    let previous = pins(&core);
    assert_err!(core.apply(PinTarget(waypoint("Invalid", 91.)), at).response);
    assert_eq!(pins(&core), previous);
}

#[test]
fn restoring_pins_preserves_ids_and_skips_invalid_pins() {
    let mut core = Core::new(SettingsSnapshot::default());
    let at = Timestamp::default();
    let pin = |id, name, latitude_degrees| SavedPinnedTarget {
        id,
        target: waypoint(name, latitude_degrees),
    };
    let saved = vec![
        pin(12, "Home", 50.),
        pin(13, "Home", 50.),
        pin(12, "Same ID", 51.),
        pin(14, "Invalid", 91.),
        pin(u32::MAX, "Last ID", 52.),
        pin(3, "Other", 53.),
    ];
    core.apply(RestorePinnedTargets(saved), at);
    let ids = |core: &Core| pins(core).iter().map(|pin| pin.id).collect::<Vec<_>>();
    assert_eq!(ids(&core), [12, 3]);
    assert_ok!(core.apply(PinTarget(waypoint("Next", 54.)), at).response);
    assert_eq!(ids(&core), [12, 3, 13]);
}

#[test]
fn matching_uses_names_types_and_coordinate_tolerance() {
    let target = waypoint("Home", 50.);
    assert!(target.matches(&waypoint("Home", 50.00009)));
    assert!(!target.matches(&waypoint("Home", 50.00011)));
    assert!(!target.matches(&waypoint("Other", 50.)));
    assert!(!target.matches(&NavigationTarget::MapPosition {
        latitude_degrees: 50.,
        longitude_degrees: 6.
    }));
    let west = NavigationTarget::MapPosition {
        latitude_degrees: 0.,
        longitude_degrees: -180.,
    };
    let east = NavigationTarget::MapPosition {
        latitude_degrees: 0.,
        longitude_degrees: 180.,
    };
    assert!(west.matches(&east));
}

#[test]
fn pinned_map_arrival_uses_only_matching_terrain_results() {
    let mut core = Core::new(SettingsSnapshot::default());
    let at = Timestamp::default();
    core.apply(
        InternalGps::new(Fix {
            position: updraft_geo::LatLon::from_degrees(0., 0.),
            altitude_ellipsoid: Some(updraft_units::EllipsoidAltitude::new(
                updraft_units::Length::from_meters(1000.),
            )),
            track: None,
            ground_speed: None,
            fix_time: None,
        }),
        at,
    );
    let target = NavigationTarget::MapPosition {
        latitude_degrees: 0.,
        longitude_degrees: 0.,
    };
    let saved = assert_ok!(core.apply(PinTarget(target.clone()), at).response);
    let id = saved[0].id;
    let position = LatLon {
        latitude_degrees: 0.,
        longitude_degrees: 0.,
    };
    claims::assert_some!(pins(&core)[0].navigation.guidance);
    claims::assert_none!(pins(&core)[0].navigation.arrival);
    core.apply(
        PinnedTargetElevation {
            id,
            position,
            meters: Some(100.),
        },
        at,
    );
    let arrival = claims::assert_some!(pins(&core)[0].navigation.arrival);
    let reserve = assert_ok!(ArrivalReserve::try_from(500.));
    let change = ChangeSetting::ArrivalReserve { reserve };
    core.apply(change, at);
    assert_eq!(
        arrival.margin_meters
            - claims::assert_some!(pins(&core)[0].navigation.arrival).margin_meters,
        300.
    );
    assert_ok!(core.apply(UnpinTarget(id), at).response);
    assert_ok!(core.apply(PinTarget(target), at).response);
    core.apply(
        PinnedTargetElevation {
            id,
            position,
            meters: Some(100.),
        },
        at,
    );
    claims::assert_none!(pins(&core)[0].navigation.arrival);
    let id = pins(&core)[0].id;
    core.apply(
        PinnedTargetElevation {
            id,
            position: LatLon {
                latitude_degrees: 1.,
                ..position
            },
            meters: Some(100.),
        },
        at,
    );
    claims::assert_none!(pins(&core)[0].navigation.arrival);
    core.apply(
        PinnedTargetElevation {
            id,
            position,
            meters: Some(100.),
        },
        at,
    );
    core.apply(
        PinnedTargetElevation {
            id,
            position,
            meters: None,
        },
        at,
    );
    claims::assert_none!(pins(&core)[0].navigation.arrival);
}

#[test]
fn pinning_and_unpinning_do_not_change_navigation() {
    let mut core = Core::new(SettingsSnapshot::default());
    let at = Timestamp::default();
    let target = NavigationTarget::MapPosition {
        latitude_degrees: 50.,
        longitude_degrees: 6.,
    };
    let saved = assert_ok!(core.apply(PinTarget(target.clone()), at).response);
    assert_none!(core.apply(GetNavigationTarget, at).response);
    let goto = SetNavigationTarget(Some(target.clone()));
    assert_ok!(core.apply(goto, at).response);
    let unpin = UnpinTarget(saved[0].id);
    assert_eq!(assert_ok!(core.apply(unpin, at).response), vec![]);
    assert_some_eq!(core.apply(GetNavigationTarget, at).response, target);
    assert_eq!(assert_ok!(core.apply(unpin, at).response), vec![]);
}

#[test]
fn removing_a_waypoint_source_keeps_pinned_and_navigation_snapshots() {
    let mut core = Core::new(SettingsSnapshot::default());
    let at = Timestamp::default();
    let bytes = b"name,code,country,lat,lon,elev,style\nHome,,,5000.000N,00600.000E,100m,2\n";
    let dataset = Arc::new(assert_ok!(WaypointDataset::from_cup(bytes)));
    let sources = BTreeMap::from([("home.cup".into(), WaypointSource::Active(dataset))]);
    let catalog = Arc::new(WaypointCatalog { sources });
    core.apply(ReplaceWaypointCatalog(catalog), at);
    let target = waypoint("Home", 50.);
    assert_ok!(core.apply(PinTarget(target.clone()), at).response);
    let goto = SetNavigationTarget(Some(target.clone()));
    assert_ok!(core.apply(goto, at).response);
    let pinned = pins(&core);
    core.apply(ReplaceWaypointCatalog(Default::default()), at);
    assert_eq!(pins(&core), pinned);
    assert_some_eq!(core.apply(GetNavigationTarget, at).response, target);
}
