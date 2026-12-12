use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LS 8",
    presets: &[Preset {
        id: "ls-8",
        name: "LS 8",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                polar: Some(Polar::from_coefficients((2.14, -3.87, 2.38), kg(336.))),
                wing_area: Some(m2(10.5)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((1.64, -2.47, 1.43), kg(342.))),
                wing_area: Some(m2(11.4)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            },
        ],
        ..Preset::EMPTY
    }],
};
