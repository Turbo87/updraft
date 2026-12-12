use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "JS3",
    presets: &[Preset {
        id: "js3",
        name: "JS3",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                polar: Some(Polar::from_coefficients((0.98, -1.85, 1.47), kg(450.))),
                wing_area: Some(m2(8.8)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((0.92, -1.66, 1.27), kg(500.))),
                wing_area: Some(m2(9.9)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::EMPTY
            },
        ],
        ..Preset::EMPTY
    }],
};
