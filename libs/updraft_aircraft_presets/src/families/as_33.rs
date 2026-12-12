use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "AS 33",
    presets: &[Preset {
        id: "as-33-es",
        name: "AS 33 Es",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                polar: Some(Polar::from_coefficients((0.95, -1.7, 1.35), kg(400.))),
                wing_area: Some(m2(8.8)),
                max_takeoff_mass: Some(kg(550.)),
                ..PresetConfiguration::EMPTY
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((0.98, -1.61, 1.14), kg(400.))),
                wing_area: Some(m2(10.)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::EMPTY
            },
        ],
        ..Preset::EMPTY
    }],
};
