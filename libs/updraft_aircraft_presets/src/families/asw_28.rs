use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 28",
    presets: &[Preset {
        id: "asw-28",
        name: "ASW 28",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                polar: Some(Polar::from_coefficients((1.53, -2.3, 1.43), kg(325.))),
                wing_area: Some(m2(10.5)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((1.72, -2.73, 1.58), kg(345.))),
                wing_area: Some(m2(11.88)),
                max_takeoff_mass: Some(kg(575.)),
                ..PresetConfiguration::EMPTY
            },
        ],
        ..Preset::EMPTY
    }],
};
