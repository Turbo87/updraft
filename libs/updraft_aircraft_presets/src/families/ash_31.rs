use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASH 31",
    presets: &[Preset {
        id: "ash-31",
        name: "ASH 31",
        configurations: &[
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(11.9)),
                max_takeoff_mass: Some(kg(630.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (0.98, -1.45, 1.),
                    kg(513.),
                ))
            },
            PresetConfiguration {
                id: "21m",
                name: Some("21 m"),
                wing_area: Some(m2(13.2)),
                max_takeoff_mass: Some(kg(700.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.37, -2.41, 1.53),
                    kg(512.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
