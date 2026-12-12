use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "EB 28",
    presets: &[Preset {
        id: "eb-28",
        name: "EB 28",
        configurations: &[
            PresetConfiguration {
                id: "25m",
                name: Some("25 m"),
                polar: Some(Polar::from_coefficients((0.79, -0.97, 0.64), kg(616.))),
                wing_area: Some(m2(15.4)),
                max_takeoff_mass: Some(kg(850.)),
                ..PresetConfiguration::EMPTY
            },
            PresetConfiguration {
                id: "28m",
                name: Some("28 m"),
                polar: Some(Polar::from_coefficients((0.63, -0.58, 0.42), kg(660.))),
                wing_area: Some(m2(16.5)),
                max_takeoff_mass: Some(kg(850.)),
                ..PresetConfiguration::EMPTY
            },
        ],
        ..Preset::EMPTY
    }],
};
