use claims::{assert_ge, assert_gt, assert_le, assert_some};
use std::collections::HashSet;
use updraft_aircraft_presets::{FAMILIES, Preset, PresetConfiguration};
use updraft_polar::{GlidePolar, PolarCoefficients};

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

        if let Some(polar) = configuration.polar {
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
        }

        if let Some(wing_area) = configuration.wing_area {
            assert_in_range(wing_area.as_square_meters(), 5., 25., id);
        }
        if let Some(max_takeoff_mass) = configuration.max_takeoff_mass {
            assert_in_range(max_takeoff_mass.as_kilograms(), 200., 1000., id);
        }
    }
}
