use claims::{assert_ge, assert_gt, assert_le, assert_some};
use std::collections::HashSet;
use updraft_aircraft_presets::{
    CenterOfGravityLimits, FAMILIES, Flaps, Preset, PresetConfiguration, Seats,
};
use updraft_polar::{GlidePolar, PolarCoefficients};
use updraft_units::Length;

fn presets() -> impl Iterator<Item = &'static Preset> {
    FAMILIES.iter().flat_map(|family| family.presets)
}

/// All configurations with their full IDs, for example `ls-8/18m`.
fn configurations() -> impl Iterator<Item = (String, &'static PresetConfiguration)> {
    presets().flat_map(|preset| {
        preset.configurations.iter().map(|configuration| {
            let id = format!("{}/{}", preset.id, configuration.id);
            (id, configuration)
        })
    })
}

#[track_caller]
fn assert_in_range(value: f64, min: f64, max: f64, context: &str) {
    assert_ge!(value, min, "{context}");
    assert_le!(value, max, "{context}");
}

#[track_caller]
fn assert_plausible_arm(arm: Option<Length>, context: &str) {
    if let Some(arm) = arm {
        assert_in_range(arm.as_meters(), -3., 6., context);
    }
}

#[test]
fn ids_are_permanent() {
    let ids: Vec<_> = configurations().map(|(id, _)| id).collect();
    insta::assert_snapshot!(ids.join("\n"));
}

#[test]
fn ids_are_unique() {
    let mut preset_ids = HashSet::new();
    for preset in presets() {
        assert!(preset_ids.insert(preset.id), "{}", preset.id);
    }

    let mut configuration_ids = HashSet::new();
    for (id, _) in configurations() {
        assert!(configuration_ids.insert(id.clone()), "{id}");
    }
}

#[test]
fn ids_have_the_documented_form() {
    fn is_id(id: &str) -> bool {
        id.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
    }

    for preset in presets() {
        assert!(is_id(preset.id), "{}: {:?}", preset.name, preset.id);
        for configuration in preset.configurations {
            let id = configuration.id;
            assert!(is_id(id), "{}: {id:?}", preset.name);
            if configuration.name.is_none() {
                assert_eq!(id, "default", "{}", preset.id);
            }
        }
    }
}

#[test]
fn names_distinguish_presets_and_configurations() {
    let mut family_names = HashSet::new();
    let mut preset_names = HashSet::new();
    for family in FAMILIES {
        assert!(family_names.insert(family.name), "{}", family.name);
        assert!(!family.presets.is_empty(), "{}", family.name);
    }
    for preset in presets() {
        assert!(!preset.name.is_empty(), "{}", preset.id);
        assert!(preset_names.insert(preset.name), "{}", preset.name);
        assert!(!preset.configurations.is_empty(), "{}", preset.id);

        if preset.configurations.len() > 1 {
            let mut names = HashSet::new();
            for configuration in preset.configurations {
                let name = assert_some!(configuration.name, "{}", preset.id);
                assert!(names.insert(name), "{}: {name}", preset.id);
            }
        }
    }
}

#[test]
fn values_are_plausible() {
    for (id, configuration) in configurations() {
        let id = id.as_str();

        let polar = configuration.polar;
        let reference_mass = polar.reference_mass;
        assert_in_range(reference_mass.as_kilograms(), 200., 850., id);

        let coefficients = assert_some!(PolarCoefficients::from_points(polar.points), "{id}");
        let polar = assert_some!(GlidePolar::new(coefficients, reference_mass), "{id}");
        let min_sink_speed = polar.min_sink_speed();
        let best_glide_speed = polar.best_glide_speed();

        // The quadratic model is not valid below the stall speed. The
        // calculated speed of minimum sink can be below the stall speed.
        assert_in_range(min_sink_speed.as_kilometers_per_hour(), 40., 110., id);
        assert_in_range(polar.min_sink_rate().as_meters_per_second(), 0.25, 1.2, id);
        assert_in_range(best_glide_speed.as_kilometers_per_hour(), 60., 130., id);
        assert_in_range(polar.best_glide_ratio(), 20., 80., id);
        assert_gt!(best_glide_speed, min_sink_speed, "{id}");

        if let Some(wing_area) = configuration.wing_area {
            assert_in_range(wing_area.as_square_meters(), 5., 25., id);
        }
        if let Some(max_takeoff_mass) = configuration.max_takeoff_mass {
            assert_in_range(max_takeoff_mass.as_kilograms(), 200., 1000., id);
        }
    }
}

#[test]
fn handicaps_are_plausible() {
    for (id, configuration) in configurations() {
        let handicaps = [configuration.dmst_index, configuration.olc_handicap];
        for handicap in handicaps.into_iter().flatten() {
            assert_in_range(handicap, 50., 140., &id);
        }
    }
}

