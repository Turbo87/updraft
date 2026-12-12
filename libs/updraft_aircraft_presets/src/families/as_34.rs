use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "AS 34",
    presets: &[Preset {
        id: "as-34-me",
        name: "AS 34 Me",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                polar: Some(Polar::from_coefficients((1.515, -2.99, 2.18), kg(450.))),
                wing_area: Some(m2(10.5)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((1.46, -2.66, 1.79), kg(480.))),
                wing_area: Some(m2(11.88)),
                max_takeoff_mass: Some(kg(575.)),
                ..PresetConfiguration::EMPTY
            },
        ],
        ..Preset::EMPTY
    }],
};
