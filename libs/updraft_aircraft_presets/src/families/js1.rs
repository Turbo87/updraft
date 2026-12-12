use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "JS1",
    presets: &[Preset {
        id: "js1",
        name: "JS1",
        configurations: &[
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((1.42, -2.62, 1.73), kg(420.))),
                wing_area: Some(m2(11.2)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::EMPTY
            },
            PresetConfiguration {
                id: "21m",
                name: Some("21 m"),
                polar: Some(Polar::from_coefficients((1.32, -2.24, 1.39), kg(442.))),
                wing_area: Some(m2(12.27)),
                max_takeoff_mass: Some(kg(720.)),
                ..PresetConfiguration::EMPTY
            },
        ],
        ..Preset::EMPTY
    }],
};