#[test]
fn speeds_are_plausible() {
    for (id, configuration) in configurations() {
        let id = id.as_str();

        if let Some(stall_speed) = configuration.stall_speed {
            assert_in_range(stall_speed.speed.as_kilometers_per_hour(), 45., 100., id);
            if let Some(min_approach_speed) = configuration.min_approach_speed {
                assert_gt!(min_approach_speed, stall_speed.speed, "{id}");
            }
            if let (Some(mass), Some(max_mass)) = (stall_speed.mass, configuration.max_takeoff_mass)
            {
                assert_le!(mass, max_mass, "{id}");
            }
        }

        let Some(vne) = configuration.vne else {
            continue;
        };
        assert_in_range(vne.speed.as_kilometers_per_hour(), 150., 320., id);

        let limits = [
            configuration.vra,
            configuration.va,
            configuration.max_winch_launch_speed,
            configuration.max_aerotow_speed,
            configuration.max_landing_gear_speed,
            configuration.max_airbrake_speed,
        ];
        for limit in limits.into_iter().flatten() {
            assert_in_range(limit.as_kilometers_per_hour(), 95., 320., id);
            assert_le!(limit, vne.speed, "{id}");
        }

        if !vne.table.is_empty() {
            let mut previous = (assert_some!(vne.constant_up_to, "{id}"), vne.speed);
            for &(altitude, speed) in vne.table {
                assert_gt!(altitude, previous.0, "{id}");
                assert_le!(speed, previous.1, "{id}");
                previous = (altitude, speed);
            }
        }

        if let Some(Flaps::Settings { settings, .. }) = configuration.flaps {
            for setting in settings {
                if let Some(max_speed) = setting.max_speed {
                    assert_le!(max_speed, vne.speed, "{id}: {}", setting.name);
                    if let Some(switch_speed) = setting.switch_speed {
                        assert_gt!(max_speed, switch_speed, "{id}: {}", setting.name);
                    }
                }
            }
            let switch_speeds: Vec<_> = settings.iter().filter_map(|s| s.switch_speed).collect();
            for pair in switch_speeds.windows(2) {
                assert_gt!(pair[0], pair[1], "{id}");
            }
        }
    }
}

#[test]
fn center_of_gravity_limits_are_plausible() {
    for (id, configuration) in configurations() {
        let id = id.as_str();

        let ranges = match configuration.center_of_gravity_limits {
            None => continue,
            Some(CenterOfGravityLimits::AllMasses(range)) => vec![range],
            Some(CenterOfGravityLimits::ByMass(limits)) => {
                for pair in limits.windows(2) {
                    assert_gt!(pair[1].0, pair[0].0, "{id}");
                }
                limits.iter().map(|&(_, range)| range).collect()
            }
        };
        for range in ranges {
            assert_plausible_arm(Some(range.forward), id);
            assert_plausible_arm(Some(range.aft), id);
            assert_gt!(range.aft, range.forward, "{id}");
        }
        if let Some(share) = configuration.center_of_gravity_caution_share {
            assert_in_range(share, 0.1, 0.5, id);
        }
    }
}

#[test]
fn typical_empty_mass_permits_a_pilot() {
    for preset in presets() {
        let Some(empty_mass) = preset.typical_empty_mass else {
            continue;
        };
        let id = preset.id;
        assert_in_range(empty_mass.as_kilograms(), 130., 700., id);
        for configuration in preset.configurations {
            if let Some(max_takeoff_mass) = configuration.max_takeoff_mass {
                let with_pilot = empty_mass.as_kilograms() + 85.;
                assert_le!(with_pilot, max_takeoff_mass.as_kilograms(), "{id}");
            }
        }
    }
}

#[test]
fn loads_are_plausible() {
    for preset in presets() {
        let id = preset.id;

        match preset.seats {
            None => {}
            Some(Seats::One { arm } | Seats::SideBySide { arm }) => assert_plausible_arm(arm, id),
            Some(Seats::Tandem {
                front_arm,
                rear_arm,
            }) => {
                assert_plausible_arm(front_arm, id);
                assert_plausible_arm(rear_arm, id);
            }
        }
        assert_plausible_arm(preset.baggage_arm, id);

        let mut equipment_names = HashSet::new();
        let equipment = [preset.propulsion_equipment, preset.removable_equipment];
        for equipment in equipment.into_iter().flatten() {
            assert!(equipment_names.insert(equipment.name), "{id}");
            assert_in_range(equipment.mass.as_kilograms(), 0.1, 100., id);
            assert_plausible_arm(equipment.arm, id);
        }
        if let Some(trim_ballast) = preset.trim_ballast {
            assert_in_range(trim_ballast.max_mass.as_kilograms(), 1., 50., id);
            assert_plausible_arm(trim_ballast.arm, id);
            if let Some(piece_mass) = trim_ballast.piece_mass {
                assert_le!(piece_mass, trim_ballast.max_mass, "{id}");
            }
        }
        if let Some(fuel) = preset.fuel {
            if let Some(capacity) = fuel.capacity {
                assert_in_range(capacity.as_liters(), 5., 150., id);
            }
            assert_plausible_arm(fuel.arm, id);
        }
    }

    for (id, configuration) in configurations() {
        let mut tank_names = HashSet::new();
        for tank in configuration.water_tanks.unwrap_or_default() {
            assert!(tank_names.insert(tank.name), "{id}: {}", tank.name);
            assert_in_range(tank.capacity.as_liters(), 1., 400., &id);
            assert_plausible_arm(tank.arm, &id);
            if let Some(dump_time) = tank.dump_time {
                assert!(tank.can_dump_in_flight(), "{id}: {}", tank.name);
                assert_in_range(dump_time.as_secs_f64(), 10., 900., &id);
            }
        }
    }
}
